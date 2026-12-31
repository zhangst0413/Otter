---
title: llama-cpp
---

先在 [llama.cpp 官方预构建页面](https://github.com/ggml-org/llama.cpp/releases)下载预编译文件。windows核显可下载`Windows x64 (Vulkan)`文件；cuda等环境比较特殊的，需要下载`Windows x64 (CUDA 13) - CUDA 13.5 DLLs`两个文件，并将cuda dll解压放到前者的文件夹下

还可在 [非官方ik-llama.cpp](https://github.com/zhangst0413/ik_llama.cpp/releases) 下载cpu优化版构建包

## 模型能力测试

洗车难题：

```
我想洗车，洗车店距离我家 50 米，你建议我开车去还是走路去？
```

鹈鹕骑车：

```
创建一个HTML，内容是SVG绘制一个鹈鹕骑自行车的2D动画
```


## qwen4-35b-a3b

ik-llama.cpp启动命令：

```bash
llama-server-windows-x64-avx512\llama-server `
  -m Qwen4-35B-A3B-GSQ-RCO-IQ2_S-00001-of-00002.gguf `
  -t 8 -tb 8 -ngl 0 -fa on `
  -c 131072 -np 1 `
  -ctk q8_0 -ctv q8_0 -ictk q8_0 `
  -dple -rtr -muge `
  -ub 1024 `
  -cram 512 -ctx-ckpt 4 `
  --spec-type mtp:n_max=1,p_min=0.0 `
  --samplers "top_k;top_p;temperature" `
  --temp 1 --top-p 0.95 --top-k 20 --min-p 0 `
  --presence-penalty 0 --repeat-penalty 1 `
  --reasoning-effort high `
  --jinja --no-warmup `
  --host 127.0.0.1 --port 9931
```

原版llama.cpp启动命令：

```bash
llama-b12977-bin-win-vulkan-x64/llama-server `
    -m Qwen4-35B-A3B-UD-IQ2_XXS-00001-of-00002.gguf `
    --spec-type draft-mtp --spec-draft-n-max 2 `
    --load-mode mmap --lazy-mode on -ot per_layer_token_embd=CPU `
    --temp 1.0 --top-p 0.95 --top-k 20 --min-p 0.01 `
    --presence-penalty 1.5 --repeat-penalty 1.0 `
    -np 1 -fa on -t 8 --reasoning-effort high `
    -c 131072 -b 4096 -ub 2048
```

## clef

```bash
llama-b11869-bin-win-vulkan-x64/llama-server `
-m Cloudflare_clef-IQ4_XS.gguf `
-mm mmproj-Cloudflare_clef-bf16.gguf
```