#!/usr/bin/env python3
# -*- coding: utf-8 -*-

# 读取main.rs文件
with open('src/main.rs', 'r', encoding='utf-8') as f:
    content = f.read()

# 读取新的JavaScript代码
with open('chat_panel_js.js', 'r', encoding='utf-8') as f:
    new_js = f.read()

# 简单的字符串替换
old_js = '''            // 初始化聊天面板
            document.addEventListener('DOMContentLoaded', function() {{
                console.log('聊天面板容器已创建，位置: (' + '{}' + ', ' + '{}' + ')');
                // 这里可以添加更多的初始化逻辑
            }});'''

# 执行替换
if old_js in content:
    new_content = content.replace(old_js, new_js)
    
    # 写回文件
    with open('src/main.rs', 'w', encoding='utf-8') as f:
        f.write(new_content)
    
    print("✅ 聊天面板JavaScript功能已成功集成！")
else:
    print("❌ 未找到要替换的内容")
    print("查找的内容:")
    print(repr(old_js))



