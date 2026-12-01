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
