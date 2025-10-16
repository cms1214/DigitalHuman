#!/usr/bin/env python3
# -*- coding: utf-8 -*-

import re

# 读取JavaScript代码
with open('chat_panel_js.js', 'r', encoding='utf-8') as f:
    new_js_code = f.read()

# 读取main.rs文件
with open('src/main.rs', 'r', encoding='utf-8') as f:
    content = f.read()

# 定义要替换的旧内容（简单的初始化代码）
old_pattern = r'            // 初始化聊天面板\s*\n\s*document\.addEventListener\(\'DOMContentLoaded\', function\(\) \{\{\s*\n\s*console\.log\(\'聊天面板容器已创建，位置: \(\' \+ \'\{\}\' \+ \', \' \+ \'\{\}\' \+ \'\)\'\);\s*\n\s*// 这里可以添加更多的初始化逻辑\s*\n\s*\}\}\);\s*'

# 执行替换
new_content = re.sub(old_pattern, new_js_code, content, flags=re.MULTILINE | re.DOTALL)

# 写回文件
with open('src/main.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)

print("✅ 聊天面板JavaScript功能已成功集成！")
print("🔧 现在可以重新编译项目了：cargo build")



