<p align="center">
  <picture>
    <source
      srcset="src/images/Otter_logo-280.webp 280w, src/images/Otter_logo.webp 420w"
      sizes="140px" type="image/webp">
    <img src="src/images/Otter_logo.png" alt="Otter logo" width="140" height="150">
  </picture>
</p>

<p align="center">
  <sub>
    🌐 <a href="https://zhangst0413.github.io/Otter/">官方网站</a>
    &nbsp;·&nbsp;
    📺 <a href="https://space.bilibili.com/28606893">B 站</a>
  </sub>
</p>

<h3 align="center">Otter 是一个 AI 知识汇总项目</h3>


## 官方链接

页首 logo 下方的两个小图标是官方入口，点击即可访问：

| 图标 | 含义 | 链接 |
| --- | --- | --- |
| 🌐 蓝色地球 | **官方网站**：也就是本站，内容最全、持续更新 | <https://zhangst0413.github.io/Otter/> |
| 📺 小电视 | **B 站**：视频教程与项目更新动态 | <https://space.bilibili.com/28606893> |

## 官网的启动与构建

启动：`mdbook serve --open`

构建：`mdbook build && python3 scripts/postbuild.py`，然后将 book 目录下的文件部署即可。
（`scripts/postbuild.py` 会把 mdBook 内嵌的 highlight.js 换成精简版并给脚本加 `defer`；
GitHub Actions 已自动执行这两步，见 `.github/workflows/deploy.yml`。
注意：`mdbook serve` 不会执行后处理，本地预览到的仍是未优化版本。）

