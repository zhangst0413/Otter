---
title: sd-cpp
---

## qwen-image-2.1-turbo

模型下载链接：

- [扩散主干网络](https://www.modelscope.cn/models/unsloth/Qwen-Image-2.1-Turbo-GGUF/file/view/master/qwen-image-2.1-turbo-Q4_K_M.gguf)

- [变分自编码器](https://www.modelscope.cn/models/Comfy-Org/Qwen-Image-2.1/file/view/master/vae%2Fqwen_image_2.1_vae_bf16.safetensors)

- [文本编码器](https://www.modelscope.cn/models/unsloth/Qwen3-VL-8B-Instruct-GGUF/file/view/master/Qwen3-VL-8B-Instruct-UD-Q4_K_XL.gguf)

- [视觉投影器](https://www.modelscope.cn/models/unsloth/Qwen3-VL-8B-Instruct-GGUF/file/view/master/mmproj-BF16.gguf)

若显存不够，可添加：`--offload-to-cpu`

启动命令：

```bash
sd-master-2f016e8-bin-Linux-Ubuntu-24.04-x86_64-vulkan/sd-server \
--diffusion-model qwen-image-2.1-turbo-Q4_K_M.gguf \
--vae qwen_image_2.1_vae_bf16.safetensors \
--llm Qwen3-VL-8B-Instruct-UD-Q4_K_XL.gguf \
--llm_vision mmproj-BF16.gguf \
-v --diffusion-fa -H 1024 -W 512 --steps 8 --cfg-scale 1.0 \
--sigmas qwen-image-2.1-turbo --sampling-method euler
```