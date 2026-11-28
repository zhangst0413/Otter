#!/usr/bin/env python3
"""mdBook 构建后处理（在 `mdbook build` 之后运行）。

做两件事：
  1. 把 mdBook 内嵌的 highlight.js（48 种语言，134 KB）换成 scripts/hljs-trimmed.js
     （11 种语言，40 KB），并删除已无引用的原文件。
  2. 给所有外部 <script src> 加 defer，让 <head> 里的 toc.js 不再阻塞首屏渲染。

用法:
    mdbook build && python3 scripts/postbuild.py
    python3 scripts/postbuild.py path/to/book     # 指定构建目录
"""

import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BOOK = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "book"

HLJS_SRC = ROOT / "scripts" / "hljs-trimmed.js"
HLJS_NAME = "hljs-trimmed.js"

# 只匹配「无属性的 <script src=...>」，已加过 defer 的不会被二次匹配（幂等）
DEFER_RE = re.compile(r'<script src="([^"]+\.js)"></script>')
# 必须在加 defer 之后匹配
HLJS_RE = re.compile(r'<script defer src="highlight-[0-9a-z]+\.js"></script>')


def main() -> int:
    if not BOOK.is_dir():
        print(f"error: book 目录不存在: {BOOK}", file=sys.stderr)
        return 1
    if not HLJS_SRC.is_file():
        print(f"error: 缺少 {HLJS_SRC}", file=sys.stderr)
        return 1

    shutil.copyfile(HLJS_SRC, BOOK / HLJS_NAME)

    pages = sorted(BOOK.rglob("*.html"))
    n_defer = n_swap = 0
    for page in pages:
        text = page.read_text(encoding="utf-8")
        new = text
        new, d = DEFER_RE.subn(r'<script defer src="\1"></script>', new)
        new, s = HLJS_RE.subn(f'<script defer src="{HLJS_NAME}"></script>', new)
        if new != text:
            page.write_text(new, encoding="utf-8")
        n_defer += d
        n_swap += s

    removed = 0
    for stale in BOOK.glob("highlight-*.js"):
        stale.unlink()
        removed += 1

    print(
        f"postbuild: {len(pages)} pages, defer+={n_defer}, "
        f"hljs swapped={n_swap}, removed {removed} file(s)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
