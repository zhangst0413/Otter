"""用 Deep Agents 复刻 pi 的极简 coding harness。

对标 pi 的三件事：
1. 工具集：ls / read_file / write_file / edit_file / glob / grep / execute（Deep Agents 内置）
2. 流式输出：边生成边打印，并显示工具调用与结果
3. 会话：同一个 thread_id 内多轮对话共享上下文，且持久化到 SQLite

上下文策略：按模型上下文窗口的比例触发压缩（默认 80%，只保留最近 10%），
压缩前的历史会由 middleware 落盘到 `/conversation_history/{session}.md`。

用法：
    uv run python deepagents_pi.py "当前目录下有哪些文件"
    uv run python deepagents_pi.py                  # 交互模式，Ctrl-C / /exit 退出
    uv run python deepagents_pi.py --compact-at 0.9 --new
    uv run python deepagents_pi.py --db ./sessions.db --session demo

默认模型走 pi 的 opencode-go 供应商：直接复用 pi 的模型配置和登录凭证。
"""

import argparse
import hashlib
import json
import os
import sqlite3
import subprocess
import sys
import uuid
from pathlib import Path

from deepagents import create_deep_agent
from deepagents.backends import LocalShellBackend
from deepagents.middleware.summarization import SummarizationMiddleware
from langchain.chat_models import init_chat_model
from langchain_core.language_models import BaseChatModel
from langchain_core.messages import AIMessage, ToolMessage
from langchain_openai import ChatOpenAI
from langgraph.checkpoint.sqlite import SqliteSaver

PI_AGENT_DIR = Path.home() / ".pi" / "agent"

# 中文 Windows 默认 GBK：deepagents 读 ripgrep 输出时会解码失败或产生孤立代理字符，
# 导致请求序列化报错。所以先以 UTF-8 模式（-X utf8）重启一次自己。
# Windows 上不能用 os.execv：它是“spawn 子进程后父进程立即退出”，shell 会先拿到提示符，
# 输出变成事后追加（看起来就像不流式）。用 subprocess 等子进程结束即可。
if not sys.flags.utf8_mode:
    argv = [sys.executable, "-u", "-X", "utf8", *sys.argv]
    if os.name == "nt":
        try:
            sys.exit(subprocess.call(argv))
        except KeyboardInterrupt:  # Ctrl-C 会同时发给父子进程，安静退出
            sys.exit(130)
    os.execv(sys.executable, argv)

# 即使被管道/重定向包裹（如 PowerShell 的 |、>），也保证每段输出立刻落盘
sys.stdout.reconfigure(line_buffering=True, write_through=True)

SYSTEM_PROMPT = """你是一个在 {cwd} 下工作的 coding agent。

- 文件工具里的 `/` 就是项目根目录，例如 `/src/main.py`
- 先读代码再动手；改完自己跑命令或测试验证
- 回复保持简洁，不要复述工具输出
"""


def make_model(spec: str) -> BaseChatModel:
    """`opencode-go:<id>` 复用 pi 的配置与凭证；其它走 LangChain 的 provider:model。"""
    if not spec.startswith("opencode-go:"):
        return init_chat_model(spec)

    provider, model_id = spec.split(":", 1)
    models = json.loads((PI_AGENT_DIR / "models-store.json").read_text("utf-8"))[
        provider
    ]["models"]
    info = next(m for m in models if m["id"] == model_id)
    api_key = json.loads((PI_AGENT_DIR / "auth.json").read_text("utf-8"))[provider][
        "key"
    ]
    return ChatOpenAI(
        model=model_id,
        base_url=info["baseUrl"],
        api_key=api_key,
        # 声明上下文窗口，压缩中间件才能按比例算阈值
        profile={
            "max_input_tokens": info["contextWindow"],
            "max_output_tokens": info["maxTokens"],
        },
        # pi 会带这两个头：session 用于路由与计费，client 用于归因
        default_headers={
            "x-opencode-session": uuid.uuid4().hex,
            "x-opencode-client": "pi",
        },
    )


def build(cwd: str, model: BaseChatModel, db: str, compact_at: float):
    """组装 agent：内置工具 + 限制在 cwd 的文件/shell 后端 + SQLite 会话 + 压缩策略。"""
    backend = LocalShellBackend(root_dir=cwd, inherit_env=True, timeout=120)
    # 与内置 SummarizationMiddleware 同名，会被 create_deep_agent 按名字替换
    compact = SummarizationMiddleware(
        model=model,
        backend=backend,
        trigger=("fraction", compact_at),  # 用到窗口的 80% 就开始压缩
        keep=("fraction", 0.1),  # 压缩后只保留最近 10% 的原文
        # 先裁剪旧 write/edit 的大参数，常常能直接省下空间、免于总结
        truncate_args_settings={
            "trigger": ("fraction", compact_at),
            "keep": ("fraction", 0.1),
        },
    )
    return create_deep_agent(
        model=model,
        system_prompt=SYSTEM_PROMPT.format(cwd=cwd),
        backend=backend,
        middleware=[compact],
        checkpointer=SqliteSaver(sqlite3.connect(db, check_same_thread=False)),
    )


def text_of(chunk: AIMessage) -> str:
    """响应文本，兼容 str 与 content-block 两种形态（流式模型给 AIMessageChunk）。"""
    if isinstance(chunk.content, str):
        return chunk.content
    return "".join(
        block.get("text", "")
        for block in chunk.content
        if isinstance(block, dict) and block.get("type") in ("text", "text_delta")
    )


def preview(value: object, limit: int = 120) -> str:
    text = " ".join(str(value).split())
    return text if len(text) <= limit else f"{text[:limit]}…"


def turn(agent, prompt: str, config: dict) -> None:
    """跑一轮：messages 流打印 token，updates 流打印工具调用。"""
    events = agent.stream(
        {"messages": [{"role": "user", "content": prompt}]},
        config,
        stream_mode=["messages", "updates"],
    )
    for mode, payload in events:
        if mode == "messages":
            chunk, _meta = payload
            if isinstance(chunk, AIMessage) and (delta := text_of(chunk)):
                sys.stdout.write(delta)
                sys.stdout.flush()
            continue
        for update in payload.values() if isinstance(payload, dict) else ():
            for msg in (
                (update or {}).get("messages", []) if isinstance(update, dict) else ()
            ):
                if isinstance(msg, ToolMessage):
                    print(f"\n[result] {msg.name}: {preview(msg.content)}")
                elif isinstance(msg, AIMessage) and msg.tool_calls:
                    for call in msg.tool_calls:
                        print(f"\n[tool] {call['name']}({preview(call.get('args'))})")
    print()


def main() -> None:
    parser = argparse.ArgumentParser(description="Deep Agents 版极简 coding harness")
    parser.add_argument("prompt", nargs="*", help="一次性提问；省略则进入交互模式")
    parser.add_argument(
        "--model",
        default=os.environ.get("DEEPAGENT_MODEL", "opencode-go:deepseek-v4.1-flash"),
        help="provider:model，例如 opencode-go:deepseek-v4.1-flash、google_genai:gemini-2.5-pro",
    )
    parser.add_argument(
        "--cwd", default=os.getcwd(), help="工作目录（本次对话的项目根）"
    )
    parser.add_argument(
        "--db",
        default=str(Path.home() / ".deepagents" / "sessions.db"),
        help="SQLite 会话库路径（默认 ~/.deepagents/sessions.db）",
    )
    parser.add_argument(
        "--compact-at",
        type=float,
        default=0.8,
        help="上下文用到窗口的多少比例时开始压缩，0~1（默认 0.8）",
    )
    parser.add_argument("--session", help="会话 ID；默认按 cwd 复用同一个会话")
    parser.add_argument("--new", action="store_true", help="强制开新会话")
    args = parser.parse_args()

    if not 0 < args.compact_at <= 1:
        parser.error("--compact-at 需在 (0, 1] 之间")

    cwd, db = os.path.abspath(args.cwd), os.path.abspath(args.db)
    Path(db).parent.mkdir(parents=True, exist_ok=True)

    model = make_model(args.model)
    agent = build(cwd, model, db, args.compact_at)
    session = args.session or (
        uuid.uuid4().hex if args.new else hashlib.sha1(cwd.encode()).hexdigest()[:12]
    )
    config = {"configurable": {"thread_id": session}, "recursion_limit": 100}
    resumed = bool(agent.get_state(config).values.get("messages"))

    limit = (model.profile or {}).get("max_input_tokens")
    threshold = f"，压缩阈值 {int(limit * args.compact_at):,} tokens" if limit else ""
    print(f"model: {args.model}  cwd: {cwd}")
    print(f"session: {session}（{'继续' if resumed else '新建'}）  db: {db}{threshold}")

    if args.prompt:
        turn(agent, " ".join(args.prompt), config)
        return

    while True:
        try:
            line = input("\n> ").strip()
        except (EOFError, KeyboardInterrupt):
            print()
            return
        if line in {"/exit", "/quit"}:
            return
        if line:
            turn(agent, line, config)


if __name__ == "__main__":
    main()
