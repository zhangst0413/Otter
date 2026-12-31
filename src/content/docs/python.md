---
title: python
---

## uv 

安装uv：`pip install uv`

uv设置国内镜像源：环境变量添加`UV_DEFAULT_INDEX`，值为`https://mirrors.aliyun.com/pypi/simple`

初始化项目：`uv init --python=3.13`

接着创建虚拟环境：`uv venv`

新增包：`uv add numpy`

运行程序：`uv run main.py`

在某些特殊包，如pytorch，需要在`pyproject.toml`文件中设置索引，方式如下：

```toml
[tool.uv.sources]
torch = [
    { index = "pytorch-cpu" },
]

[[tool.uv.index]]
url = "https://mirrors.aliyun.com/pypi/simple"
default = true

[[tool.uv.index]]
name = "pytorch-cpu"
url = "https://mirrors.nju.edu.cn/pytorch/whl/cpu"
explicit = true
```


## ruff

在开发环境安装ruff：`uv add --dev ruff` 

在vs code中安装ruff插件：在插件中搜索ruff，安装Astral Software公司开发的插件，在py文件中，可右键，然后选择"格式化文档"，可对代码进行格式化，同时还可以使用快捷键ctrl + shift + p打开面板，选择"ruff: format imports"进一步格式化导入，代码看起来会更规范

可对项目进行语法检查：`uv run ruff check --fix`


## ty

在开发环境安装ruff：`uv add --dev ty`

在vs code中安装ty插件：在插件中搜索ty，安装Astral公司开发的插件

可对项目进行类型检查：`uv run ty check`


## pyinstaller和nuitka

pyinstaller打包速度快，但性能和安全性一般，而nuitka则反之。另外打包还分为单文件打包和文件夹打包，一般推荐文件夹格式，因为避免了解压，性能更好。最后如果你的代码对于安全性和环境要求不高，甚至不需要打包，直接在目标机器同步环境即可，或拷贝python环境

```bash
uv run pyinstaller -w -i NONE -F main.py
```

```bash
uv run nuitka `
--mode=onefile `
--enable-plugin=pyside6 `
--windows-console-mode=disable `
--include-windows-runtime-dlls=yes `
--remove-output `
--output-filename=myapp `
main.py
```

