# pi-sdk

## 在终端中使用pi

安装pi：

```bash
npm install -g --ignore-scripts @earendil-works/pi-coding-agent
```

使用：在目标目录下执行`pi`并回车即可启动（或使用 `pi -c` 运行最近一条会话），然后输入`/login`添加模型供应商。另外可使用`/model`切换模型，使用`/thinking`切换思考强度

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

## 使用eino实现pi

可参考 [eino-example](https://github.com/cloudwego/eino-examples/tree/main) 构建

```go
// pi-sdk（Go 版）：用 Go + eino 复刻 pi 的极简 coding agent，对标 deepagents_pi.py。
//
// 能力：内置文件/shell 工具（deep agent）、流式输出、JSONL 会话（同一目录自动续接）、超过窗口比例自动压缩。
// 模型：复用 ~/.pi/agent 下的 auth.json / models-store.json，目前支持 opencode-go 的 openai-completions 模型。
//
// 启动（在 code-src/pi-sdk 下执行）：
//
//	go mod tidy                            # 首次运行拉取依赖（国内可先 go env -w GOPROXY=https://goproxy.cn,direct）
//	go run .                               # 交互模式，输入 /exit 退出
//	go run . "当前目录下有哪些文件"          # 一次性提问
//	go run . -cwd ../pi-sdk -new "问题"    # 参数必须写在提问之前
//
// 参数：-model（默认 deepseek-v4.1-flash）、-cwd（默认 .）、-session、-new、-compact-at（默认 0.8）、-sessions
//
// 限制：只支持 openai-completions 接口；压缩结果不落盘；文件工具要求绝对路径；Ctrl-C 直接退出。
package main

import (
	"bufio"
	"bytes"
	"context"
	"crypto/sha1"
	"encoding/hex"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strings"

	"github.com/cloudwego/eino-ext/adk/backend/local"
	"github.com/cloudwego/eino-ext/components/model/openai"
	"github.com/cloudwego/eino/adk"
	"github.com/cloudwego/eino/adk/middlewares/summarization"
	"github.com/cloudwego/eino/adk/prebuilt/deep"
	"github.com/cloudwego/eino/schema"
	"github.com/google/uuid"
)

const (
	provider     = "opencode-go" // pi 中的 provider 名称
	systemPrompt = `你是一个在 %[1]s 下工作的 coding agent。文件工具必须使用绝对路径，项目根目录为 %[1]s。
先读代码再动手，改完自己验证；回复保持简洁，不要复述工具输出。`
)

type modelInfo struct {
	ID            string `json:"id"`
	API           string `json:"api"`
	BaseURL       string `json:"baseUrl"`
	ContextWindow int    `json:"contextWindow"`
}

func main() {
	modelID := flag.String("model", "deepseek-v4.1-flash", "模型 id（见 ~/.pi/agent/models-store.json）")
	cwd := flag.String("cwd", ".", "工作目录")
	sessionID := flag.String("session", "", "会话 ID，默认由 cwd 生成（同目录自动续接）")
	newSession := flag.Bool("new", false, "强制新建会话")
	compactAt := flag.Float64("compact-at", 0.8, "上下文达到窗口该比例时压缩，取值 (0, 1]")
	sessionDir := flag.String("sessions", filepath.Join(home(), ".pi-sdk", "sessions"), "会话目录")
	flag.Parse()

	if *compactAt <= 0 || *compactAt > 1 {
		check(errors.New("-compact-at 需在 (0, 1] 之间"))
	}
	abs, err := filepath.Abs(*cwd)
	check(err)
	ctx := context.Background()

	cm, window, err := newChatModel(ctx, *modelID)
	check(err)

	id := *sessionID
	if *newSession {
		id = uuid.NewString()
	} else if id == "" {
		sum := sha1.Sum([]byte(abs))
		id = hex.EncodeToString(sum[:])[:12]
	}
	check(os.MkdirAll(*sessionDir, 0o755))
	path := filepath.Join(*sessionDir, id+".jsonl")

	history, err := loadSession(path)
	check(err)
	threshold := int(float64(window) * *compactAt)
	runner, err := newRunner(ctx, cm, abs, path, threshold)
	check(err)

	state := "新建"
	if len(history) > 0 {
		state = "继续"
	}
	fmt.Printf("model: %s  cwd: %s\n", *modelID, abs)
	fmt.Printf("session: %s（%s）  file: %s  压缩阈值: %d tokens\n", id, state, path, threshold)

	// 一次性提问
	if args := flag.Args(); len(args) > 0 {
		_, err := runTurn(ctx, runner, path, history, strings.Join(args, " "))
		check(err)
		return
	}

	// 交互模式
	scanner := bufio.NewScanner(os.Stdin)
	for {
		fmt.Print("\nyou> ")
		if !scanner.Scan() {
			break
		}
		line := strings.TrimSpace(scanner.Text())
		if line == "/exit" || line == "/quit" {
			break
		}
		if line == "" {
			continue
		}
		if history, err = runTurn(ctx, runner, path, history, line); err != nil {
			fmt.Fprintln(os.Stderr, "error:", err)
		}
	}
	check(scanner.Err())
}

// newChatModel 读取 pi 的模型配置与凭证，创建 OpenAI 兼容模型，并返回上下文窗口大小。
func newChatModel(ctx context.Context, id string) (*openai.ChatModel, int, error) {
	dir := filepath.Join(home(), ".pi", "agent")
	var store map[string]struct {
		Models []modelInfo `json:"models"`
	}
	var auth map[string]struct {
		Key string `json:"key"`
	}
	if err := readJSON(filepath.Join(dir, "models-store.json"), &store); err != nil {
		return nil, 0, err
	}
	if err := readJSON(filepath.Join(dir, "auth.json"), &auth); err != nil {
		return nil, 0, err
	}

	var info modelInfo
	for _, m := range store[provider].Models {
		if m.ID == id {
			info = m
		}
	}
	if info.ID == "" {
		return nil, 0, fmt.Errorf("pi 配置中找不到模型 %s:%s", provider, id)
	}
	if info.API != "openai-completions" {
		return nil, 0, fmt.Errorf("模型 %s 使用 %s 接口，本示例只支持 openai-completions", id, info.API)
	}

	cm, err := openai.NewChatModel(ctx, &openai.ChatModelConfig{
		APIKey:  auth[provider].Key,
		BaseURL: info.BaseURL,
		Model:   info.ID,
		// 与 pi 一致的请求头：session 用于路由计费，client 用于归因
		HTTPClient: &http.Client{Transport: headers{
			"x-opencode-session": uuid.NewString(),
			"x-opencode-client":  "pi",
		}},
	})
	return cm, info.ContextWindow, err
}

// headers 是一个给每个请求附加固定请求头的 RoundTripper。
type headers map[string]string

func (h headers) RoundTrip(r *http.Request) (*http.Response, error) {
	r = r.Clone(r.Context())
	for k, v := range h {
		r.Header.Set(k, v)
	}
	return http.DefaultTransport.RoundTrip(r)
}

// newRunner 组装 deep agent：内置文件/shell 工具 + 本地后端 + 超阈值时的历史压缩。
func newRunner(ctx context.Context, cm *openai.ChatModel, cwd, sessionPath string, threshold int) (*adk.TypedRunner[*schema.Message], error) {
	backend, err := local.NewBackend(ctx, &local.Config{})
	if err != nil {
		return nil, err
	}
	// 压缩后的摘要只在内存中生效；完整历史仍在会话 JSONL 中，可作为 transcript 供模型查阅
	compact, err := summarization.NewTyped[*schema.Message](ctx, &summarization.TypedConfig[*schema.Message]{
		Model:              cm,
		Trigger:            &summarization.TriggerCondition{ContextTokens: threshold},
		TranscriptFilePath: sessionPath,
	})
	if err != nil {
		return nil, err
	}
	agent, err := deep.NewTyped[*schema.Message](ctx, &deep.TypedConfig[*schema.Message]{
		Name:           "pi-sdk",
		Instruction:    fmt.Sprintf(systemPrompt, cwd),
		ChatModel:      cm,
		Backend:        backend,
		StreamingShell: backend,
		MaxIteration:   50,
		Handlers:       []adk.TypedChatModelAgentMiddleware[*schema.Message]{compact},
	})
	if err != nil {
		return nil, err
	}
	return adk.NewTypedRunner(adk.TypedRunnerConfig[*schema.Message]{Agent: agent, EnableStreaming: true}), nil
}

// runTurn 跑一轮：用户消息先落盘，本轮消息成功后整体落盘（避免留下未闭合的 tool_call）。
func runTurn(ctx context.Context, runner *adk.TypedRunner[*schema.Message], path string,
	history []*schema.Message, prompt string) ([]*schema.Message, error) {
	user := schema.UserMessage(prompt)
	if err := appendSession(path, user); err != nil {
		return history, err
	}
	history = append(history, user)

	var turn []*schema.Message
	events := runner.Run(ctx, history)
	for ev, ok := events.Next(); ok; ev, ok = events.Next() {
		if ev.Err != nil {
			return history, ev.Err
		}
		if ev.Output == nil || ev.Output.MessageOutput == nil {
			continue
		}
		msg, err := printVariant(ev.Output.MessageOutput)
		if err != nil {
			return history, err
		}
		if msg != nil {
			turn = append(turn, msg)
		}
	}
	fmt.Println()
	if err := appendSession(path, turn...); err != nil {
		return history, err
	}
	return append(history, turn...), nil
}

// printVariant 流式打印一条事件消息（文本 / 工具调用 / 工具结果），并返回完整消息用于落盘。
func printVariant(mv *adk.TypedMessageVariant[*schema.Message]) (*schema.Message, error) {
	msg := mv.Message
	if mv.IsStreaming {
		mv.MessageStream.SetAutomaticClose()
		var frames []*schema.Message
		for {
			f, err := mv.MessageStream.Recv()
			if errors.Is(err, io.EOF) {
				break
			}
			if err != nil {
				return nil, err
			}
			if mv.Role != schema.Tool {
				fmt.Print(f.Content)
			}
			frames = append(frames, f)
		}
		if len(frames) == 0 {
			return nil, nil
		}
		var err error
		if msg, err = schema.ConcatMessages(frames); err != nil {
			return nil, err
		}
	} else if msg != nil && msg.Role == schema.Assistant {
		fmt.Print(msg.Content)
	}

	if msg != nil && msg.Role == schema.Tool {
		fmt.Printf("\n[result] %s: %s\n", mv.ToolName, preview(msg.Content))
	} else if msg != nil {
		for _, tc := range msg.ToolCalls {
			fmt.Printf("\n[tool] %s(%s)\n", tc.Function.Name, preview(tc.Function.Arguments))
		}
	}
	return msg, nil
}

// loadSession 读取 JSONL 会话（每行一条 Message）；文件不存在则返回空历史。
func loadSession(path string) ([]*schema.Message, error) {
	data, err := os.ReadFile(path)
	if errors.Is(err, os.ErrNotExist) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	var msgs []*schema.Message
	dec := json.NewDecoder(bytes.NewReader(data))
	for dec.More() {
		m := new(schema.Message)
		if err := dec.Decode(m); err != nil {
			return nil, err
		}
		msgs = append(msgs, m)
	}
	return msgs, nil
}

// appendSession 追加写入消息，保证每轮结束即落盘。
func appendSession(path string, msgs ...*schema.Message) error {
	f, err := os.OpenFile(path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)
	if err != nil {
		return err
	}
	defer f.Close()

	enc := json.NewEncoder(f)
	for _, m := range msgs {
		if err := enc.Encode(m); err != nil {
			return err
		}
	}
	return nil
}

// preview 压缩空白并截断到 120 个字符，避免工具输出刷屏。
func preview(s string) string {
	r := []rune(strings.Join(strings.Fields(s), " "))
	if len(r) > 120 {
		return string(r[:120]) + "…"
	}
	return string(r)
}

func readJSON(path string, v any) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return fmt.Errorf("%w（请先用 pi 完成登录与模型配置）", err)
	}
	return json.Unmarshal(data, v)
}

func home() string {
	h, _ := os.UserHomeDir()
	return h
}

func check(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}
```

## 使用rig实现pi

可参考 [rig-example](https://github.com/0xPlaygrounds/rig/tree/main/examples) 构建

```rs
//! pi-sdk（Rust 版）：用 rig 复刻 pi 的极简 coding agent，对标 `main.go` / `deepagents_pi.py`。
//!
//! - 工具与 pi 默认工具集一致：read / write / edit / bash（相对路径基于 `--cwd`）
//! - 流式输出工具调用与结果；会话以 JSONL 持久化，同一目录自动续接
//! - 历史超过窗口比例时压缩为摘要；模型复用 `~/.pi/agent` 中的 opencode-go 配置
//!
//! 运行（在 code-src/pi-sdk 下）：
//! - `cargo run -- "当前目录下有哪些文件"`：一次性提问（首次会下载编译依赖，较慢）
//! - `cargo run`：交互模式，输入 `/exit` 退出
//! - `cargo build --release`：编译为 `target/release/pi_rig`

use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clap::Parser;
use futures::StreamExt;
use rig::{
    DynModel,
    agent::{Agent, AgentBuilder, MultiTurnStreamItem},
    completion::{GenerationOptions, Message},
    message::ToolResultContent,
    operation::Completion,
    providers::opencode,
    streaming::{Item, StreamEvent},
    tool::{Tool, ToolContext},
};
use rig_core::tool::args_schema;
use schemars::JsonSchema;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use tokio::{process::Command, time::timeout};

type Res<T = ()> = Result<T, Box<dyn Error>>;

const PROVIDER: &str = "opencode-go"; // pi 中的 provider 名称
const SUMMARY_PROMPT: &str =
    "请用简洁的中文总结以上对话：保留用户目标、关键结论、涉及的文件路径与未完成事项。只输出摘要。";

#[derive(Parser)]
#[command(about = "pi-sdk（Rust 版）：用 rig 复刻 pi 的极简 coding agent")]
struct Cli {
    /// 一次性提问；省略则进入交互模式
    prompt: Vec<String>,
    /// 模型 id（见 ~/.pi/agent/models-store.json）
    #[arg(long, default_value = "deepseek-v4.1-flash")]
    model: String,
    /// 工作目录
    #[arg(long, default_value = ".")]
    cwd: PathBuf,
    /// 会话 ID，默认由 cwd 生成（同目录自动续接）
    #[arg(long)]
    session: Option<String>,
    /// 强制新建会话
    #[arg(long)]
    new: bool,
    /// 上下文达到窗口该比例时压缩，取值 (0, 1]
    #[arg(long, default_value_t = 0.8)]
    compact_at: f64,
    /// 会话目录，默认 ~/.pi-sdk/sessions
    #[arg(long)]
    sessions: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Res {
    let cli = Cli::parse();
    if !(0.0 < cli.compact_at && cli.compact_at <= 1.0) {
        return Err("--compact-at 需在 (0, 1] 之间".into());
    }
    let cwd = std::path::absolute(&cli.cwd)?;
    let (model, window) = load_model(&cli.model)?;

    let id = if cli.new {
        now_id()
    } else {
        cli.session.unwrap_or_else(|| dir_id(&cwd))
    };
    let dir = cli
        .sessions
        .unwrap_or_else(|| home().join(".pi-sdk").join("sessions"));
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{id}.jsonl"));
    let history = load(&path)?;
    let threshold = (window as f64 * cli.compact_at) as usize;
    let state = if history.is_empty() {
        "新建"
    } else {
        "继续"
    };

    // 同一会话的请求共用 cache_key，OpenCode Go 据此把它们路由到同一后端（x-opencode-session）
    let options = GenerationOptions::new().cache_key(&id);
    let agent = AgentBuilder::new(model.clone())
        .preamble(system_prompt(&cwd))
        .tool(ReadTool(cwd.clone()))
        .tool(WriteTool(cwd.clone()))
        .tool(EditTool(cwd.clone()))
        .tool(BashTool(cwd.clone()))
        .options(options.clone())
        .build();
    let summarizer = AgentBuilder::new(model).options(options).build();
    let mut chat = Chat {
        agent,
        summarizer,
        path: path.clone(),
        history,
        threshold,
    };

    println!("model: {}  cwd: {}", cli.model, cwd.display());
    println!(
        "session: {id}（{state}）  file: {}  压缩阈值: {threshold} tokens",
        path.display()
    );

    if !cli.prompt.is_empty() {
        return chat.turn(&cli.prompt.join(" ")).await;
    }
    let stdin = io::stdin();
    loop {
        print!("\nyou> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            break;
        }
        match line.trim() {
            "" => {}
            "/exit" | "/quit" => break,
            prompt => {
                if let Err(e) = chat.turn(prompt).await {
                    eprintln!("error: {e}");
                }
            }
        }
    }
    Ok(())
}

/// 一个会话：agent 负责对话与工具，summarizer 只用于压缩历史；history 与 JSONL 文件对应。
struct Chat {
    agent: Agent,
    summarizer: Agent,
    path: PathBuf,
    history: Vec<Message>,
    threshold: usize,
}

impl Chat {
    async fn turn(&mut self, prompt: &str) -> Res {
        // 超过阈值（按约 4 字符/token 估算）时压缩：历史换成一条摘要，完整历史仍在 JSONL 中
        if serde_json::to_string(&self.history)?.len() / 4 > self.threshold {
            let summary = self
                .summarizer
                .prompt(SUMMARY_PROMPT)
                .history(&self.history)
                .await?
                .output();
            self.history = vec![Message::user(format!(
                "以下是之前对话的摘要，请据此继续：\n{summary}"
            ))];
            println!("[compact] 历史已压缩为摘要");
        }

        let mut stream = self
            .agent
            .prompt(prompt)
            .history(&self.history)
            .max_turns(50)
            .stream();
        let mut messages = Vec::new(); // 本轮的提问、回复与工具结果，由 FinalResponse 给出
        while let Some(item) = stream.next().await {
            match item? {
                MultiTurnStreamItem::StreamAssistantItem(Item::Event(StreamEvent::Text {
                    text,
                    ..
                })) => {
                    print!("{text}");
                    io::stdout().flush()?;
                }
                MultiTurnStreamItem::ToolCall { tool_call } => {
                    let args = Value::Object(tool_call.function.arguments.clone());
                    println!(
                        "\n[tool] {}({})",
                        tool_call.function.name,
                        preview(&args.to_string())
                    );
                }
                MultiTurnStreamItem::ToolResultItem { tool_result, .. } => {
                    println!(
                        "[result] {}: {}",
                        tool_result.name,
                        preview(&text_of(&tool_result.content))
                    );
                }
                MultiTurnStreamItem::FinalResponse(done) => messages = done.messages().to_vec(),
                _ => {}
            }
        }
        println!();
        append(&self.path, &messages)?; // 成功后整体落盘，失败的一轮不留下残缺记录
        self.history.extend(messages);
        Ok(())
    }
}

// ---------------------------------------------------------------- 工具（与 pi 默认工具集一致）

#[derive(Deserialize, JsonSchema)]
struct PathArgs {
    /// 文件路径（相对工作目录，或绝对路径）
    path: String,
}

#[derive(Deserialize, JsonSchema)]
struct WriteArgs {
    /// 文件路径
    path: String,
    /// 完整的文件内容
    content: String,
}

#[derive(Deserialize, JsonSchema)]
struct EditArgs {
    /// 文件路径
    path: String,
    /// 要替换的原文，必须在文件中唯一出现
    old_text: String,
    /// 替换后的新文本
    new_text: String,
}

#[derive(Deserialize, JsonSchema)]
struct BashArgs {
    /// 要执行的 shell 命令
    command: String,
}

struct ReadTool(PathBuf);
struct WriteTool(PathBuf);
struct EditTool(PathBuf);
struct BashTool(PathBuf);

impl Tool for ReadTool {
    const NAME: &'static str = "read";
    type Args = PathArgs;
    type Output = String;
    type Error = io::Error;

    fn description(&self) -> String {
        "读取文本文件的完整内容".into()
    }
    fn parameters(&self) -> Value {
        args_schema::<PathArgs>()
    }
    async fn call(&self, _: &mut ToolContext, args: PathArgs) -> io::Result<String> {
        Ok(clip(fs::read_to_string(self.0.join(&args.path))?))
    }
}

impl Tool for WriteTool {
    const NAME: &'static str = "write";
    type Args = WriteArgs;
    type Output = String;
    type Error = io::Error;

    fn description(&self) -> String {
        "写入文件（不存在则创建，存在则覆盖）".into()
    }
    fn parameters(&self) -> Value {
        args_schema::<WriteArgs>()
    }
    async fn call(&self, _: &mut ToolContext, args: WriteArgs) -> io::Result<String> {
        let file = self.0.join(&args.path);
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&file, &args.content)?;
        Ok(format!(
            "已写入 {}（{} 字节）",
            args.path,
            args.content.len()
        ))
    }
}

impl Tool for EditTool {
    const NAME: &'static str = "edit";
    type Args = EditArgs;
    type Output = String;
    type Error = io::Error;

    fn description(&self) -> String {
        "精确替换文件中的一段文本（old_text 必须唯一匹配）".into()
    }
    fn parameters(&self) -> Value {
        args_schema::<EditArgs>()
    }
    async fn call(&self, _: &mut ToolContext, args: EditArgs) -> io::Result<String> {
        let file = self.0.join(&args.path);
        let text = fs::read_to_string(&file)?;
        let count = text.matches(&args.old_text).count();
        if count != 1 {
            return Err(io::Error::other(format!(
                "old_text 需唯一匹配，实际匹配 {count} 处"
            )));
        }
        fs::write(&file, text.replacen(&args.old_text, &args.new_text, 1))?;
        Ok(format!("已编辑 {}", args.path))
    }
}

impl Tool for BashTool {
    const NAME: &'static str = "bash";
    type Args = BashArgs;
    type Output = String;
    type Error = io::Error;

    fn description(&self) -> String {
        "在工作目录下执行 shell 命令，返回退出码与输出".into()
    }
    fn parameters(&self) -> Value {
        args_schema::<BashArgs>()
    }
    async fn call(&self, _: &mut ToolContext, args: BashArgs) -> io::Result<String> {
        let (shell, flag) = if cfg!(windows) {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };
        let run = Command::new(shell)
            .arg(flag)
            .arg(&args.command)
            .current_dir(&self.0)
            .output();
        let out = timeout(Duration::from_secs(120), run)
            .await
            .map_err(|_| io::Error::other("命令超时（120 秒）"))??;
        Ok(clip(format!(
            "exit {}\n{}{}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )))
    }
}

// ---------------------------------------------------------------- 模型与会话

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelInfo {
    id: String,
    api: String,
    context_window: usize,
}

/// 读取 pi 的配置与凭证，创建 OpenCode Go 的 Chat Completions 模型，并返回上下文窗口大小。
fn load_model(id: &str) -> Res<(DynModel<Completion>, usize)> {
    let dir = home().join(".pi").join("agent");
    let store: Value = read_json(&dir.join("models-store.json"))?;
    let models: Vec<ModelInfo> = serde_json::from_value(store[PROVIDER]["models"].clone())?;
    let info = models
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| format!("pi 配置中找不到模型 {PROVIDER}:{id}"))?;
    if info.api != "openai-completions" {
        return Err(format!(
            "模型 {id} 使用 {} 接口，本示例只支持 openai-completions",
            info.api
        )
        .into());
    }
    let auth: Value = read_json(&dir.join("auth.json"))?;
    let key = auth[PROVIDER]["key"]
        .as_str()
        .ok_or("auth.json 中缺少 opencode-go 的 key")?;
    Ok((
        opencode::go_new(key.to_owned()).chat(id).erase(),
        info.context_window,
    ))
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Res<T> {
    let text = fs::read_to_string(path).map_err(|e| {
        format!(
            "读取 {} 失败（请先用 pi 完成登录与模型配置）: {e}",
            path.display()
        )
    })?;
    Ok(serde_json::from_str(&text)?)
}

/// 读取 JSONL 会话（每行一条 Message）；文件不存在则为空历史。
fn load(path: &Path) -> Res<Vec<Message>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    fs::read_to_string(path)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<Message>(line).map_err(Into::into))
        .collect()
}

fn append(path: &Path, messages: &[Message]) -> Res {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    for message in messages {
        writeln!(file, "{}", serde_json::to_string(message)?)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- 小工具函数

fn system_prompt(cwd: &Path) -> String {
    format!(
        "你是一个在 {0} 下工作的 coding agent。文件工具的相对路径基于 {0}。\
         先读代码再动手，改完自己验证；回复保持简洁，不要复述工具输出。",
        cwd.display()
    )
}

/// 由目录生成稳定的会话 ID（FNV-1a 哈希），同一目录总是续接同一会话。
fn dir_id(cwd: &Path) -> String {
    let hash = cwd
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}

fn now_id() -> String {
    format!(
        "{:x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}

fn home() -> PathBuf {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// 工具输出超过 10 万字符时截断。
fn clip(text: String) -> String {
    match text.char_indices().nth(100_000) {
        Some((end, _)) => format!("{}\n…（输出过长，已截断）", &text[..end]),
        None => text,
    }
}

/// 压缩空白并截断到 120 个字符，避免工具输出刷屏。
fn preview(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match flat.char_indices().nth(120) {
        Some((end, _)) => format!("{}…", &flat[..end]),
        None => flat,
    }
}

fn text_of(content: &[ToolResultContent]) -> String {
    content
        .iter()
        .filter_map(|part| match part {
            ToolResultContent::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}
```