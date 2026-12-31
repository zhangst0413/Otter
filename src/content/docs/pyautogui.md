---
title: pyautogui
---

## 自动化操作计算器

```py
import time

import cv2
import numpy as np
import pyautogui
import pyperclip
from PIL import ImageGrab

pyautogui.PAUSE = 0.4


def find_multi_scale_template_edge(
    template_path, scale_range=(0.6, 1.6), step=0.08, threshold=0.5
):
    """边缘检测匹配 - 兼容深色/浅色模式"""
    template = cv2.imread(template_path, cv2.IMREAD_COLOR)
    if template is None:
        raise FileNotFoundError(f"模板图片不存在：{template_path}")

    # 提取模板边缘
    template_gray = cv2.cvtColor(template, cv2.COLOR_BGR2GRAY)
    template_edge = cv2.Canny(template_gray, 50, 150)

    # 截屏并提取边缘
    screen_img = ImageGrab.grab()
    screen = cv2.cvtColor(np.array(screen_img), cv2.COLOR_RGB2BGR)
    screen_gray = cv2.cvtColor(screen, cv2.COLOR_BGR2GRAY)
    screen_edge = cv2.Canny(screen_gray, 50, 150)

    h_tpl, w_tpl = template_edge.shape[:2]
    h_screen, w_screen = screen_edge.shape[:2]

    best_val = -1.0
    best_loc = None
    best_scale = 1.0

    scales = np.arange(scale_range[0], scale_range[1], step)

    for scale in reversed(scales):
        w_scaled = int(w_tpl * scale)
        h_scaled = int(h_tpl * scale)

        if w_scaled >= w_screen or h_scaled >= h_screen:
            continue

        resized_tpl = cv2.resize(
            template_edge, (w_scaled, h_scaled), interpolation=cv2.INTER_LINEAR
        )
        res = cv2.matchTemplate(screen_edge, resized_tpl, cv2.TM_CCOEFF_NORMED)
        _, max_val, _, max_loc = cv2.minMaxLoc(res)

        if max_val > best_val:
            best_val = max_val
            best_loc = max_loc
            best_scale = scale

        if best_val > 0.75:
            break

    if best_val < threshold:
        return None

    x, y = best_loc
    w = int(w_tpl * best_scale)
    h = int(h_tpl * best_scale)
    return (x, y, w, h)


def main():
    pyautogui.hotkey("win")
    time.sleep(0.6)

    pyperclip.copy("计算器")
    time.sleep(0.2)
    pyautogui.hotkey("ctrl", "v")
    time.sleep(0.4)

    pyautogui.press("enter")
    time.sleep(1.2)

    pyautogui.typewrite("1+1=")
    time.sleep(0.8)

    try:
        # 使用边缘检测匹配
        loc = find_multi_scale_template_edge(
            template_path="test1.png",
            scale_range=(0.6, 1.6),
            step=0.08,
            threshold=0.5,
        )

        if loc:
            x, y, w, h = loc
            print(f"匹配成功 位置：{loc}")
            cx = x + w // 2
            cy = y + h // 2
            pyautogui.click(cx, cy)
            print("已点击，任务完成")
        else:
            print("未匹配到 test1.png")
    except Exception as e:
        print("定位异常：", e)


if __name__ == "__main__":
    start = time.time()
    main()
    print(f"总耗时：{time.time() - start:.2f}s")
```