#!/usr/bin/env node
/**
 * 重新生成 scripts/hljs-trimmed.js（精简版 highlight.js）。
 *
 * 需要先安装依赖：
 *     npm i highlight.js@10.1.1 esbuild
 *
 * 然后运行：
 *     node scripts/build_hljs.js
 *
 * 重要：highlight.js 版本必须与 mdBook 内嵌的版本一致（10.1.1）。
 * mdBook 的 book.js 调用的是 hljs.highlightBlock()，该 API 在 v11 中已被移除，
 * 换用其他版本会导致代码高亮静默失效。
 */
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const { spawnSync } = require('child_process');

// 站点实际用到 + 常见文档语言。增删这里即可调整体积。
const LANGS = [
  'bash', 'typescript', 'yaml', 'json',
  'javascript', 'xml', 'css', 'ini', 'diff', 'markdown', 'python',
];

const root = path.resolve(__dirname, '..');
const entry = path.join(root, '.hljs-entry.js');
const outFile = path.join(__dirname, 'hljs-trimmed.js');
const tmpOut = path.join(root, '.hljs-out.js');

let src = "import hljs from 'highlight.js/lib/core';\n";
for (const lang of LANGS) {
  src += `import ${lang} from 'highlight.js/lib/languages/${lang}';\n`;
}
src += `\nconst langs = { ${LANGS.join(', ')} };\n`;
src += 'for (const [name, def] of Object.entries(langs)) hljs.registerLanguage(name, def);\n';
src += 'window.hljs = hljs;\n';
fs.writeFileSync(entry, src);

const r = spawnSync(
  'npx',
  ['esbuild', entry, '--bundle', '--minify', '--format=iife',
   '--target=es2017', `--outfile=${tmpOut}`, '--log-level=warning'],
  { stdio: 'inherit', shell: true, cwd: root }
);
fs.unlinkSync(entry);
if (r.status !== 0) {
  console.error('esbuild failed');
  process.exit(r.status || 1);
}

const body = fs.readFileSync(tmpOut);
fs.unlinkSync(tmpOut);

const raw = body.length;
const gz = zlib.gzipSync(body, { level: 9 }).length;
const kb = (n) => (n / 1024).toFixed(1);

// 头部注释由脚本生成，保证重新生成时不会丢失
const header = `/*!
 * highlight.js 10.1.1 (精简构建) — 本仓库 mdBook 站点专用
 * 只打包站点用到的 ${LANGS.length} 种语言，替换 mdBook 内嵌的 48 语言全量包：
 *   全量 134.3 KB (gzip 45.1 KB)  ->  本文件 ${kb(raw)} KB (gzip ${kb(gz)} KB)
 * 语言: ${LANGS.join(' ')}
 *
 * 重新生成（需 node + npm）：
 *   npm i highlight.js@10.1.1 esbuild
 *   node scripts/build_hljs.js
 *
 * 版本必须锁定 10.1.1：mdBook 的 book.js 调用 hljs.highlightBlock()，
 * 该 API 在 highlight.js v11 中已移除。
 */
`;
fs.writeFileSync(outFile, Buffer.concat([Buffer.from(header, 'utf8'), body]));
console.log(`built ${path.relative(root, outFile)} — ${LANGS.length} langs, ${kb(raw)} KB (gzip ${kb(gz)} KB)`);
