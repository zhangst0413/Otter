# llama-cpp

先在 [llama.cpp 官方预构建页面](https://github.com/ggml-org/llama.cpp/releases)下载预编译文件。windows核显可下载`Windows x64 (Vulkan)`文件；cuda等环境比较特殊的，需要下载`Windows x64 (CUDA 13) - CUDA 13.5 DLLs`两个文件，并将cuda dll解压放到前者的文件夹下

## 模型能力测试

洗车难题：

```
我想洗车，洗车店距离我家 50 米，你建议我开车去还是走路去？
```

鹈鹕骑车：

```
创建一个HTML，内容是SVG绘制一个鹈鹕骑自行车的2D动画
```



## Inkling-2-Mini

```powershell
llama-b12823-bin-win-vulkan-x64/llama-server `
  -m Inkling-2-Mini-GSQ-RCO-IQ3_S.gguf `
  -ngl 99 -np 1 -fa on -t 8 --reasoning-effort medium `
  -c 65536 -b 4096 -ub 2048 -ctk q8_0 -ctv q8_0 `
  --temp 1.0 --top-p 1.0 --top-k 0 --min-p 0.0
```

## Qwen3.8-27B

```powershell
llama-b12823-bin-win-vulkan-x64/llama-server `
  -m Qwen3.8-27B-GSQ-RCO-IQ3_S-mtp.gguf `
  -ngl 99 -ngld 99 -np 1 -fa on -t 8 --reasoning-effort medium `
  -c 65536 -b 4096 -ub 2048 -ctk q8_0 -ctv q8_0 `
  --temp 1.0 --top-p 0.95 --top-k 20 --min-p 0.0 `
  --spec-type draft-mtp --spec-draft-n-max 2
```

## qwen3.8-flash-next

```bash
llama-b11382-bin-ubuntu-vulkan-x64/llama-b11382/llama-server \
-m Qwen3.8-Flash-Next-GSQ-RCO-Q2_0-00001-of-00002.gguf \
--jinja \
-c 32768 \
-ub 512 \
-np 1 \
-fa on \
-ctk q8_0 \
-ctv q8_0 \
--temp 0.6 \
--top-p 0.95 \
--top-k 20 \
--min-p 0.0 \
--presence-penalty 0.0 \
--repeat-penalty 1.0 \
-lm mmap --lazy-mode on
```

## DeepSeek-V4.1-Flash

```powershell
llama-b12014-bin-win-cpu-x64/llama-server `
-m DeepSeek-V4.1-Flash-1017-GSQ-RCO-IQ1_M-00001-of-00006.gguf `
-np 1 -c 32768 -b 2048 -ub 1024 -t 16 `
-lm mmap --lazy-mode on
```

## clef

```powershell
llama-b11869-bin-win-vulkan-x64/llama-server `
-m Cloudflare_clef-IQ4_XS.gguf `
-mm mmproj-Cloudflare_clef-bf16.gguf
```