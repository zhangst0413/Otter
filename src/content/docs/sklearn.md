---
title: sklearn
---

## 文本聚类

```py
# 下载embedding模型
# uv run modelscope download --model BAAI/bge-m3 --local_dir models/bge-m3

import pandas as pd
from sentence_transformers import SentenceTransformer
from sklearn.cluster import AgglomerativeClustering

# 原始语料
corpus_texts = [
    "怎样使胡子不浓密！",
    "香港买手表哪里好",
    "在杭州手机到哪里买",
    "胡子长得太快怎么办？",
]
model = SentenceTransformer('../../models/bge-m3')
embeddings_1 = model.encode(corpus_texts, normalize_embeddings=True)

clustering = AgglomerativeClustering(n_clusters=None, distance_threshold=0.7).fit(embeddings_1)

output_df = pd.DataFrame()
output_df["文本"] = corpus_texts
output_df["聚类标签"] = clustering.labels_

print(output_df.head())
```

## 聚类

```py
import numpy as np
from sklearn.datasets import make_blobs
from sklearn.cluster import AgglomerativeClustering

CENTERS = [[1, 1], [-1, -1], [1, -1]]  # 聚类中心，指定数据点将围绕的三个中心坐标

# 设置随机种子为0，以确保每次运行代码时生成的随机数相同
np.random.seed(0)
# 计算中心的数量（即聚类的数量），这里是3
n_clusters = len(CENTERS)
# 使用make_blobs函数生成包含3000个样本的数据集
X, labels_true = make_blobs(n_samples=3000, centers=CENTERS, cluster_std=0.7)

clustering = AgglomerativeClustering(n_clusters=None, distance_threshold=0.7).fit(X)

print(clustering.labels_)
```

## 分类

数据预处理：

```py
import pandas as pd
from autogluon.tabular import TabularPredictor

LABEL_HEADER = "Transported"
TRAIN_CSV_PATH = "../../datasets/分类训练集.csv"
TEST_CSV_PATH = "../../datasets/分类测试集.csv"
OUTPUT_MODEL_PATH = "../../models/tabular_classification"  # 模型保存路径

df_train = pd.read_csv(TRAIN_CSV_PATH)

df_train[LABEL_HEADER] = df_train[LABEL_HEADER].apply(lambda x: 1 if x else 0)
df_test = pd.read_csv(TEST_CSV_PATH)
df_train.drop('PassengerId', axis=1, inplace=True)
df_test.drop('PassengerId', axis=1, inplace=True)
df_train[['First_Name', 'Last_Name']] = df_train['Name'].str.split(' ', expand=True)
df_test[['First_Name', 'Last_Name']] = df_test['Name'].str.split(' ', expand=True)
df_train[['Cabin_1', 'Cabin_2', 'Cabin_3']] = df_train['Cabin'].str.split('/', expand=True)
df_test[['Cabin_1', 'Cabin_2', 'Cabin_3']] = df_test['Cabin'].str.split('/', expand=True)
```

模型训练：

```py
# 启用最佳精度模式
predictor = TabularPredictor(label=LABEL_HEADER, path=OUTPUT_MODEL_PATH).fit(
    df_train, presets='experimental', time_limit=300
)
predictor.leaderboard()
```

模型推理：

```py
predictor = TabularPredictor.load(OUTPUT_MODEL_PATH)
y_pred = predictor.predict(df_test)
```

## 回归

```py
import pandas as pd
from autogluon.tabular import TabularPredictor

LABEL_HEADER = "SalePrice"
TRAIN_CSV_PATH = "../../datasets/回归训练集.csv"
TEST_CSV_PATH = "../../datasets/回归测试集.csv"
OUTPUT_MODEL_PATH = "../../models/tabular_regression"  # 模型保存路径

df_train = pd.read_csv(TRAIN_CSV_PATH)

df_test = pd.read_csv(TEST_CSV_PATH)

df_train.drop('Id', axis=1, inplace=True)
df_test.drop('Id', axis=1, inplace=True)

predictor = TabularPredictor(label=LABEL_HEADER, path=OUTPUT_MODEL_PATH).fit(
    df_train, presets="experimental", time_limit=120
)

predictor.leaderboard()

predictor = TabularPredictor.load(OUTPUT_MODEL_PATH)
y_pred = predictor.predict(df_test)
```

## 时间序列预测

```py
import pandas as pd
from autogluon.timeseries import TimeSeriesDataFrame, TimeSeriesPredictor

TRAIN_CSV_PATH = "../../datasets/时间序列预测训练集.csv"
TEST_CSV_PATH = "../../datasets/时间序列预测测试集.csv"
OUTPUT_MODEL_PATH = "../../models/time_series_forecasting_model" # 模型保存路径

# 因为训练集过大，所以请到 https://www.kaggle.com/competitions/store-sales-time-series-forecasting/data 下载 train.csv
df_train = pd.read_csv(TRAIN_CSV_PATH, parse_dates=["date"])

# 将数据转换为符合autogluon框架形式
df_train.drop(['id', 'onpromotion'], axis=1, inplace=True)
df_train = df_train.sort_values(by=['family', 'store_nbr', 'date'])
df_train['item_id'] = df_train.groupby(['family', 'store_nbr']).ngroup()
df_train = df_train.rename(columns={'date': 'timestamp'})
df_train = df_train.set_index(['item_id', 'timestamp'])

data = TimeSeriesDataFrame(df_train)

predictor = TimeSeriesPredictor(
    target="sales",
    prediction_length=16,
    eval_metric="RMSLE",
    freq="D",
    path=OUTPUT_MODEL_PATH
).fit(data)

predictor.leaderboard()

predictor = TimeSeriesPredictor.load(OUTPUT_MODEL_PATH)
predictions = predictor.predict(data)

df_train = df_train.reset_index()
df_train = df_train.loc[(df_train.timestamp > "2017-7-30")]

df_index = df_train[['store_nbr', 'family']]

predictions = predictions.reset_index()
predictions = predictions[['timestamp', 'mean']]

predictions = predictions.reset_index(drop=True)
df_index = df_index.reset_index(drop=True)

df_pre = pd.concat([predictions, df_index], axis = 1)

df_test = pd.read_csv(TEST_CSV_PATH, parse_dates=["date"])

df_test.drop(['id', 'onpromotion'], axis=1, inplace=True)
df_test = df_test.rename(columns={'date': 'timestamp'})

predictions = pd.merge(
    df_test,
    df_pre,
    left_on=["store_nbr", "family", "timestamp"],
    right_on=["store_nbr", "family", "timestamp"],
)
```
