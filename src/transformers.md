## 文本分类

模型训练：

```py
# uv 环境下可运行如下命令下载模型：
# uv run modelscope download --model pengzhendong/chinese-lert-base --local_dir models/chinese-lert-base

import evaluate
import numpy as np
from datasets import load_dataset
from transformers import AutoModelForSequenceClassification
from transformers import AutoTokenizer
from transformers import DataCollatorWithPadding
from transformers import TrainingArguments, Trainer

EPOCHS = 5  # 模型学习训练集的轮次
BATCH_SIZE = 4  # 模型并行学习的样本数量
LABEL_HEADER = "sentiment"  # 标签的表头名
TEXT_HEADER = "text_a"  # 文本句子的表头名
PRETRAINED_MODEL_NAME_OR_PATH = "../../models/chinese-lert-base"  # 预训练模型路径
CSV_PATH = (
    "../../datasets/label_studio文本分类数据集.csv"  # label-studio标注的文本分类数据集路径
)
OUPUT_CHECKPOINT_PATH = "../../models/text_classification_checkpoint"  # 训练过程中产生的模型文件
OUTPUT_MODEL_PATH = "../../models/text_classification_model"  # 微调后的文本分类模型路径
VAL_SIZE = 0.1  # 验证集的占比
MAX_LENGTH = 256  # 输入文本的token长度，lert模型最大只能是512
ACCURACY_PATH = "../../common/accuracy.py"  # 评估脚本本地路径

# 从本地加载数据集
dataset = load_dataset("csv", data_files=CSV_PATH)
dataset = dataset.select_columns([LABEL_HEADER, TEXT_HEADER])
dataset = dataset.rename_column(LABEL_HEADER, "label")
dataset = dataset.rename_column(TEXT_HEADER, "text")
print(dataset)

# 获取标签和数字的映射关系
labels = dataset["train"]["label"]
id2label = {}
label2id = {}
unique_labels = set(labels)
num_labels = len(unique_labels)
for index, label in enumerate(unique_labels):
    id2label[index] = label
    label2id[label] = index
print("文本分类映射关系：", label2id)

# 将中文标签转换为数字
dataset = dataset.map(
    lambda str_value: {"label": label2id[str_value]}, input_columns="label"
)

# 拆分训练集和验证集
splits = dataset["train"].train_test_split(test_size=VAL_SIZE)

# 加载文本转数字工具
tokenizer = AutoTokenizer.from_pretrained(
    PRETRAINED_MODEL_NAME_OR_PATH,
    use_fast=True,
    max_length=MAX_LENGTH,
    truncation=True,
    padding="max_length",
)

# 定义文本转数字的函数，其中设置了过长文本的截断
def preprocess_function(examples):
    return tokenizer(examples["text"])


tokenized_imdb = splits.map(preprocess_function, batched=True)

# 设置短文本动态填充的参数
data_collator = DataCollatorWithPadding(tokenizer=tokenizer)

accuracy = evaluate.load(ACCURACY_PATH)

# 定义评估模型的函数
def compute_metrics(eval_pred):
    predictions, labels = eval_pred
    predictions = np.argmax(predictions, axis=1)
    return accuracy.compute(predictions=predictions, references=labels)

# 加载预训练模型，将其应用文本分类任务
model = AutoModelForSequenceClassification.from_pretrained(
    PRETRAINED_MODEL_NAME_OR_PATH,
    num_labels=num_labels,
    id2label=id2label,
    label2id=label2id, 
)

# 使得模型的tensor连续，避免报错
for param in model.parameters():
    param.data = param.data.contiguous()

# 定义模型训练参数
training_args = TrainingArguments(
    output_dir=OUPUT_CHECKPOINT_PATH,
    learning_rate=2e-5,
    per_device_train_batch_size=BATCH_SIZE,
    per_device_eval_batch_size=BATCH_SIZE,
    num_train_epochs=EPOCHS,
    weight_decay=0.01,
    eval_strategy="epoch",
    save_strategy="epoch",
    load_best_model_at_end=True,
    save_total_limit=1,
    fp16=True,
)

trainer = Trainer(
    model=model,
    args=training_args,
    train_dataset=tokenized_imdb["train"],
    eval_dataset=tokenized_imdb["test"],
    tokenizer=tokenizer,
    data_collator=data_collator,
    compute_metrics=compute_metrics,
)

trainer.train() 
model.save_pretrained(OUTPUT_MODEL_PATH)
tokenizer.save_pretrained(OUTPUT_MODEL_PATH)
```

模型推理：

```py
from transformers import pipeline
 

model = AutoModelForSequenceClassification.from_pretrained(
    OUTPUT_MODEL_PATH,
    low_cpu_mem_usage=True,  
    attn_implementation="sdpa",  
    device_map="cpu",  
)
model.eval()
tokenizer = AutoTokenizer.from_pretrained(    
    OUTPUT_MODEL_PATH,
    use_fast=True,
    max_length=MAX_LENGTH,
    truncation=True,
    padding="max_length",
)
classifier = pipeline(
    task="text-classification",
    model=model,
    tokenizer=tokenizer,
    batch_size=16
)

text_list = ["猩红女巫美哭了，为何要弄我大快银 嘤嘤嘤"]
print(classifier(text_list))
```

## 实体识别

模型训练：

```py
# uv 环境下可运行如下命令下载模型：
# uv run modelscope download --model pengzhendong/chinese-lert-base --local_dir models/chinese-lert-base

import datasets
import evaluate
import numpy as np
import pandas as pd
from transformers import AutoModelForTokenClassification
from transformers import AutoTokenizer
from transformers import DataCollatorForTokenClassification
from transformers import TrainingArguments, Trainer

EPOCHS = 10  # 模型学习训练集的轮次
BATCH_SIZE = 4  # 模型并行学习的样本数量
PRETRAINED_MODEL_NAME_OR_PATH = "../../models/chinese-lert-base"  # 预训练模型路径
CSV_PATH = (
    "../../datasets/label_studio实体识别数据集.csv"  # label-studio标注的实体识别数据集路径
)
OUPUT_CHECKPOINT_PATH = (
    "../../models/token_classification_checkpoint"  # 训练过程中产生的模型文件
)
OUTPUT_MODEL_PATH = "../../models/token_classification_model"  # 微调后的文本分类模型路径
VAL_SIZE = 0.1  # 验证集的占比
MAX_LENGTH = 256  # 输入文本的token长度，lert模型最大只能是512
SEQEVAL_PATH = "../../common/seqeval.py"  # 评估脚本本地路径

# 读取从label-stuido打标好的序列标注文件
data = pd.read_csv(CSV_PATH)

# 数据处理和转换
formatted_data = []
label_set = set()  # 用集合存储标签，用于获取标签和数字的映射关系
for idx, row in data.iterrows():
    tokens = list(row["text"])  # 将文本拆分为单词列表
    ner_tags = ["O"] * len(tokens)  # 初始化标签列表，默认为非实体('0')
    if isinstance(row["label"], str):
        entities = eval(row["label"])  # 提取实体注释
        for entity in entities:
            start = entity["start"]
            end = entity["end"]
            label = entity["labels"][0]
            label_set.add(label)
            ner_tags[start] = f"B-{label}"  # 实体开头位置标记为'B-实体类别'
            for i in range(start + 1, end):
                ner_tags[i] = f"I-{label}"  # 实体内部位置标记为'I-实体类别'
    formatted_data.append({"id": str(idx), "tokens": tokens, "ner_tags": ner_tags})

# 获取标签和数字的映射关系
label_name_list = ["O"]
for label_name in label_set:
    start_label_name = f"B-{label_name}"
    end_label_name = f"I-{label_name}"
    label_name_list.append(start_label_name)
    label_name_list.append(end_label_name)
label2id = {}
id2label = {}
for i, category in enumerate(label_name_list):
    label2id[category] = i
    id2label[i] = category

print("标签映射关系：", label2id)

# 将中文标签转换为数字
id_list = []
tokens_nested_list = []
ner_tags_nested_list = []
for item in formatted_data:
    id_list.append(item["id"])
    tokens_nested_list.append(item["tokens"])
    ner_tags_list = [label2id[str_label] for str_label in item["ner_tags"]]
    ner_tags_nested_list.append(ner_tags_list)

# 将数据转换为datasets.Dataset对象
data_dict = {
    "id": id_list,
    "tokens": tokens_nested_list,
    "ner_tags": ner_tags_nested_list,
}

dataset = datasets.Dataset.from_dict(data_dict)

# 使用 train_test_split 函数来拆分数据集
split_data = dataset.train_test_split(test_size=VAL_SIZE)
print(split_data)

tokenizer = AutoTokenizer.from_pretrained(
    PRETRAINED_MODEL_NAME_OR_PATH,
    use_fast=True,
    truncation=True,
    model_max_length=MAX_LENGTH,
    padding="max_length",
)

def tokenize_and_align_labels(examples):
    tokenized_inputs = tokenizer(
        examples["tokens"],
        is_split_into_words=True,
    )

    labels = []
    for i, label in enumerate(examples["ner_tags"]):
        word_ids = tokenized_inputs.word_ids(
            batch_index=i
        )  # 将标记映射到它们各自的单词。
        previous_word_idx = None
        label_ids = []
        for word_idx in word_ids:  # 将特殊字符设置为 -100。
            if word_idx is None:
                label_ids.append(-100)
            elif word_idx != previous_word_idx:  # 仅标记给定单词的第一个标记。
                label_ids.append(label[word_idx])
            else:
                label_ids.append(-100)
            previous_word_idx = word_idx
        labels.append(label_ids)

    tokenized_inputs["labels"] = labels
    return tokenized_inputs

tokenized_wnut = split_data.map(tokenize_and_align_labels, batched=True)

seqeval = evaluate.load(SEQEVAL_PATH)


def compute_metrics(p):
    predictions, labels = p
    predictions = np.argmax(predictions, axis=2)

    true_predictions = [
        [label_name_list[p] for (p, l) in zip(prediction, label) if l != -100]
        for prediction, label in zip(predictions, labels)
    ]
    true_labels = [
        [label_name_list[l] for (p, l) in zip(prediction, label) if l != -100]
        for prediction, label in zip(predictions, labels)
    ]

    results = seqeval.compute(predictions=true_predictions, references=true_labels)
    return {
        "accuracy": results["overall_accuracy"],
        "precision": results["overall_precision"],
        "recall": results["overall_recall"],
        "f1": results["overall_f1"],
    }

model = AutoModelForTokenClassification.from_pretrained(
    PRETRAINED_MODEL_NAME_OR_PATH,
    num_labels=len(label_name_list),
    id2label=id2label,
    label2id=label2id,
)

# 使得模型的tensor连续，避免报错
for param in model.parameters():
    param.data = param.data.contiguous()

training_args = TrainingArguments(
    output_dir=OUPUT_CHECKPOINT_PATH,
    learning_rate=2e-5,
    per_device_train_batch_size=BATCH_SIZE,
    per_device_eval_batch_size=BATCH_SIZE,
    num_train_epochs=EPOCHS,
    weight_decay=0.01,
    eval_strategy="epoch",
    save_strategy="epoch",
    load_best_model_at_end=True,
    save_total_limit=1,
    fp16=True,
)

data_collator = DataCollatorForTokenClassification(tokenizer=tokenizer)

trainer = Trainer(
    model=model,
    args=training_args,
    train_dataset=tokenized_wnut["train"],
    eval_dataset=tokenized_wnut["test"],
    tokenizer=tokenizer,
    data_collator=data_collator,
    compute_metrics=compute_metrics,
)

trainer.train()
model.save_pretrained(OUTPUT_MODEL_PATH)
tokenizer.save_pretrained(OUTPUT_MODEL_PATH)
```

模型推理：

```py
from transformers import pipeline

model = AutoModelForTokenClassification.from_pretrained(
    OUTPUT_MODEL_PATH,
    low_cpu_mem_usage=True,  
    attn_implementation="sdpa",  
    device_map="cpu",  
)
model.eval()
tokenizer = AutoTokenizer.from_pretrained(    
    OUTPUT_MODEL_PATH,
    use_fast=True,
    model_max_length=MAX_LENGTH,
    truncation=True,
    padding="max_length",
)
ner = pipeline(
    task="ner",
    model=model,
    tokenizer=tokenizer,
    batch_size=16,
    aggregation_strategy="simple"
)

text_list = ["猩红女巫太好看啦！钢铁侠也不赖"]
print(ner(text_list))
```

## 文本表征

```py
# uv 环境下可运行如下命令下载模型：
# uv run modelscope download --model BAAI/bge-m3 --local_dir models/bge-m3

from sentence_transformers import SentenceTransformer
sentences_1 = ["今天天气真不错"]
sentences_2 = ["今天天气晴朗"]
model = SentenceTransformer('../../models/bge-m3')
embeddings_1 = model.encode(sentences_1, normalize_embeddings=True)
embeddings_2 = model.encode(sentences_2, normalize_embeddings=True)

similarity = embeddings_1 @ embeddings_2.T
print(similarity)
```

