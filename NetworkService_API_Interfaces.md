# NetworkService API接口文档

## 概述

本文档记录了NetworkService脚本中调用的所有API接口。基础URL为：`http://111.9.5.222:8083`

---

## 1. 认证相关API

### 1.1 用户登录

**接口地址：** `POST /api/auth/login`

**请求头：**
```
Content-Type: application/json
```

**请求参数：**
```json
{
    "loginIdentifier": "string",  // 用户名/手机号
    "password": "string"          // 密码
}
```

**响应格式：**
```json
{
    "accessToken": "string",      // 访问令牌
    "userId": "string"           // 用户ID
}
```

### 1.2 刷新访问令牌

**接口地址：** `POST /api/auth/refresh`

**请求头：**
```
Content-Type: application/json
```

**请求参数：**
```json
{
    // 空请求体，使用Cookie中的refreshToken
}
```

**响应格式：**
```json
{
    "accessToken": "string"      // 新的访问令牌
}
```

---

## 2. 项目管理API

### 2.1 获取当前工程列表

**接口地址：** `GET /api/engineering/current`

**请求头：**
```
Authorization: Bearer <access_token>
```

**响应格式：**
```json
[
    {
        "id": "string",                    // 工程ID
        "name": "string",                  // 工程名称
        "description": "string",           // 工程描述
        "userId": "string",               // 用户ID
        "createdAt": "string",            // 创建时间
        "updatedAt": "string",            // 更新时间
        "projects": [                     // 项目列表
            {
                "id": "string",
                "projectId": "string",
                "name": "string",
                "description": "string",
                "type": "string",
                "createdAt": "string",
                "updatedAt": "string"
            }
        ]
    }
]
```

### 2.2 创建项目

**接口地址：** `POST /api/projects`

**请求头：**
```
Authorization: Bearer <access_token>
Content-Type: application/json
```

**请求参数：**
```json
{
    "name": "string",           // 项目名称
    "description": "string",    // 项目描述
    "type": "string",          // 项目类型
    "engineeringId": "string"   // 所属工程ID
}
```

**响应格式：**
```json
{
    "id": "string",             // 项目ID
    "projectId": "string",      // 项目标识符
    "name": "string",          // 项目名称
    "description": "string",   // 项目描述
    "type": "string",         // 项目类型
    "createdAt": "string",    // 创建时间
    "updatedAt": "string"     // 更新时间
}
```

---

## 3. 资源管理API

### 3.1 获取资源元数据

**接口地址：** `POST /api/resource/metadata`

**请求头：**
```
Authorization: Bearer <access_token>
Content-Type: application/json
```

**请求参数：**
```json
{
    "projectId": "string"      // 项目ID
}
```

**响应格式：**
```json
[
    {
        "fileId": "string",           // 文件ID
        "filename": "string",         // 文件名
        "type": "string",            // 文件类型
        "lastModified": "string",    // 最后修改时间
        "fileSize": 123456,          // 文件大小（字节）
        "checksum": "string"         // 文件校验和
    }
]
```

### 3.2 获取资源下载地址

**接口地址：** `GET /api/resource/download/{fileId}`

**请求头：**
```
Authorization: Bearer <access_token>
```

**路径参数：**
- `fileId`: 文件ID

**响应格式：**
```json
{
    "downloadUrl": "string",    // 下载地址
    "message": "string",        // 消息
    "success": true            // 是否成功
}
```

### 3.3 下载项目数据

**接口地址：** `POST /api/data/download`

**请求头：**
```
Authorization: Bearer <access_token>
Content-Type: application/json
```

**请求参数：**
```json
{
    "projectId": "string"      // 项目ID
}
```

**响应格式：**
```json
{
    "mainpage": 0,             // 主页面索引
    "data": [                  // 页面数据数组
        {
            "pageId": "string",
            "elements": [       // 页面元素
                {
                    "type": "string",
                    "config": {} // 元素配置
                }
            ]
        }
    ]
}
```

---

## 4. 文件下载API

### 4.1 下载文件

**接口地址：** 动态URL（从资源下载地址接口获取）

**请求头：**
```
Authorization: Bearer <access_token>
```

**参数：**
- `url`: 完整的下载URL
- `timeout`: 超时时间（秒）

**响应格式：**
```
二进制文件数据
```

---

## 5. ChatSocket API

### 5.1 WebSocket聊天连接

**接口地址：** `ws://111.9.5.222:8084/v1/ws/chat`

**连接方式：** WebSocket

**功能：** 实时语音对话和消息交互

**消息格式：** JSON

**主要功能：**
- 语音识别和合成
- 实时对话交互
- 设备控制指令
- HTML流式内容显示
- 动画控制

### 5.2 发送音频数据

**接口地址：** WebSocket消息

**消息类型：** 音频数据请求

**请求格式：**
```json
{
    "user_input": {
        "type": "bytes",
        "bytes": "base64_encoded_audio_data"
    },
    "projectId": "string",
    "user_id": "string",
    "role_id": "string",
    "llm_id": "string",
    "rag_id": "string",
    "speakerId": "string",
    "engineeringId": "string",
    "request_id": "string",
    "timestamp": "long",
    "digital_human_id": "string",
    "device_control_info": {
        "button_name": [
            {
                "targetIp": "string",
                "port": "number",
                "command": "string",
                "commandType": "string",
                "payload": "string",
                "isHex": "boolean"
            }
        ]
    }
}
```

**响应格式：**
- **文本消息：** `{"type": "text", "content": "string"}`
- **音频数据：** 二进制音频流
- **动画指令：** `{"type": "action", "content": "animation_name"}`
- **设备控制：** `{"type": "device_control", "content": [...]}`
- **HTML流：** `{"type": "html_stream_*", "content": "string"}`

### 5.3 清除对话记忆

**接口地址：** `POST http://10.11.100.187:8092/chat/clean_short_memory`

**请求头：**
```
Content-Type: application/json
```

**请求参数：**
```json
{
    "uuid": "key",
    "user": "同事",
    "assistant": "string",
    "chat_id": "string"
}
```

**响应格式：**
```
记忆清除成功响应
```

### 5.4 打断对话

**接口地址：** WebSocket消息

**消息类型：** 打断请求

**请求格式：**
```json
{
    "type": "interrupt",
    "interrupted_request_id": "string",
    "timestamp": "long"
}
```

**功能：** 中断当前正在进行的对话

---

## 6. 错误处理说明

### 6.1 自动Token刷新
NetworkService会自动处理以下情况：
- 检测到401 Unauthorized状态码
- 检测到400 BadRequest状态码
- 自动调用Token刷新接口
- 重试原始请求

### 6.2 超时设置
- 默认超时：30秒（GET/POST请求）
- 文件下载超时：180秒（3分钟）
- 支持自定义超时时间

### 6.3 错误日志
所有API调用都有详细的日志记录：
- 请求状态码
- 响应内容
- 错误信息
- 超时信息

---

## 7. 使用注意事项

1. **Token管理**：所有请求都会自动处理Token刷新，无需手动处理
2. **错误处理**：建议使用try-catch包装所有网络请求
3. **超时设置**：大文件下载建议设置更长的超时时间
4. **并发安全**：Token刷新机制已处理并发问题
5. **日志记录**：所有请求都有详细的日志记录，便于调试

---

**文档版本：** v1.0  
**最后更新：** 2024年12月  
**维护团队：** 数字人平台开发组


