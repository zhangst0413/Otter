---
title: markitdown
---

## 多种格式文件转为markdown

```py
"""批量把文件夹里的文件转换成 Markdown（结构保留，按原目录层级输出）。

    uv run python batch_to_markdown.py ./docs
    uv run python batch_to_markdown.py ./docs -o ./docs_md --no-llm

输出名保留原后缀，例如 report.pdf -> report.pdf.md，避免同名文件互相覆盖。
默认用 opencode-go 的 hy4-flash 为图片生成描述；凭据从 ~/.pi/agent 读取，
也可用 OPENCODE_API_KEY / OPENCODE_BASE_URL / OPENCODE_SESSION_ID 覆盖。
"""

from __future__ import annotations

import argparse
import io
import json
import os
import sys
from pathlib import Path

from markitdown import MarkItDown, MarkItDownException
from openai import OpenAI, OpenAIError

IMAGE_SUFFIXES = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"}


def llm_client() -> OpenAI:
    """构造指向 opencode-go 的 OpenAI 兼容客户端。"""
    cfg = Path.home() / ".pi" / "agent"
    key = (
        os.getenv("OPENCODE_API_KEY")
        or json.loads((cfg / "auth.json").read_text(encoding="utf-8"))["opencode-go"][
            "key"
        ]
    )
    models = json.loads((cfg / "models-store.json").read_text(encoding="utf-8"))[
        "opencode-go"
    ]["models"]
    base_url = os.getenv("OPENCODE_BASE_URL") or next(
        m["baseUrl"] for m in models if m["id"] == "hy4-flash"
    )
    session = (
        os.getenv("OPENCODE_SESSION_ID")
        or os.getenv("PI_SESSION_ID")
        or "markitdown-example"
    )
    return OpenAI(
        api_key=key,
        base_url=base_url,
        max_retries=0,  # 由下方循环控制重试次数，避免指数退避拖慢批量任务
        default_headers={"x-opencode-session": session},
    )


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("folder", type=Path, help="待转换的文件夹")
    p.add_argument("-o", "--output", type=Path, help="输出目录，默认 <folder>_md")
    p.add_argument("--no-llm", action="store_true", help="不调用大模型描述图片")
    args = p.parse_args()

    src = args.folder.expanduser().resolve()
    out = (args.output or src.with_name(src.name + "_md")).expanduser().resolve()
    if not src.is_dir():
        p.error(f"不是文件夹: {src}")
    if out == src:
        p.error("输出目录不能与输入目录相同")
    out.mkdir(parents=True, exist_ok=True)
    if isinstance(sys.stdout, io.TextIOWrapper):
        sys.stdout.reconfigure(encoding="utf-8")

    llm: OpenAI | None = None
    if not args.no_llm:
        try:
            llm = llm_client()
        except (
            OSError,
            ValueError,
            KeyError,
            TypeError,
            StopIteration,
            OpenAIError,
        ) as exc:
            # 配置不可用时退化为纯本地转换
            print(f"未加载模型配置，跳过图片描述: {exc}", file=sys.stderr)
    # 复用同一个转换器，避免重复加载模型
    md = MarkItDown(llm_client=llm, llm_model="hy4-flash" if llm else None)

    ok = failed = 0
    for file in sorted(src.rglob("*")):
        if not file.is_file() or file.suffix.lower() == ".md" or out in file.parents:
            continue
        # 图片描述走远程接口，偶发断连时重试；本地转换只尝试一次
        for _ in range(3 if file.suffix.lower() in IMAGE_SUFFIXES else 1):
            try:
                text = md.convert_local(file).markdown
                break
            except (MarkItDownException, OSError) as exc:
                error = exc
        else:
            print(f"跳过 {file.relative_to(src)}: {type(error).__name__}")
            failed += 1
            continue
        target = out / (str(file.relative_to(src)) + ".md")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
        print(f"✓ {file.relative_to(src)} -> {target.relative_to(out)}")
        ok += 1
    print(f"完成: {ok} 个成功, {failed} 个跳过")


if __name__ == "__main__":
    main()
```