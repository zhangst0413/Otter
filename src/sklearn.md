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