---
title: starlight
---

[Starlight](https://starlight.astro.build/) 是基于 Astro 的文档站点框架，适合快速搭建文档、知识库和技术博客。

## 安装与初始化

使用官方模板创建项目：

```bash
npm create astro@latest -- --template starlight
```

进入项目目录并安装依赖：

```bash
cd my-docs
npm install
```

启动开发服务器：

```bash
npm run dev
```

构建生产站点：

```bash
npm run build
```

## Hello World

在 `src/content/docs/` 目录下新建 `hello.md`：

```md
---
title: Hello World
---

欢迎使用 Starlight！

## 第一个二级标题

这是一段简单的正文内容。
```

保存后访问 `http://localhost:4321/hello/` 即可看到页面。每个文档都必须包含 `title` 字段，Starlight 会自动将其渲染为页面标题。

## 配置侧边栏

在 `astro.config.mjs` 的 `starlight` 配置中添加侧边栏条目：

```js
starlight({
  title: 'My Docs',
  sidebar: ['hello'],
})
```

## 常用目录

- `src/content/docs/`：文档内容
- `src/assets/`：图片等资源
- `public/`：favicon 等静态文件
- `astro.config.mjs`：站点与侧边栏配置
