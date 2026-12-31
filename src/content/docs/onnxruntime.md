---
title: onnxruntime
---

## dinov3图片向量模型

```py
import time

import onnxruntime as ort
from transformers import AutoImageProcessor
from transformers.image_utils import load_image

# ===================== 1. 配置参数 =====================
url = "http://images.cocodataset.org/val2017/000000039769.jpg"
pretrained_model_name = "dinov3-vitb16-pretrain-lvd1689m-ONNX"
onnx_model_path = "dinov3-vitb16-pretrain-lvd1689m-ONNX/model.onnx"

processor = AutoImageProcessor.from_pretrained(pretrained_model_name)

# 加载图片
image = load_image(url)

# 创建ONNX Runtime会话
session = ort.InferenceSession(onnx_model_path, providers=["CPUExecutionProvider"])

start_time = time.time()
# 预处理：先返回 PyTorch 张量 (pt) —— 模型只支持这个格式
inputs = processor(images=image, return_tensors="pt")

# 关键：把 PyTorch tensor 转为 numpy 数组，给 ONNX 推理使用
pixel_values = inputs["pixel_values"].cpu().detach().numpy()
# 推理
outputs = session.run(
    ["pooler_output"],
    {"pixel_values": pixel_values},
)

pooled_output = outputs[0]
print(pooled_output[0][:5])
print("onnxruntime耗时:", time.time() - start_time)
```

## safetensor转onnx

```py
from optimum.onnxruntime import (
    AutoOptimizationConfig, ORTOptimizer, ORTModelForSequenceClassification
)

model_id = "../../models/text_classification_model"
save_dir = "../../models/text_classification_model_onnx"

# 加载一个 PyTorch 模型并将其导出为 ONNX 格式
model = ORTModelForSequenceClassification.from_pretrained(model_id, export=True)

# 创建优化器
optimizer = ORTOptimizer.from_pretrained(model)

# 通过创建相应的配置来定义优化策略
optimization_config = AutoOptimizationConfig.O3()

# 优化模型
optimizer.optimize(save_dir=save_dir, optimization_config=optimization_config)
```

然后即可使用onnx模型进行推理：

```py
import time
from transformers import AutoTokenizer
from optimum.onnxruntime import pipeline
from optimum.onnxruntime import ORTModelForSequenceClassification

model = ORTModelForSequenceClassification.from_pretrained(save_dir, file_name="model_optimized.onnx")
tokenizer = AutoTokenizer.from_pretrained(save_dir)
onnx_pipeline = pipeline("text-classification", model=model, tokenizer=tokenizer)

start_time = time.time()
print(onnx_pipeline("猩红女巫美哭了，为何要弄我大快银 嘤嘤嘤"))
print(f"耗时 {time.time() - start_time}")
```