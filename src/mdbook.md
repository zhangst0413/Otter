# mdbook

[mdbook](https://rust-lang.github.io/mdBook/index.html)是rust官方出品的类gitbook项目，它可以从 Markdown 文件创建书籍

## mdbook的安装与使用

安装：在[发布页](https://github.com/rust-lang/mdBook/releases)下载当前系统对应的二进制文件，然后将二进制文件所在目录添加到环境变量

初始化项目： 

```bash
mdbook init my-first-book
```

启动项目：

```bash
cd my-first-book
mdbook serve --open
```

构建并发布：

```bash
mdbook build
```

然后将book目录下的文件部署即可


## mdbook的部署

可创建`.github\workflows\deploy.yml`文件并推送到远程分支

```yml
name: Deploy mdBook to GitHub Pages

on:
  push:
    branches:
      - main          # 只有推送到 main 分支才触发
    paths-ignore:     # 纯文档/协议类改动不必重新部署站点
      - 'LICENSE'
      - 'README.md'
      - '.gitignore'
      - 'book/**'     # book/ 已在 .gitignore 中，此处为防御性忽略

# 连推多次时取消排队中的旧任务，避免 gh-pages 被交错写入
concurrency:
  group: deploy-pages-${{ github.ref }}
  cancel-in-progress: true

jobs:
  deploy:
    runs-on: ubuntu-latest
    permissions:
      contents: write  # 必须：允许 Actions 向仓库写入（gh-pages 分支）

    steps:
      - name: Checkout
        uses: actions/checkout@v4
        with:
          submodules: false   # book/ 是被忽略的构建产物而非 submodule，显式关闭更稳妥

      - name: Install mdBook
        uses: peaceiris/actions-mdbook@v2
        with:
          mdbook-version: "0.5.4"   # 与本地 mdbook --version 对齐，保证 CI 产物一致

      - name: Show mdBook version
        run: mdbook --version

      - name: Build
        run: mdbook build

      - name: Deploy to GitHub Pages
        uses: peaceiris/actions-gh-pages@v4
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: ./book        # 只发布构建产物，勿把整个仓库推到 gh-pages
          force_orphan: true         # 每次单提交覆盖 gh-pages，历史干净、不会残留旧源码
          # cname: docs.example.com  # 若启用自定义域名再打开（同时保留仓库内 CNAME 文件）
```


然后在仓库的 `Settings` -> `Pages` 将部署分支设置为 `gh-pages`，部署目录为根目录，然后保存即可，等待一段时间后就会自动部署


## 性能优化

mdbook默认会使用一些国内较难访问的字体，这会导致网页访问变慢，可参考 [custom.css](https://github.com/zhangst0413/Otter/blob/main/custom.css) 和 [book.toml](https://github.com/zhangst0413/Otter/blob/main/book.toml) 修改字体

图片也是影响性能的一部分，可使用较低分辨率的图片，并将格式转换为webp。还可考虑裁剪一部分像素，例如裁剪四周得到圆角

代码高亮的js依赖文件默认支持很多种编程语法高亮，但我们一般只用到其中几种，所以可考虑移除大部分语法高亮，可参考 [scripts\build_hljs.js](https://github.com/zhangst0413/Otter/blob/main/scripts/build_hljs.js)、[scripts\postbuild.py](https://github.com/zhangst0413/Otter/blob/main/scripts/postbuild.py) 和 [.github\workflows\deploy.yml](https://github.com/zhangst0413/Otter/blob/main/.github/workflows/deploy.yml)