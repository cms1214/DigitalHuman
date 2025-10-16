#!/usr/bin/env python3
# -*- coding: utf-8 -*-

import re

# 读取文件内容
with open('src/main.rs', 'r', encoding='utf-8') as f:
    content = f.read()

# 定义要替换的新内容
new_chat_content = '''            <!-- 聊天面板头部 -->
            <div class="chat-panel-header" style="
                padding: 16px;
                background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                color: white;
                display: flex;
                justify-content: space-between;
                align-items: center;
                border-bottom: 1px solid rgba(255,255,255,0.1);
            ">
                <h3 style="margin: 0; font-size: 16px; font-weight: 600;">数字人对话</h3>
                <div class="connection-status" style="display: flex; align-items: center; gap: 8px;">
                    <span id="connection-status" style="font-size: 12px;">连接中...</span>
                    <button id="reconnect-btn" style="
                        background: rgba(255,255,255,0.2);
                        border: 1px solid rgba(255,255,255,0.3);
                        color: white;
                        padding: 4px 8px;
                        border-radius: 4px;
                        font-size: 12px;
                        cursor: pointer;
                    ">重连</button>
                </div>
            </div>
            
            <!-- 聊天消息区域 -->
            <div class="chat-messages" id="chat-messages" style="
                flex: 1;
                overflow-y: auto;
                padding: 16px;
                display: flex;
                flex-direction: column;
                gap: 12px;
                background: white;
            ">
                <!-- 消息将通过JavaScript动态添加 -->
            </div>
            
            <!-- 聊天输入区域 -->
            <div class="chat-input" style="
                padding: 16px;
                background: #f8f9fa;
                border-top: 1px solid #e9ecef;
            ">
                <div class="input-row" style="display: flex; gap: 8px; margin-bottom: 8px;">
                    <input type="text" id="chat-input" placeholder="输入消息..." style="
                        flex: 1;
                        padding: 10px 12px;
                        border: 1px solid #ddd;
                        border-radius: 6px;
                        font-size: 14px;
                        outline: none;
                    " />
                    <button id="send-btn" style="
                        background: #409eff;
                        color: white;
                        border: none;
                        padding: 10px 16px;
                        border-radius: 6px;
                        cursor: pointer;
                        font-size: 14px;
                    ">发送</button>
                </div>
                
                <!-- 控制按钮区域 -->
                <div class="control-buttons" style="
                    display: flex;
                    gap: 8px;
                    flex-wrap: wrap;
                ">
                    <button id="record-btn" style="
                        background: #67c23a;
                        color: white;
                        border: none;
                        padding: 8px 12px;
                        border-radius: 4px;
                        cursor: pointer;
                        font-size: 12px;
                    ">开始录音</button>
                    <button id="clear-memory-btn" style="
                        background: #e6a23c;
                        color: white;
                        border: none;
                        padding: 8px 12px;
                        border-radius: 4px;
                        cursor: pointer;
                        font-size: 12px;
                    ">清除记忆</button>
                    <button id="interrupt-btn" style="
                        background: #f56c6c;
                        color: white;
                        border: none;
                        padding: 8px 12px;
                        border-radius: 4px;
                        cursor: pointer;
                        font-size: 12px;
                    ">打断对话</button>
                </div>
            </div>'''

# 定义要替换的旧内容（占位符部分）
old_pattern = r'            <!-- 聊天面板内容将通过JavaScript动态加载 -->\s*\n\s*<div id="chat-panel-content" style="width: 100%; height: 100%;">\s*\n\s*<div style="padding: 20px; text-align: center; color: #666;">\s*\n\s*聊天面板加载中\.\.\.\s*\n\s*</div>\s*\n\s*</div>'

# 执行替换
new_content = re.sub(old_pattern, new_chat_content, content, flags=re.MULTILINE)

# 写回文件
with open('src/main.rs', 'w', encoding='utf-8') as f:
    f.write(new_content)

print("✅ 聊天面板HTML已成功替换！")
print("🔧 现在可以重新编译项目了：cargo build")
