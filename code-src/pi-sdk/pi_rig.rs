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
