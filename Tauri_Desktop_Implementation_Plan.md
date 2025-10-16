# 数字人桌面应用 Tauri 技术实施方案

## 文档信息
- **版本**: v1.0
- **创建日期**: 2025年1月
- **项目名称**: 数字人离线桌面应用
- **技术框架**: Tauri (Rust) + Vue.js 3 + TypeScript

---

## 1. 项目概述

### 1.1 目标
基于现有的数字人H5项目，开发一个完全离线运行的桌面应用程序，具备以下核心功能：
- 完全离线运行，无需网络依赖
- 嵌入Unity3D模块
- 支持加载其他HTML文件
- 内嵌Python脚本执行环境
- 本地数据存储和管理
- 动态页面配置系统

### 1.2 技术选型
```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri Desktop App (.exe)                │
├─────────────────────────────────────────────────────────────┤
│                     Frontend (WebView2)                    │
│  ┌─────────────────┐  ┌─────────────────┐  ┌──────────────┐ │
│  │   Vue.js 3 +    │  │   Unity WebGL   │  │   Embedded   │ │
│  │   TypeScript    │  │     Module      │  │  HTML Pages  │ │
│  │   Element Plus  │  │  (离线资源包)   │  │  (本地文件)  │ │
│  └─────────────────┘  └─────────────────┘  └──────────────┘ │
├─────────────────────────────────────────────────────────────┤
│                    Rust Backend (Tauri Core)               │
│  ┌─────────────────┐  ┌─────────────────┐  ┌──────────────┐ │
│  │  Local Database │  │  Python Runtime │  │  File System │ │
│  │   (SQLite)      │  │  (PyO3/CPython) │  │   Manager    │ │
│  └─────────────────┘  └─────────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. 项目结构设计

### 2.1 目录结构
```
tauri-digital-human/
├── src-tauri/                          # Rust 后端
│   ├── src/
│   │   ├── main.rs                     # 应用入口
│   │   ├── commands/                   # Tauri 命令
│   │   │   ├── mod.rs
│   │   │   ├── config.rs              # 配置管理
│   │   │   ├── database.rs            # 数据库操作
│   │   │   ├── python_runner.rs       # Python脚本执行
│   │   │   ├── file_manager.rs        # 文件管理
│   │   │   └── unity_bridge.rs        # Unity集成
│   │   ├── models/                     # 数据模型
│   │   │   ├── mod.rs
│   │   │   ├── page_config.rs         # 页面配置模型
│   │   │   └── digital_human.rs       # 数字人模型
│   │   ├── database/                   # 数据库相关
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs          # 数据库连接
│   │   │   └── migrations.rs          # 数据库迁移
│   │   └── utils/                      # 工具函数
│   │       ├── mod.rs
│   │       └── helpers.rs
│   ├── Cargo.toml                      # Rust依赖配置
│   ├── tauri.conf.json                 # Tauri配置
│   ├── build.rs                        # 构建脚本
│   └── icons/                          # 应用图标
├── frontend/                           # Vue.js 前端
│   ├── src/
│   │   ├── components/                 # 组件
│   │   │   ├── PageGenerator.vue       # 页面生成器
│   │   │   ├── DigitalHuman.vue        # 数字人组件
│   │   │   ├── UnityRenderer.vue       # Unity渲染器
│   │   │   ├── EmbeddedHTML.vue        # HTML嵌入组件
│   │   │   ├── ElementRenderer.vue     # 元素渲染器
│   │   │   └── ChatPanel.vue           # 聊天面板
│   │   ├── composables/                # 组合式函数
│   │   │   ├── usePageConfig.ts        # 页面配置
│   │   │   ├── useDigitalHuman.ts      # 数字人逻辑
│   │   │   ├── useUnity.ts            # Unity集成
│   │   │   ├── usePython.ts           # Python执行
│   │   │   └── useDatabase.ts         # 数据库操作
│   │   ├── stores/                     # 状态管理
│   │   │   ├── pageStore.ts            # 页面状态
│   │   │   ├── userStore.ts            # 用户状态
│   │   │   └── appStore.ts             # 应用状态
│   │   ├── types/                      # TypeScript类型
│   │   │   ├── index.ts                # 通用类型
│   │   │   ├── page-config.ts          # 页面配置类型
│   │   │   └── tauri.ts                # Tauri相关类型
│   │   ├── utils/                      # 工具函数
│   │   │   ├── tauri-api.ts           # Tauri API封装
│   │   │   ├── helpers.ts              # 辅助函数
│   │   │   └── constants.ts            # 常量定义
│   │   ├── assets/                     # 静态资源
│   │   ├── App.vue                     # 根组件
│   │   ├── main.ts                     # 应用入口
│   │   └── style.css                   # 全局样式
│   ├── public/                         # 公共文件
│   │   ├── index.html
│   │   └── favicon.ico
│   ├── package.json
│   ├── vite.config.ts
│   └── tsconfig.json
├── resources/                          # 应用资源
│   ├── unity-builds/                   # Unity WebGL构建
│   │   └── digital-human/
│   │       ├── index.html
│   │       ├── Build/
│   │       └── StreamingAssets/
│   ├── embedded-html/                  # 嵌入HTML文件
│   │   ├── example1.html
│   │   └── example2.html
│   ├── python-runtime/                 # Python运行时
│   │   ├── python.exe                  # 嵌入式Python
│   │   ├── Lib/                        # Python标准库
│   │   └── scripts/                    # Python脚本
│   ├── assets/                         # 媒体资源
│   │   ├── images/
│   │   ├── videos/
│   │   ├── audio/
│   │   └── fonts/
│   └── database/                       # 数据库文件
│       └── app.db
├── scripts/                            # 构建脚本
│   ├── build.ps1                       # Windows构建脚本
│   ├── setup-dev.ps1                   # 开发环境设置
│   └── package.ps1                     # 打包脚本
├── README.md
├── .gitignore
└── package.json                        # 项目根配置
```

---

## 3. 核心技术实现

### 3.1 Tauri 后端实现

#### 3.1.1 主入口文件
```rust
// src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{CustomMenuItem, Menu, MenuItem, Submenu, WindowBuilder};

mod commands;
mod models;
mod database;
mod utils;

use commands::*;

fn main() {
    // 创建菜单
    let menu = create_app_menu();

    tauri::Builder::default()
        .menu(menu)
        .on_menu_event(handle_menu_event)
        .setup(|app| {
            // 初始化数据库
            database::init_database()?;
            
            // 设置主窗口
            let main_window = WindowBuilder::new(
                app, 
                "main", 
                tauri::WindowUrl::App("index.html".into())
            )
            .title("数字人应用")
            .inner_size(1200.0, 800.0)
            .min_inner_size(800.0, 600.0)
            .center()
            .build()?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 配置管理
            config::save_page_config,
            config::load_page_config,
            config::get_all_projects,
            
            // 数据库操作
            database::create_project,
            database::get_project_data,
            database::save_project_data,
            
            // Python 脚本执行
            python_runner::execute_python_script,
            python_runner::install_python_package,
            
            // 文件管理
            file_manager::get_asset_path,
            file_manager::save_file,
            file_manager::load_file,
            file_manager::get_embedded_html_path,
            
            // Unity 集成
            unity_bridge::load_unity_build,
            unity_bridge::send_message_to_unity,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn create_app_menu() -> Menu {
    let file_menu = Submenu::new(
        "文件",
        Menu::new()
            .add_item(CustomMenuItem::new("new_project", "新建项目"))
            .add_item(CustomMenuItem::new("open_project", "打开项目"))
            .add_item(CustomMenuItem::new("save_project", "保存项目"))
            .add_separator()
            .add_item(CustomMenuItem::new("exit", "退出"))
    );

    let tools_menu = Submenu::new(
        "工具",
        Menu::new()
            .add_item(CustomMenuItem::new("unity_tools", "Unity工具"))
            .add_item(CustomMenuItem::new("python_console", "Python控制台"))
            .add_item(CustomMenuItem::new("dev_tools", "开发者工具"))
    );

    Menu::new()
        .add_submenu(file_menu)
        .add_submenu(tools_menu)
}

fn handle_menu_event(event: tauri::WindowMenuEvent) {
    match event.menu_item_id() {
        "new_project" => {
            // 创建新项目
        }
        "dev_tools" => {
            #[cfg(debug_assertions)]
            event.window().open_devtools();
        }
        _ => {}
    }
}
```

#### 3.1.2 配置管理模块
```rust
// src-tauri/src/commands/config.rs
use serde::{Deserialize, Serialize};
use tauri::State;
use crate::models::page_config::PageConfig;
use crate::database;

#[derive(Debug, Serialize, Deserialize)]
pub struct SaveConfigRequest {
    pub project_id: String,
    pub config: PageConfig,
}

#[tauri::command]
pub async fn save_page_config(request: SaveConfigRequest) -> Result<String, String> {
    let config_json = serde_json::to_string(&request.config)
        .map_err(|e| format!("序列化配置失败: {}", e))?;
    
    database::save_project_config(&request.project_id, &config_json)
        .await
        .map_err(|e| format!("保存配置失败: {}", e))?;
    
    Ok("配置保存成功".to_string())
}

#[tauri::command]
pub async fn load_page_config(project_id: String) -> Result<PageConfig, String> {
    let config_json = database::load_project_config(&project_id)
        .await
        .map_err(|e| format!("加载配置失败: {}", e))?;
    
    let config: PageConfig = serde_json::from_str(&config_json)
        .map_err(|e| format!("解析配置失败: {}", e))?;
    
    Ok(config)
}

#[tauri::command]
pub async fn get_all_projects() -> Result<Vec<ProjectInfo>, String> {
    database::get_all_projects()
        .await
        .map_err(|e| format!("获取项目列表失败: {}", e))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
}
```

#### 3.1.3 Python 脚本执行模块
```rust
// src-tauri/src/commands/python_runner.rs
use pyo3::prelude::*;
use pyo3::types::IntoPyDict;
use std::collections::HashMap;
use serde_json::Value;

#[tauri::command]
pub async fn execute_python_script(
    script: String, 
    args: HashMap<String, Value>
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        Python::with_gil(|py| {
            // 准备参数
            let mut py_args = Vec::new();
            for (key, value) in args {
                let py_value = match value {
                    Value::String(s) => s.into_py(py),
                    Value::Number(n) => {
                        if let Some(i) = n.as_i64() {
                            i.into_py(py)
                        } else if let Some(f) = n.as_f64() {
                            f.into_py(py)
                        } else {
                            return Err("无效的数字格式".to_string());
                        }
                    }
                    Value::Bool(b) => b.into_py(py),
                    _ => return Err("不支持的参数类型".to_string()),
                };
                py_args.push((key, py_value));
            }

            let locals = py_args.into_py_dict(py);
            
            // 执行脚本
            let result = py.eval(&script, None, Some(locals));
            
            match result {
                Ok(value) => {
                    // 将结果转换为字符串
                    value.extract::<String>()
                        .or_else(|_| Ok(format!("{:?}", value)))
                }
                Err(e) => Err(format!("Python执行错误: {}", e))
            }
        })
    })
    .await
    .map_err(|e| format!("任务执行失败: {}", e))?
}

#[tauri::command]
pub async fn install_python_package(package_name: String) -> Result<String, String> {
    use std::process::Command;
    
    let output = Command::new("python")
        .args(["-m", "pip", "install", &package_name])
        .output()
        .map_err(|e| format!("执行pip安装失败: {}", e))?;
    
    if output.status.success() {
        Ok(format!("包 {} 安装成功", package_name))
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        Err(format!("pip安装失败: {}", error))
    }
}
```

#### 3.1.4 Unity 集成模块
```rust
// src-tauri/src/commands/unity_bridge.rs
use tauri::api::path::resource_dir;
use std::path::PathBuf;
use serde_json::Value;

#[tauri::command]
pub async fn load_unity_build(build_name: String) -> Result<String, String> {
    let resource_path = resource_dir(&tauri::generate_context!().package_info(), &tauri::Env::default())
        .ok_or("无法获取资源目录")?;
    
    let unity_path = resource_path
        .join("unity-builds")
        .join(&build_name)
        .join("index.html");
    
    if unity_path.exists() {
        Ok(unity_path.to_string_lossy().to_string())
    } else {
        Err(format!("Unity构建文件不存在: {}", build_name))
    }
}

#[tauri::command]
pub async fn send_message_to_unity(
    game_object: String,
    method: String,
    parameter: Value
) -> Result<String, String> {
    // 这里可以通过 JavaScript 与 Unity WebGL 通信
    // 返回要执行的 JavaScript 代码
    let js_code = format!(
        "if (window.unityInstance) {{ 
            window.unityInstance.SendMessage('{}', '{}', '{}'); 
        }}",
        game_object, 
        method, 
        serde_json::to_string(&parameter).unwrap_or_default()
    );
    
    Ok(js_code)
}
```

#### 3.1.5 数据库模块
```rust
// src-tauri/src/database/mod.rs
use sqlx::{SqlitePool, Pool, Sqlite};
use once_cell::sync::OnceCell;
use std::path::PathBuf;
use tauri::api::path::app_data_dir;

static DB_POOL: OnceCell<SqlitePool> = OnceCell::new();

pub async fn init_database() -> Result<(), Box<dyn std::error::Error>> {
    let app_data_path = app_data_dir(&tauri::Config::default())
        .ok_or("无法获取应用数据目录")?;
    
    std::fs::create_dir_all(&app_data_path)?;
    
    let db_path = app_data_path.join("digital_human.db");
    let database_url = format!("sqlite:{}", db_path.display());
    
    let pool = SqlitePool::connect(&database_url).await?;
    
    // 运行迁移
    run_migrations(&pool).await?;
    
    DB_POOL.set(pool).map_err(|_| "数据库池初始化失败")?;
    
    Ok(())
}

async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // 创建项目表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            config_json TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )
        "#
    )
    .execute(pool)
    .await?;

    // 创建资源表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS assets (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            filename TEXT NOT NULL,
            file_path TEXT NOT NULL,
            file_type TEXT NOT NULL,
            file_size INTEGER NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (project_id) REFERENCES projects (id)
        )
        "#
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub fn get_db_pool() -> &'static SqlitePool {
    DB_POOL.get().expect("数据库未初始化")
}

pub async fn save_project_config(project_id: &str, config_json: &str) -> Result<(), sqlx::Error> {
    let pool = get_db_pool();
    
    sqlx::query(
        r#"
        INSERT INTO projects (id, config_json, updated_at)
        VALUES (?, ?, CURRENT_TIMESTAMP)
        ON CONFLICT(id) DO UPDATE SET
        config_json = excluded.config_json,
        updated_at = CURRENT_TIMESTAMP
        "#
    )
    .bind(project_id)
    .bind(config_json)
    .execute(pool)
    .await?;
    
    Ok(())
}

pub async fn load_project_config(project_id: &str) -> Result<String, sqlx::Error> {
    let pool = get_db_pool();
    
    let row = sqlx::query!(
        "SELECT config_json FROM projects WHERE id = ?",
        project_id
    )
    .fetch_one(pool)
    .await?;
    
    Ok(row.config_json.unwrap_or_default())
}
```

### 3.2 前端实现

#### 3.2.1 Tauri API 封装
```typescript
// frontend/src/utils/tauri-api.ts
import { invoke } from '@tauri-apps/api/tauri'
import { PageConfig, ProjectInfo } from '@/types/page-config'

export class TauriAPI {
  // 配置管理
  static async savePageConfig(projectId: string, config: PageConfig): Promise<string> {
    return await invoke('save_page_config', { 
      request: { project_id: projectId, config } 
    })
  }

  static async loadPageConfig(projectId: string): Promise<PageConfig> {
    return await invoke('load_page_config', { project_id: projectId })
  }

  static async getAllProjects(): Promise<ProjectInfo[]> {
    return await invoke('get_all_projects')
  }

  // Python 脚本执行
  static async executePythonScript(
    script: string, 
    args: Record<string, any> = {}
  ): Promise<string> {
    return await invoke('execute_python_script', { script, args })
  }

  // Unity 集成
  static async loadUnityBuild(buildName: string): Promise<string> {
    return await invoke('load_unity_build', { build_name: buildName })
  }

  static async sendMessageToUnity(
    gameObject: string,
    method: string,
    parameter: any
  ): Promise<string> {
    return await invoke('send_message_to_unity', {
      game_object: gameObject,
      method,
      parameter
    })
  }

  // 文件管理
  static async getAssetPath(filename: string): Promise<string> {
    return await invoke('get_asset_path', { filename })
  }

  static async getEmbeddedHtmlPath(filename: string): Promise<string> {
    return await invoke('get_embedded_html_path', { filename })
  }
}
```

#### 3.2.2 Unity 集成组件
```vue
<!-- frontend/src/components/UnityRenderer.vue -->
<template>
  <div class="unity-container" :style="containerStyle">
    <div v-if="loading" class="loading-overlay">
      <el-loading-spinner />
      <p>正在加载Unity模块...</p>
    </div>
    
    <iframe
      v-if="unityUrl"
      ref="unityFrame"
      :src="unityUrl"
      class="unity-frame"
      @load="onUnityLoaded"
      @error="onUnityError"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { TauriAPI } from '@/utils/tauri-api'

interface Props {
  buildName: string
  width?: number
  height?: number
  autoLoad?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  width: 800,
  height: 600,
  autoLoad: true
})

const emit = defineEmits<{
  loaded: []
  error: [error: string]
  message: [data: any]
}>()

const loading = ref(false)
const unityUrl = ref('')
const unityFrame = ref<HTMLIFrameElement>()

const containerStyle = computed(() => ({
  width: `${props.width}px`,
  height: `${props.height}px`,
  position: 'relative'
}))

// 加载Unity构建
const loadUnityBuild = async () => {
  if (!props.buildName) {
    emit('error', 'Unity构建名称不能为空')
    return
  }

  loading.value = true
  
  try {
    const buildPath = await TauriAPI.loadUnityBuild(props.buildName)
    unityUrl.value = `file://${buildPath}`
  } catch (error) {
    console.error('加载Unity构建失败:', error)
    emit('error', `加载Unity构建失败: ${error}`)
  } finally {
    loading.value = false
  }
}

// Unity加载完成
const onUnityLoaded = () => {
  console.log('Unity模块加载完成')
  
  // 设置与Unity的通信
  if (unityFrame.value?.contentWindow) {
    // 监听来自Unity的消息
    const handleUnityMessage = (event: MessageEvent) => {
      if (event.source === unityFrame.value?.contentWindow) {
        console.log('收到Unity消息:', event.data)
        emit('message', event.data)
      }
    }
    
    window.addEventListener('message', handleUnityMessage)
    
    // 清理函数
    onBeforeUnmount(() => {
      window.removeEventListener('message', handleUnityMessage)
    })
  }
  
  emit('loaded')
}

// Unity加载错误
const onUnityError = (error: Event) => {
  console.error('Unity加载错误:', error)
  emit('error', 'Unity模块加载失败')
}

// 发送消息到Unity
const sendToUnity = async (gameObject: string, method: string, parameter: any) => {
  try {
    const jsCode = await TauriAPI.sendMessageToUnity(gameObject, method, parameter)
    
    if (unityFrame.value?.contentWindow) {
      unityFrame.value.contentWindow.eval(jsCode)
    }
  } catch (error) {
    console.error('发送Unity消息失败:', error)
  }
}

// 暴露方法给父组件
defineExpose({
  loadUnityBuild,
  sendToUnity
})

onMounted(() => {
  if (props.autoLoad) {
    loadUnityBuild()
  }
})
</script>

<style scoped>
.unity-container {
  border: 1px solid #ddd;
  border-radius: 4px;
  overflow: hidden;
  background: #000;
}

.unity-frame {
  width: 100%;
  height: 100%;
  border: none;
}

.loading-overlay {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.8);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: white;
  z-index: 10;
}
</style>
```

#### 3.2.3 Python 脚本执行组件
```vue
<!-- frontend/src/components/PythonConsole.vue -->
<template>
  <div class="python-console">
    <div class="console-header">
      <h3>Python 控制台</h3>
      <el-button @click="clearConsole" size="small">清空</el-button>
    </div>
    
    <div class="console-output" ref="outputRef">
      <div 
        v-for="(line, index) in outputLines" 
        :key="index"
        :class="['output-line', line.type]"
      >
        <span class="line-prefix">{{ line.prefix }}</span>
        <span class="line-content">{{ line.content }}</span>
      </div>
    </div>
    
    <div class="console-input">
      <el-input
        v-model="currentInput"
        placeholder="输入Python代码..."
        @keyup.enter="executeScript"
        @keyup.ctrl.enter="executeScript"
      />
      <el-button 
        @click="executeScript" 
        :loading="executing"
        type="primary"
      >
        执行 (Ctrl+Enter)
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, nextTick } from 'vue'
import { TauriAPI } from '@/utils/tauri-api'

interface OutputLine {
  type: 'input' | 'output' | 'error'
  prefix: string
  content: string
  timestamp: Date
}

const outputLines = ref<OutputLine[]>([])
const currentInput = ref('')
const executing = ref(false)
const outputRef = ref<HTMLDivElement>()

// 添加输出行
const addOutputLine = (type: OutputLine['type'], content: string) => {
  const prefix = type === 'input' ? '>>>' : type === 'error' ? 'ERR:' : '<<<'
  
  outputLines.value.push({
    type,
    prefix,
    content,
    timestamp: new Date()
  })
  
  // 滚动到底部
  nextTick(() => {
    if (outputRef.value) {
      outputRef.value.scrollTop = outputRef.value.scrollHeight
    }
  })
}

// 执行Python脚本
const executeScript = async () => {
  if (!currentInput.value.trim() || executing.value) {
    return
  }
  
  const script = currentInput.value.trim()
  addOutputLine('input', script)
  
  executing.value = true
  
  try {
    const result = await TauriAPI.executePythonScript(script)
    addOutputLine('output', result)
  } catch (error) {
    addOutputLine('error', `${error}`)
  } finally {
    executing.value = false
    currentInput.value = ''
  }
}

// 清空控制台
const clearConsole = () => {
  outputLines.value = []
}

// 执行文件中的Python脚本
const executeFile = async (filename: string, args: Record<string, any> = {}) => {
  try {
    const script = `
import sys
import os

# 添加脚本路径到系统路径
script_path = os.path.join(os.path.dirname(__file__), 'scripts')
sys.path.insert(0, script_path)

# 执行指定脚本
exec(open('${filename}').read())
    `
    
    const result = await TauriAPI.executePythonScript(script, args)
    addOutputLine('output', `脚本 ${filename} 执行完成: ${result}`)
    
    return result
  } catch (error) {
    addOutputLine('error', `脚本 ${filename} 执行失败: ${error}`)
    throw error
  }
}

// 暴露方法给父组件
defineExpose({
  executeScript: (script: string, args?: Record<string, any>) => 
    TauriAPI.executePythonScript(script, args || {}),
  executeFile,
  addOutputLine
})
</script>

<style scoped>
.python-console {
  display: flex;
  flex-direction: column;
  height: 400px;
  border: 1px solid #ddd;
  border-radius: 4px;
  background: #1e1e1e;
  color: #d4d4d4;
}

.console-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  border-bottom: 1px solid #333;
  background: #2d2d30;
}

.console-header h3 {
  margin: 0;
  font-size: 14px;
  color: #cccccc;
}

.console-output {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  font-family: 'Consolas', 'Monaco', monospace;
  font-size: 12px;
  line-height: 1.4;
}

.output-line {
  margin: 2px 0;
  word-wrap: break-word;
}

.output-line.input {
  color: #9cdcfe;
}

.output-line.output {
  color: #d4d4d4;
}

.output-line.error {
  color: #f48771;
}

.line-prefix {
  color: #608b4e;
  margin-right: 8px;
}

.console-input {
  display: flex;
  padding: 8px;
  border-top: 1px solid #333;
  background: #2d2d30;
  gap: 8px;
}

.console-input .el-input {
  flex: 1;
}

:deep(.el-input__wrapper) {
  background: #1e1e1e;
  box-shadow: 0 0 0 1px #333 inset;
}

:deep(.el-input__inner) {
  color: #d4d4d4;
  font-family: 'Consolas', 'Monaco', monospace;
}
</style>
```

#### 3.2.4 嵌入HTML组件
```vue
<!-- frontend/src/components/EmbeddedHTML.vue -->
<template>
  <div class="embedded-html-container" :style="containerStyle">
    <div v-if="loading" class="loading-overlay">
      <el-loading-spinner />
      <p>正在加载HTML文件...</p>
    </div>
    
    <iframe
      v-if="htmlUrl"
      ref="htmlFrame"
      :src="htmlUrl"
      class="html-frame"
      :sandbox="sandboxAttrs"
      @load="onHtmlLoaded"
      @error="onHtmlError"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { TauriAPI } from '@/utils/tauri-api'

interface Props {
  filename: string
  width?: number
  height?: number
  sandbox?: string[]
  autoLoad?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  width: 800,
  height: 600,
  sandbox: () => ['allow-scripts', 'allow-same-origin'],
  autoLoad: true
})

const emit = defineEmits<{
  loaded: []
  error: [error: string]
  message: [data: any]
}>()

const loading = ref(false)
const htmlUrl = ref('')
const htmlFrame = ref<HTMLIFrameElement>()

const containerStyle = computed(() => ({
  width: `${props.width}px`,
  height: `${props.height}px`,
  position: 'relative'
}))

const sandboxAttrs = computed(() => props.sandbox.join(' '))

// 加载HTML文件
const loadHtmlFile = async () => {
  if (!props.filename) {
    emit('error', 'HTML文件名不能为空')
    return
  }

  loading.value = true
  
  try {
    const filePath = await TauriAPI.getEmbeddedHtmlPath(props.filename)
    htmlUrl.value = `file://${filePath}`
  } catch (error) {
    console.error('加载HTML文件失败:', error)
    emit('error', `加载HTML文件失败: ${error}`)
  } finally {
    loading.value = false
  }
}

// HTML加载完成
const onHtmlLoaded = () => {
  console.log('HTML文件加载完成')
  
  // 设置与嵌入HTML的通信
  if (htmlFrame.value?.contentWindow) {
    const handleHtmlMessage = (event: MessageEvent) => {
      if (event.source === htmlFrame.value?.contentWindow) {
        console.log('收到HTML消息:', event.data)
        emit('message', event.data)
      }
    }
    
    window.addEventListener('message', handleHtmlMessage)
    
    // 清理函数
    onBeforeUnmount(() => {
      window.removeEventListener('message', handleHtmlMessage)
    })
  }
  
  emit('loaded')
}

// HTML加载错误
const onHtmlError = (error: Event) => {
  console.error('HTML加载错误:', error)
  emit('error', 'HTML文件加载失败')
}

// 发送消息到嵌入的HTML
const sendToHtml = (data: any) => {
  if (htmlFrame.value?.contentWindow) {
    htmlFrame.value.contentWindow.postMessage(data, '*')
  }
}

// 暴露方法给父组件
defineExpose({
  loadHtmlFile,
  sendToHtml
})

onMounted(() => {
  if (props.autoLoad) {
    loadHtmlFile()
  }
})
</script>

<style scoped>
.embedded-html-container {
  border: 1px solid #ddd;
  border-radius: 4px;
  overflow: hidden;
  background: #fff;
}

.html-frame {
  width: 100%;
  height: 100%;
  border: none;
}

.loading-overlay {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(255, 255, 255, 0.9);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  z-index: 10;
}
</style>
```

---

## 4. 配置文件

### 4.1 Tauri 配置
```json
// src-tauri/tauri.conf.json
{
  "build": {
    "beforeDevCommand": "cd frontend && npm run dev",
    "beforeBuildCommand": "cd frontend && npm run build",
    "devPath": "http://localhost:5173",
    "distDir": "../frontend/dist",
    "withGlobalTauri": false
  },
  "package": {
    "productName": "数字人桌面应用",
    "version": "1.0.0"
  },
  "tauri": {
    "allowlist": {
      "all": false,
      "shell": {
        "all": false,
        "open": true
      },
      "path": {
        "all": true
      },
      "fs": {
        "all": true,
        "scope": ["$APPDATA", "$RESOURCE", "$APPDATA/digital-human/**"]
      },
      "window": {
        "all": false,
        "close": true,
        "hide": true,
        "show": true,
        "maximize": true,
        "minimize": true,
        "unmaximize": true,
        "unminimize": true,
        "startDragging": true
      },
      "http": {
        "all": true,
        "request": true
      },
      "dialog": {
        "all": false,
        "ask": true,
        "confirm": true,
        "message": true,
        "open": true,
        "save": true
      }
    },
    "bundle": {
      "active": true,
      "category": "DeveloperTool",
      "copyright": "",
      "deb": {
        "depends": []
      },
      "externalBin": [],
      "icon": [
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/icon.icns",
        "icons/icon.ico"
      ],
      "identifier": "com.digitalhuman.desktop",
      "longDescription": "数字人离线桌面应用程序",
      "macOS": {
        "entitlements": null,
        "exceptionDomain": "",
        "frameworks": [],
        "providerShortName": null,
        "signingIdentity": null
      },
      "resources": [
        "resources/unity-builds/**",
        "resources/embedded-html/**",
        "resources/python-runtime/**",
        "resources/assets/**"
      ],
      "shortDescription": "数字人桌面应用",
      "targets": "all",
      "windows": {
        "certificateThumbprint": null,
        "digestAlgorithm": "sha256",
        "timestampUrl": ""
      }
    },
    "security": {
      "csp": "default-src 'self'; img-src 'self' asset: https://asset.localhost; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'"
    },
    "updater": {
      "active": false
    },
    "windows": [
      {
        "fullscreen": false,
        "height": 800,
        "resizable": true,
        "title": "数字人应用",
        "width": 1200,
        "minWidth": 800,
        "minHeight": 600,
        "center": true,
        "decorations": true,
        "transparent": false
      }
    ]
  }
}
```

### 4.2 Rust 依赖配置
```toml
# src-tauri/Cargo.toml
[package]
name = "digital-human-desktop"
version = "1.0.0"
description = "数字人离线桌面应用程序"
authors = ["数字人团队"]
edition = "2021"

# See more keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html

[build-dependencies]
tauri-build = { version = "1.0", features = [] }

[dependencies]
tauri = { version = "1.0", features = [
    "api-all",
    "window-all", 
    "fs-all",
    "dialog-all",
    "http-all",
    "path-all",
    "shell-open"
] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
sqlx = { version = "0.7", features = [
    "runtime-tokio-rustls", 
    "sqlite",
    "chrono",
    "uuid"
] }
uuid = { version = "1.0", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
once_cell = "1.19"
anyhow = "1.0"
thiserror = "1.0"

# Python 集成
pyo3 = { version = "0.20", features = ["auto-initialize"] }

# 异步文件操作
futures = "0.3"

[features]
# this feature is used for production builds or when `devPath` points to the filesystem
# DO NOT REMOVE!!
custom-protocol = ["tauri/custom-protocol"]

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
incremental = false
opt-level = "s"
```

### 4.3 前端配置
```json
// frontend/package.json
{
  "name": "digital-human-frontend",
  "version": "1.0.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vue-tsc --noEmit && vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  },
  "dependencies": {
    "@tauri-apps/api": "^1.5.0",
    "@tauri-apps/plugin-fs-extra": "^1.0.0",
    "vue": "^3.3.0",
    "vue-router": "^4.2.0",
    "pinia": "^2.1.0",
    "element-plus": "^2.4.0",
    "@element-plus/icons-vue": "^2.3.0"
  },
  "devDependencies": {
    "@types/node": "^20.5.0",
    "@vitejs/plugin-vue": "^4.4.0",
    "typescript": "^5.0.0",
    "vue-tsc": "^1.8.0",
    "vite": "^4.4.0",
    "sass": "^1.64.0",
    "unplugin-auto-import": "^0.16.0",
    "unplugin-vue-components": "^0.25.0"
  }
}
```

```typescript
// frontend/vite.config.ts
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { resolve } from 'path'
import AutoImport from 'unplugin-auto-import/vite'
import Components from 'unplugin-vue-components/vite'
import { ElementPlusResolver } from 'unplugin-vue-components/resolvers'

export default defineConfig({
  plugins: [
    vue(),
    AutoImport({
      resolvers: [ElementPlusResolver()],
      imports: ['vue', 'vue-router', 'pinia'],
      dts: true
    }),
    Components({
      resolvers: [ElementPlusResolver()],
      dts: true
    })
  ],
  resolve: {
    alias: {
      '@': resolve(__dirname, 'src')
    }
  },
  server: {
    port: 5173,
    strictPort: true
  },
  build: {
    target: 'esnext',
    minify: 'esbuild',
    rollupOptions: {
      output: {
        manualChunks: {
          'element-plus': ['element-plus'],
          'vue-vendor': ['vue', 'vue-router', 'pinia']
        }
      }
    }
  },
  clearScreen: false,
  envPrefix: ['VITE_', 'TAURI_']
})
```

---

## 5. 开发流程

### 5.1 环境搭建脚本
```powershell
# scripts/setup-dev.ps1
# 数字人桌面应用开发环境设置脚本

Write-Host "开始设置数字人桌面应用开发环境..." -ForegroundColor Green

# 检查 Rust 安装
Write-Host "检查 Rust 环境..." -ForegroundColor Yellow
if (!(Get-Command "rustc" -ErrorAction SilentlyContinue)) {
    Write-Host "正在安装 Rust..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri "https://forge.rust-lang.org/infra/channel-layout.html" -OutFile "rustup-init.exe"
    ./rustup-init.exe -y
    $env:PATH += ";$env:USERPROFILE\.cargo\bin"
}

# 检查 Node.js 安装
Write-Host "检查 Node.js 环境..." -ForegroundColor Yellow
if (!(Get-Command "node" -ErrorAction SilentlyContinue)) {
    Write-Host "请先安装 Node.js 18+ 版本" -ForegroundColor Red
    exit 1
}

# 安装 Tauri CLI
Write-Host "安装 Tauri CLI..." -ForegroundColor Yellow
cargo install tauri-cli

# 安装前端依赖
Write-Host "安装前端依赖..." -ForegroundColor Yellow
cd frontend
npm install
cd ..

# 创建资源目录
Write-Host "创建资源目录..." -ForegroundColor Yellow
New-Item -ItemType Directory -Force -Path "resources/unity-builds"
New-Item -ItemType Directory -Force -Path "resources/embedded-html"
New-Item -ItemType Directory -Force -Path "resources/python-runtime"
New-Item -ItemType Directory -Force -Path "resources/assets/images"
New-Item -ItemType Directory -Force -Path "resources/assets/videos"
New-Item -ItemType Directory -Force -Path "resources/assets/audio"

# 下载嵌入式 Python（可选）
Write-Host "设置Python运行时..." -ForegroundColor Yellow
# 这里可以添加下载嵌入式Python的脚本

Write-Host "开发环境设置完成！" -ForegroundColor Green
Write-Host "运行 'cargo tauri dev' 启动开发模式" -ForegroundColor Cyan
```

### 5.2 构建脚本
```powershell
# scripts/build.ps1
# 构建脚本

param(
    [string]$Target = "x86_64-pc-windows-msvc",
    [switch]$Release
)

Write-Host "开始构建数字人桌面应用..." -ForegroundColor Green

# 构建前端
Write-Host "构建前端..." -ForegroundColor Yellow
cd frontend
npm run build
if ($LASTEXITCODE -ne 0) {
    Write-Host "前端构建失败!" -ForegroundColor Red
    exit 1
}
cd ..

# 构建 Tauri 应用
Write-Host "构建 Tauri 应用..." -ForegroundColor Yellow
if ($Release) {
    cargo tauri build --target $Target
} else {
    cargo tauri build --debug --target $Target
}

if ($LASTEXITCODE -eq 0) {
    Write-Host "构建成功!" -ForegroundColor Green
    
    $BuildDir = "src-tauri\target\$Target"
    if ($Release) {
        $BuildDir += "\release"
    } else {
        $BuildDir += "\debug"
    }
    
    Write-Host "构建文件位置: $BuildDir" -ForegroundColor Cyan
} else {
    Write-Host "构建失败!" -ForegroundColor Red
    exit 1
}
```

### 5.3 开发命令
```json
// package.json (项目根目录)
{
  "name": "digital-human-desktop",
  "version": "1.0.0",
  "scripts": {
    "dev": "cargo tauri dev",
    "build": "cargo tauri build",
    "build:debug": "cargo tauri build --debug",
    "setup": "powershell -ExecutionPolicy Bypass -File scripts/setup-dev.ps1",
    "frontend:dev": "cd frontend && npm run dev",
    "frontend:build": "cd frontend && npm run build",
    "tauri:info": "cargo tauri info"
  }
}
```

---

## 6. 部署和分发

### 6.1 打包配置
```toml
# src-tauri/tauri.conf.json (bundle 部分)
"bundle": {
  "active": true,
  "category": "Productivity",
  "identifier": "com.digitalhuman.desktop",
  "icon": [
    "icons/32x32.png",
    "icons/128x128.png",
    "icons/icon.ico"
  ],
  "resources": [
    "resources/**"
  ],
  "windows": {
    "certificateThumbprint": null,
    "digestAlgorithm": "sha256",
    "timestampUrl": "",
    "tsp": false,
    "wix": {
      "language": "zh-CN",
      "template": "main.wxs"
    }
  },
  "longDescription": "数字人离线桌面应用程序，支持Unity3D集成和Python脚本执行",
  "shortDescription": "数字人桌面应用"
}
```

### 6.2 安装包制作
```xml
<!-- src-tauri/templates/main.wxs -->
<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
  <Product
    Id="*"
    Name="数字人桌面应用"
    UpgradeCode="12345678-1234-1234-1234-123456789012"
    Manufacturer="数字人团队"
    Language="2052"
    Codepage="936"
    Version="$(var.Version)">
    
    <Package InstallerVersion="450" Compressed="yes" InstallScope="perMachine" />
    
    <MajorUpgrade
      Schedule="afterInstallInitialize"
      DowngradeErrorMessage="已安装较新版本，无法安装此版本。" />
    
    <MediaTemplate EmbedCab="yes" />
    
    <Feature Id="MainApplication" Title="主应用程序" Level="1">
      <ComponentRef Id="MainExecutable" />
      <ComponentRef Id="ApplicationShortcut" />
    </Feature>
    
  </Product>
</Wix>
```

---

## 7. 测试策略

### 7.1 单元测试
```rust
// src-tauri/src/commands/config.rs (测试部分)
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[tokio::test]
    async fn test_save_and_load_config() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        
        // 初始化测试数据库
        // ... 测试代码
        
        let config = PageConfig {
            set_ip: "127.0.0.1".to_string(),
            project_id: "test_project".to_string(),
            // ... 其他字段
        };
        
        // 测试保存
        let result = save_page_config(SaveConfigRequest {
            project_id: "test".to_string(),
            config: config.clone(),
        }).await;
        
        assert!(result.is_ok());
        
        // 测试加载
        let loaded_config = load_page_config("test".to_string()).await;
        assert!(loaded_config.is_ok());
        assert_eq!(loaded_config.unwrap().project_id, config.project_id);
    }
}
```

### 7.2 集成测试脚本
```typescript
// frontend/tests/integration/tauri-api.test.ts
import { describe, it, expect, beforeAll } from 'vitest'
import { TauriAPI } from '@/utils/tauri-api'

describe('Tauri API Integration', () => {
  beforeAll(async () => {
    // 等待 Tauri 初始化
    await new Promise(resolve => setTimeout(resolve, 1000))
  })

  it('should save and load page config', async () => {
    const testConfig = {
      setIP: '127.0.0.1',
      projectId: 'test_project',
      userId: 'test_user',
      mainpage: 0,
      screenwidth: '1920',
      screenheight: '1080',
      digitalHuman: {
        name: 'TestDigitalHuman',
        position: { x: 100, y: 100 },
        size: { width: 200, height: 400 }
      },
      data: []
    }

    // 测试保存
    const saveResult = await TauriAPI.savePageConfig('test_project', testConfig)
    expect(saveResult).toBe('配置保存成功')

    // 测试加载
    const loadedConfig = await TauriAPI.loadPageConfig('test_project')
    expect(loadedConfig.projectId).toBe(testConfig.projectId)
  })

  it('should execute Python script', async () => {
    const script = 'result = 2 + 3'
    const result = await TauriAPI.executePythonScript(script, {})
    expect(result).toContain('5')
  })
})
```

---

## 8. 性能优化建议

### 8.1 启动优化
```rust
// src-tauri/src/main.rs
use std::sync::Arc;
use tokio::sync::OnceCell;

// 预加载关键资源
static PRELOAD_CACHE: OnceCell<Arc<PreloadCache>> = OnceCell::const_new();

struct PreloadCache {
    unity_builds: HashMap<String, String>,
    common_assets: HashMap<String, Vec<u8>>,
}

impl PreloadCache {
    async fn new() -> Self {
        let mut cache = PreloadCache {
            unity_builds: HashMap::new(),
            common_assets: HashMap::new(),
        };
        
        // 预加载Unity构建路径
        cache.preload_unity_builds().await;
        
        // 预加载常用资源
        cache.preload_common_assets().await;
        
        cache
    }
}
```

### 8.2 内存优化
```typescript
// frontend/src/composables/useResourceManager.ts
import { ref, onUnmounted } from 'vue'

export function useResourceManager() {
  const loadedResources = ref<Map<string, any>>(new Map())
  const resourceCache = ref<Map<string, Blob>>(new Map())

  // 资源清理
  const cleanup = () => {
    // 清理 URL.createObjectURL 创建的 URL
    loadedResources.value.forEach((url, key) => {
      if (key.startsWith('blob:')) {
        URL.revokeObjectURL(key)
      }
    })
    
    loadedResources.value.clear()
    resourceCache.value.clear()
  }

  // 组件卸载时自动清理
  onUnmounted(cleanup)

  return {
    loadedResources,
    resourceCache,
    cleanup
  }
}
```

---

## 9. 实施计划

### 9.1 开发里程碑

**阶段一：基础框架搭建（2-3周）**
- ✅ 搭建 Tauri + Vue.js 基础架构
- ✅ 实现基本的页面配置加载和保存
- ✅ 建立 Rust 后端与前端的通信机制
- ✅ 完成本地 SQLite 数据库集成

**阶段二：核心功能实现（3-4周）**
- ✅ 实现动态页面生成和渲染
- ✅ 集成 Unity WebGL 模块
- ✅ 实现 Python 脚本执行环境
- ✅ 完成 HTML 文件嵌入功能

**阶段三：功能完善和优化（2-3周）**
- ✅ 完善数字人交互功能
- ✅ 实现资源管理和缓存
- ✅ 性能优化和内存管理
- ✅ 错误处理和异常恢复

**阶段四：测试和部署（1-2周）**
- ✅ 单元测试和集成测试
- ✅ 打包和分发配置
- ✅ 用户手册和文档
- ✅ 发布和部署

### 9.2 风险控制

**技术风险：**
- Unity WebGL 性能问题 → 提供降级方案
- Python 集成复杂度 → 逐步实现，先支持基础功能
- 跨平台兼容性 → 重点保证 Windows 平台

**进度风险：**
- 功能范围过大 → 采用 MVP 方式，优先实现核心功能
- 技术难点阻塞 → 提前调研和原型验证

---

## 10. 总结

本方案基于现有的数字人H5项目，采用 Tauri (Rust) + Vue.js 技术栈，实现完全离线运行的桌面应用程序。主要优势：

1. **技术兼容性**：充分利用现有Vue.js代码基础
2. **离线能力**：完整的本地数据存储和资源管理
3. **功能集成**：Unity3D、Python、HTML嵌入等功能完整集成
4. **性能优异**：Tauri提供接近原生应用的性能
5. **开发效率**：基于现有技术栈，快速开发和迭代

**下一步行动：**
1. 确认技术方案和实施计划
2. 搭建开发环境和项目结构
3. 开始第一阶段开发工作

你觉得这个方案如何？有什么需要调整或补充的地方吗？
