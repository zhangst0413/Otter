---
title: pi-sdk
---

## 在终端中使用pi

安装pi：

```bash
npm install -g --ignore-scripts @earendil-works/pi-coding-agent
```

使用：在目标目录下执行`pi`并回车即可启动（或使用 `pi -r` 查看并切换到历史会话），然后输入`/login`添加模型供应商。另外可使用`/model`切换模型，使用`/thinking`切换思考强度

pi还依赖fd和ripgrep，它们能提升文件和代码块的查找速度。若你在启动pi后，在终端提示fd和ripgrep安装失败，可执行如下命令安装：

```bash
winget install -e --id sharkdp.fd
winget install BurntSushi.ripgrep.MSVC
```

pi的模型供应商主要是云厂商和llama.cpp router，我们还可以自定义模型和供应商，在 `C:\Users\<用户名>\.pi\agent\models.json` 添加如下类似配置：

```json
{
  "providers": {
    "local": {
      "baseUrl": "http://localhost:9931/v1",
      "api": "openai-completions",
      "apiKey": "my_api_key",
      "models": [
        {
          "id": "local_model",
          "input": [
            "text"
          ],
          "contextWindow": 65536,
          "maxTokens": 32768
        }
      ]
    }
  }
}
```

## 在代码中使用pi

安装：

```bash
npm install @earendil-works/pi-coding-agent
```

### 使用默认配置对话

```ts
import { createAgentSession } from "@earendil-works/pi-coding-agent";

const { session } = await createAgentSession();

const unsubscribe = session.subscribe((event) => {
    if (event.type === "message_update" && event.assistantMessageEvent.type === "text_delta") {
        process.stdout.write(event.assistantMessageEvent.delta);
    }
});

try {
    await session.prompt("当前文件夹下有哪些文件");
    console.log();

    session.state.messages
        .filter((msg) => msg.role !== "system")
        .forEach((msg) => {
            console.log(msg);
        });
} finally {
    unsubscribe();
    session.dispose();
}
```

### 自定义模型和思考强度

```ts
import { createAgentSession, ModelRuntime } from "@earendil-works/pi-coding-agent";

const modelRuntime = await ModelRuntime.create();

const deeps = modelRuntime.getModel("opencode-go", "deepseek-v4.1-flash");
if (!deeps) {
    throw new Error("未找到模型: opencode-go/deepseek-v4.1-flash");
}
console.log(`找到模型: ${deeps.provider}/${deeps.id}`);

const { session } = await createAgentSession({
    model: deeps,
    thinkingLevel: "high",
    modelRuntime,
});

const unsubscribe = session.subscribe((event) => {
    if (event.type === "message_update" && event.assistantMessageEvent.type === "text_delta") {
        process.stdout.write(event.assistantMessageEvent.delta);
    }
});

try {
    await session.prompt("用一句话打个招呼");
    console.log();
} finally {
    unsubscribe();
    session.dispose();
}
```

### 追加系统提示词

```ts
import {
    createAgentSession,
    DefaultResourceLoader,
    getAgentDir,
    SessionManager,
} from "@earendil-works/pi-coding-agent";

const cwd = process.cwd();
const agentDir = getAgentDir();

const loader = new DefaultResourceLoader({
    cwd,
    agentDir,
    appendSystemPromptOverride: (base) => [
        ...base,
        "## 附加说明\n- 永远保持简洁\n- 列出事项时用项目符号",
    ],
});
await loader.reload();

// 与前面的示例不同，当前仅将会话存储到内存，不持久化到磁盘
const { session } = await createAgentSession({
    resourceLoader: loader,
    sessionManager: SessionManager.inMemory(),
});

const unsubscribe = session.subscribe((event) => {
    if (event.type === "message_update" && event.assistantMessageEvent.type === "text_delta") {
        process.stdout.write(event.assistantMessageEvent.delta);
    }
});

try {
    console.log("=== 追加系统提示词示例 ===");
    await session.prompt("列出 TypeScript 的 3 个好处");
    console.log();
} finally {
    unsubscribe();
    session.dispose();
}
```

### 工具和工作目录

```ts
import { createAgentSession, SessionManager } from "@earendil-works/pi-coding-agent";

// 只读模式（不启用 edit / write，模型无法修改文件）
const { session: readOnlySession } = await createAgentSession({
    tools: ["read", "grep", "find", "ls"],
    sessionManager: SessionManager.inMemory(),
});
console.log("已创建只读会话（read/grep/find/ls）");
readOnlySession.dispose();

// 自选工具组合（这里只给 read + bash + grep）
const { session: customToolsSession } = await createAgentSession({
    tools: ["read", "bash", "grep"],
    sessionManager: SessionManager.inMemory(),
});
console.log("已创建自定义工具组合的会话（read/bash/grep）");
customToolsSession.dispose();

// 指定自定义工作目录
const customCwd = "./"; // 注意：须为已存在的目录，否则工具调用会失败
const { session: customCwdSession } = await createAgentSession({
    cwd: customCwd,
    tools: ["read", "bash", "edit", "write"], // 默认的四个内置工具，可读写文件
    sessionManager: SessionManager.inMemory(customCwd),
});
console.log("已创建使用自定义工作目录的会话");
customCwdSession.dispose();

// 或者：在自定义工作目录下只启用特定工具
const { session: specificToolsSession } = await createAgentSession({
    cwd: customCwd,
    tools: ["read", "bash", "grep"],
    sessionManager: SessionManager.inMemory(customCwd),
});
console.log("已创建「自定义工作目录 + 指定工具」的会话");
specificToolsSession.dispose();
```

### 修改api key和模型配置文件路径

```ts
import { createAgentSession, ModelRuntime, SessionManager } from "@earendil-works/pi-coding-agent";

const customRuntime = await ModelRuntime.create({
    authPath: "C:/Users/18664/.pi/agent/auth.json",
    modelsPath: "C:/Users/18664/.pi/agent/models.json",
});
const { session: customAuthSession } = await createAgentSession({
    sessionManager: SessionManager.inMemory(),
    modelRuntime: customRuntime,
});
console.log("使用自定义认证和模型位置的会话");
customAuthSession.dispose();
```

### 会话管理

```ts
import { createAgentSession, SessionManager } from "@earendil-works/pi-coding-agent";

// 内存中（无持久化）
const { session: inMemory } = await createAgentSession({
    sessionManager: SessionManager.inMemory(),
});
console.log("内存会话:", inMemory.sessionFile ?? "(none)");
inMemory.dispose();

// 新的持久化会话
const { session: newSession } = await createAgentSession({
    sessionManager: SessionManager.create(process.cwd()),
});
console.log("新会话文件:", newSession.sessionFile);
newSession.dispose();

// 继续最近的会话（如果没有则创建新的）
const { session: continued, modelFallbackMessage } = await createAgentSession({
    sessionManager: SessionManager.continueRecent(process.cwd()),
});
if (modelFallbackMessage) console.log("Note:", modelFallbackMessage);
console.log("继续最近的会话:", continued.sessionFile);
continued.dispose();

// 列出并打开特定会话
const sessions = await SessionManager.list(process.cwd());
console.log(`\nFound ${sessions.length} sessions:`);
for (const info of sessions.slice(0, 3)) {
    console.log(`  ${info.id.slice(0, 8)}... - "${info.firstMessage.slice(0, 30)}..."`);
}

if (sessions.length > 0) {
    const { session: opened } = await createAgentSession({
        sessionManager: SessionManager.open(sessions[0].path),
    });
    console.log(`\nOpened: ${opened.sessionId}`);
    opened.dispose();
}

// 自定义会话目录（无当前工作目录编码）
// const customDir = "/path/to/my-sessions";
// const { session } = await createAgentSession({
//   sessionManager: SessionManager.create(process.cwd(), customDir),
// });
// SessionManager.list(process.cwd(), customDir);
// SessionManager.continueRecent(process.cwd(), customDir);
```

## 使用deepagents实现pi

先给你的harness添加deepagents技能：

````text
Install LangChain Skills for my coding agent so it can perform better on LangChain, LangGraph, and Deep Agents tasks.

Use the Agent Skills installer from [https://github.com/langchain-ai/langchain-skills](https://github.com/langchain-ai/langchain-skills):

```bash
npx skills add langchain-ai/langchain-skills --skill '*' --yes
```

If I ask for a global install instead, use:

```bash
npx skills add langchain-ai/langchain-skills --skill '*' --yes --global
```

Detect which agent or editor I am using. If I use Claude Code and prefer the plugin path, follow the marketplace install from that repository README (`/plugin marketplace add` then `/plugin install`). Do not invent alternate skill package names or install URLs. After installing, confirm the skills are available to the agent.
````


如下是使用deepagents构建类似pi的代码：

```py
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
```
