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
