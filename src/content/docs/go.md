---
title: go
---

## 设置国内镜像

```bash
go env -w GOPROXY=https://goproxy.cn,direct

go env -w GOPRIVATE=git.company.com,github.com/org/private
```