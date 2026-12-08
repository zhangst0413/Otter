# markitdown-sdk

把文件夹内所有文件批量转换为 Markdown（保留原目录层级）。图片默认通过 opencode-go
的 `hy4-flash` 大模型生成描述，其他格式由 [MarkItDown](https://github.com/microsoft/markitdown)
在本地转换。依赖已包含 `markitdown[all]` 和 `openai`。

## 环境准备

需要 Python 3.13+ 和 [uv](https://docs.astral.sh/uv/)：

```bash
uv sync
```

## 使用

```bash
uv run python batch_to_markdown.py ./docs               # 输出到 ./docs_md
uv run python batch_to_markdown.py ./docs -o ./out      # 指定输出目录
uv run python batch_to_markdown.py ./docs --no-llm      # 纯本地转换
```

- 递归处理整个文件夹，输出保留原后缀以避免同名冲突（`report.pdf` → `report.pdf.md`）。
- 不支持的格式和已有 `.md` 文件会跳过，不影响其余文件。
- 复用单个 `MarkItDown` 实例和模型客户端；图片描述遇偶发断连会重试。

## 模型配置

`~/.pi/agent/auth.json` 提供 `opencode-go.key`，`~/.pi/agent/models-store.json` 提供
`hy4-flash.baseUrl`；请求头带 opencode-go 必需的 `x-opencode-session`。
可用环境变量 `OPENCODE_API_KEY`、`OPENCODE_BASE_URL`、`OPENCODE_SESSION_ID` 覆盖。
配置缺失时自动退化为不调用大模型的本地转换。

## 官方示例转换

官方源码已放在 `refer/markitdown-main`，其测试样例位于
`refer/markitdown-main/packages/markitdown/tests/test_files`。批量转换命令：

```bash
uv run python batch_to_markdown.py ./refer/markitdown-main/packages/markitdown/tests/test_files -o ./official_examples_md
```

不调用大模型（仅本地转换）时加上 `--no-llm`：

```bash
uv run python batch_to_markdown.py ./refer/markitdown-main/packages/markitdown/tests/test_files -o ./official_examples_md --no-llm
```

`expected_outputs/` 里的 `.md` 文件会自动跳过；下方的实测统计来自早期版本的 21 个样例，
当前源码中的样例数量可能更多。

## 实测效果

以 MarkItDown 官方测试集中的 21 个真实文件运行上述脚本，15 个成功转换，覆盖：

| 输入 | 输出效果 |
| --- | --- |
| DOCX | 标题层级、正文、列表保留 |
| PDF | 正文按页提取 |
| PPTX | 按幻灯片编号输出标题、正文、图片引用 |
| XLS / XLSX | 按工作表输出 Markdown 表格 |
| CSV（含日文） | 表格保留，中文/日文正常 |
| JSON / IPYNB | 代码块、单元格内容保留 |
| HTML / Bing 搜索页 / Wikipedia 页 | 链接、标题、列表转换 |
| EPUB | 元数据 + 章节正文 |
| Outlook MSG | 发件人/收件人/主题/正文 |
| RSS / ZIP | 条目摘要；ZIP 内每个文件依次转换 |
| 小尺寸图片 | 输出 `# Description:` + hy4-flash 中文描述 |

限制：
- MP3 / M4A / WAV 的转写依赖 Google 语音接口，当前网络下连接失败，会跳过；
- 较大/复杂的图片调用视觉模型时偶发 `Connection error`，脚本会重试，仍失败则跳过；
- 无法识别的二进制文件（如 `.bin`、`.lock`）按不支持格式跳过。
