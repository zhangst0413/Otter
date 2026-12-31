---
title: playwright
---

## 非持久化示例

```py
import os
import random
import time

from playwright.sync_api import sync_playwright


def automatic_login():
    p = sync_playwright().start()
    # 改为非持久化上下文启动，不加载任何缓存
    browser = p.chromium.launch(
        channel="msedge",
        headless=False,
        args=[
            "--disable-blink-features=AutomationControlled",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-infobars",
            "--test-type",
            "--start-minimized",
            "--window-size=1280,720",  # 明确指定窗口大小
        ],
    )

    # 设置上下文窗口大小为1280x720
    context = browser.new_context(
        viewport={"width": 1280, "height": 720},  # 设置视口大小
        user_agent=None,  # 使用默认UA
    )

    page = context.new_page()
    page.add_init_script("""
        Object.defineProperty(navigator, 'webdriver', {get: () => undefined});
    """)

    page.goto("https://www.baidu.com", timeout=0)
    print("✅ 已自动打开百度，光标已定位输入框")

    return p, browser, context, page


def automatic_questioning(page, question: str):
    """
    光标已自动在输入框，直接输入问题 + 回车发送
    """
    print(f"\n💬 自动输入问题：{question}")
    time.sleep(5)  # 等待页面加载完毕
    page.bring_to_front()  # 将在地址栏的光标切换到标签页上

    # 随机间隔打字（0.1~1秒随机波动）
    for char in question:
        page.keyboard.type(char)
        delay = random.uniform(0.1, 1)  # 100~1000ms随机间隔
        time.sleep(delay)

    time.sleep(0.3)
    # 回车发送
    page.keyboard.press("Enter")
    print("✅ 问题已发送，等待回答...")

    # 等待搜索结果加载
    time.sleep(5)

    # 截屏并保存到脚本当前路径
    screenshot_path = os.path.join(
        os.path.dirname(os.path.abspath(__file__)), f"screenshot_{int(time.time())}.png"
    )
    page.screenshot(path=screenshot_path, full_page=True)
    print(f"✅ 截图已保存：{screenshot_path}")

    print("\n💡 全部流程执行完毕！等待浏览器关闭...")
    time.sleep(3)  # 给用户一点时间查看结果
    page.wait_for_event("close", timeout=0)


def main(question: str):
    p = None
    browser = None
    context = None
    try:
        p, browser, context, page = automatic_login()
        automatic_questioning(page, question)

    except Exception as e:
        print(f"\n❌ 执行失败：{str(e)}")
        import traceback

        traceback.print_exc()
        input("\n按回车键关闭程序...")
    finally:
        if context:
            context.close()
        if browser:
            browser.close()
        if p:
            p.stop()


if __name__ == "__main__":
    question = "今天东莞的天气如何"
    main(question=question)
```