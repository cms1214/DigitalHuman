#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewWindowBuilder, WebviewUrl, Listener};
use serde::{Deserialize, Serialize, Deserializer};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use warp::Filter;

mod wgpu_renderer;

// 缓存文件路径
const PAGE_CONFIG_CACHE_FILE: &str = "page_config_cache.json";

// 自定义反序列化函数：支持f32或字符串
fn deserialize_f32_or_string<'de, D>(deserializer: D) -> Result<Option<f32>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Error;
    
    let value: serde_json::Value = serde_json::Value::deserialize(deserializer)?;
    
    match value {
        serde_json::Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                Ok(Some(f as f32))
            } else {
                Err(Error::custom("无法转换为f32"))
            }
        }
        serde_json::Value::String(s) => {
            s.parse::<f32>()
                .map(Some)
                .map_err(|_| Error::custom(format!("无法解析字符串为f32: {}", s)))
        }
        serde_json::Value::Null => Ok(None),
        _ => Err(Error::custom("期望数字或字符串"))
    }
}

// 自定义反序列化函数：支持ImageConfig或字符串
fn deserialize_image_config_or_string<'de, D>(deserializer: D) -> Result<Option<ImageConfig>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Error;
    
    let value: serde_json::Value = serde_json::Value::deserialize(deserializer)?;
    
    match value {
        serde_json::Value::String(s) => {
            // 当接收到字符串时，创建一个简单的ImageConfig
            // 将字符串作为image_url，并解析为实际的URL
            println!("🔍 在deserialize_image_config_or_string中处理字符串: {}", s);
            let resolved_url = resolve_image_url_like(&s);
            println!("🔍 解析后的URL: {}", resolved_url);
            Ok(Some(ImageConfig {
                base: ElementBase {
                    name: Some(s),
                    position: None,
                    size: None,
                },
                image_url: Some(resolved_url),
                image_color: None,
            }))
        }
        serde_json::Value::Object(_) => {
            // 当接收到对象时，正常反序列化为ImageConfig
            ImageConfig::deserialize(value)
                .map(Some)
                .map_err(|e| Error::custom(format!("无法反序列化ImageConfig: {}", e)))
        }
        serde_json::Value::Null => Ok(None),
        _ => Err(Error::custom("期望ImageConfig对象或字符串"))
    }
}

// 全局状态存储
type DigitalHumanState = Arc<Mutex<Option<DigitalHumanConfig>>>;

// API响应结构
#[derive(Serialize, Deserialize, Debug)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    message: String,
}

// 数字人配置API响应
#[derive(Serialize, Deserialize, Debug)]
struct DigitalHumanApiResponse {
    digital_human: DigitalHumanConfig,
    timestamp: String,
    status: String,
}


// 从缓存文件加载PageConfig
fn load_page_config_cache() -> Result<PageConfig, String> {
    if !Path::new(PAGE_CONFIG_CACHE_FILE).exists() {
        return Err("缓存文件不存在".to_string());
    }
    
    let json = fs::read_to_string(PAGE_CONFIG_CACHE_FILE)
        .map_err(|e| format!("读取缓存文件失败: {}", e))?;
    
    let page_config: PageConfig = serde_json::from_str(&json)
        .map_err(|e| format!("反序列化PageConfig失败: {}", e))?;
    
    println!("从缓存文件加载PageConfig成功");
    Ok(page_config)
}

// 保存PageConfig到缓存文件
fn save_page_config_cache(page_config: &PageConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(page_config)
        .map_err(|e| format!("序列化PageConfig失败: {}", e))?;
    
    fs::write(PAGE_CONFIG_CACHE_FILE, json)
        .map_err(|e| format!("写入缓存文件失败: {}", e))?;
    
    println!("PageConfig已保存到缓存文件");
    Ok(())
}

// 清理PageConfig缓存
fn clear_page_config_cache() -> Result<(), String> {
    if Path::new(PAGE_CONFIG_CACHE_FILE).exists() {
        fs::remove_file(PAGE_CONFIG_CACHE_FILE)
            .map_err(|e| format!("删除缓存文件失败: {}", e))?;
        println!("PageConfig缓存已清理");
    } else {
        println!("缓存文件不存在，无需清理");
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ProjectData {
    project_id: String,
    project_name: String,
    project_type: String,
    project_description: String,
}

// PageConfig.cs 对应的 Rust 结构体
#[derive(Debug, Serialize, Deserialize, Clone)]
struct PageConfig {
    #[serde(rename = "setIP")]
    set_ip: Option<String>,
    #[serde(rename = "projectId")]
    project_id: Option<String>,
    #[serde(rename = "userId")]
    user_id: Option<String>,
    mainpage: Option<i32>,
    screenwidth: Option<serde_json::Value>,
    screenheight: Option<serde_json::Value>,
    #[serde(rename = "digitalHuman")]
    digital_human: Option<DigitalHumanConfig>,
    data: Option<Vec<Page>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Page {
    name: Option<String>,
    #[serde(rename = "digitalHuman")]
    digital_human: Option<DigitalHumanConfig>,
    background: Option<BackgroundConfig>,
    elements: Option<Vec<ElementConfig>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct BackgroundConfig {
    #[serde(rename = "imageURL")]
    image_url: Option<String>,
    #[serde(rename = "imageColor")]
    image_color: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
enum ElementConfig {
    #[serde(alias = "button")] // 兼容小写
    Button(ButtonConfig),
    #[serde(alias = "image")] // 兼容小写
    Image(ImageConfig),
    #[serde(alias = "text")] // 兼容小写
    Text(TextConfig),
    #[serde(alias = "video")] // 兼容小写
    Video(VideoConfig),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ButtonConfig {
    #[serde(flatten)]
    base: ElementBase,
    color: Option<String>,
    #[serde(rename = "spriteURL")]
    sprite_url: Option<String>,
    #[serde(rename = "pressedSpriteURL")]
    pressed_sprite_url: Option<String>,
    #[serde(rename = "actionType")]
    action_type: Option<String>,
    devices: Option<Vec<DeviceConfig>>,
    #[serde(rename = "targetPageId")]
    target_page_id: Option<String>,
    text: Option<ButtonTextConfig>,
    #[serde(rename = "cooldownSeconds", deserialize_with = "deserialize_f32_or_string")]
    cooldown_seconds: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ImageConfig {
    #[serde(flatten)]
    base: ElementBase,
    #[serde(rename = "imageURL")]
    image_url: Option<String>,
    #[serde(rename = "imageColor")]
    image_color: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct TextConfig {
    #[serde(flatten)]
    base: ElementBase,
    text: Option<String>,
    #[serde(rename = "textColor")]
    text_color: Option<String>,
    #[serde(rename = "fontSize")]
    font_size: Option<i32>,
    alignment: Option<String>,
    font: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct VideoConfig {
    #[serde(flatten)]
    base: ElementBase,
    #[serde(rename = "videoURL")]
    video_url: Option<String>,
    #[serde(rename = "autoPlay")]
    auto_play: Option<bool>,
    loop_: Option<bool>,
    #[serde(rename = "isMute")]
    is_mute: Option<bool>,
    controls: Option<VideoControlsConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
struct ElementBase {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    position: Option<Position>,
    #[serde(default)]
    size: Option<Size>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
struct ButtonTextConfig {
    #[serde(default)]
    content: Option<String>,
    #[serde(rename = "textColor", default)]
    text_color: Option<String>,
    #[serde(rename = "fontSize", default)]
    font_size: Option<i32>,
    #[serde(default)]
    alignment: Option<String>,
    #[serde(default)]
    font: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
struct DeviceConfig {
    #[serde(rename = "targetIp", default)]
    target_ip: Option<String>,
    #[serde(default)]
    port: Option<i32>,
    #[serde(default)]
    command: Option<String>,
    #[serde(rename = "commandType", default)]
    command_type: Option<String>,
    #[serde(default)]
    payload: Option<String>,
    #[serde(rename = "isHex", default)]
    is_hex: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
struct Position {
    #[serde(deserialize_with = "deserialize_f32_or_string", default)]
    x: Option<f32>,
    #[serde(deserialize_with = "deserialize_f32_or_string", default)]
    y: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
struct Size {
    #[serde(deserialize_with = "deserialize_f32_or_string", default)]
    width: Option<f32>,
    #[serde(deserialize_with = "deserialize_f32_or_string", default)]
    height: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct VideoControlsConfig {
    #[serde(rename = "playPauseButton")]
    play_pause_button: Option<VideoButtonConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct VideoButtonConfig {
    position: Option<Position>,
    size: Option<Size>,
    #[serde(rename = "playImageURL")]
    play_image_url: Option<String>,
    #[serde(rename = "pauseImageURL")]
    pause_image_url: Option<String>,
    text: Option<ButtonTextConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct DigitalHumanConfig {
    name: Option<String>,
    position: Option<Position>,
    size: Option<Size>,
    #[serde(rename = "modelID")]
    model_id: Option<String>,
    #[serde(rename = "modelURL")]
    model_url: Option<String>,
    #[serde(rename = "role_id")]
    role_id: Option<String>,
    #[serde(rename = "llm_id")]
    llm_id: Option<String>,
    #[serde(rename = "rag_id")]
    rag_id: Option<String>,
    #[serde(rename = "speakerId")]
    speaker_id: Option<String>,
    #[serde(rename = "projectId")]
    project_id: Option<String>,
    #[serde(rename = "engineeringId")]
    engineering_id: Option<String>,
    #[serde(rename = "userId")]
    user_id: Option<String>,
    #[serde(rename = "digital_human_id")]
    digital_human_id: Option<String>,
    #[serde(rename = "chatPanel")]
    chat_panel: Option<ChatPanelConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
struct ChatPanelConfig {
    position: Option<Position>,
    size: Option<Size>,
    #[serde(rename = "chatPanelBackgroundID", deserialize_with = "deserialize_image_config_or_string", default)]
    chat_panel_background_id: Option<ImageConfig>,
    #[serde(rename = "inputFieldBackgroundID", deserialize_with = "deserialize_image_config_or_string", default)]
    input_field_background_id: Option<ImageConfig>,
    #[serde(rename = "sendButtonImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    send_button_image_id: Option<ImageConfig>,
    #[serde(rename = "casePTitleImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    case_p_title_image_id: Option<ImageConfig>,
    #[serde(rename = "casePButton1ImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    case_p_button1_image_id: Option<ImageConfig>,
    #[serde(rename = "casePButton2ImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    case_p_button2_image_id: Option<ImageConfig>,
    #[serde(rename = "casePButton3ImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    case_p_button3_image_id: Option<ImageConfig>,
    #[serde(rename = "casePButton4ImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    case_p_button4_image_id: Option<ImageConfig>,
    #[serde(rename = "interruptButtonImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    interrupt_button_image_id: Option<ImageConfig>,
    #[serde(rename = "muteButtonImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    mute_button_image_id: Option<ImageConfig>,
    #[serde(rename = "unmuteButtonImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    unmute_button_image_id: Option<ImageConfig>,
    #[serde(rename = "countdownButtonImageID", deserialize_with = "deserialize_image_config_or_string", default)]
    countdown_button_image_id: Option<ImageConfig>,
}

// 移除复杂的 Canvas HTML 生成函数

// 移除测试页面数据函数

// 移除简化的 HTML 生成函数

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// 项目管理相关命令
#[tauri::command]
fn create_project(_name: String, _description: String) -> Result<String, String> {
    let project_id = uuid::Uuid::new_v4().to_string();
    // TODO: 实现项目创建逻辑
    Ok(project_id)
}

#[tauri::command]
fn load_projects() -> Result<Vec<ProjectData>, String> {
    // TODO: 实现项目加载逻辑
    Ok(vec![])
}

#[tauri::command]
fn save_project_config(_project_id: String, _config: serde_json::Value) -> Result<(), String> {
    // TODO: 保存项目配置
    Ok(())
}

// 打开页面命令
#[tauri::command]
fn open_page(app_handle: tauri::AppHandle, page_name: String, project_id: String) -> Result<String, String> {
    let window_label = format!("page_{}", page_name.replace(" ", "_"));
    
    // 检查窗口是否已存在
    if let Some(window) = app_handle.get_webview_window(&window_label) {
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(format!("页面 {} 已存在，已聚焦", page_name));
    }
    
    // 创建新的WebView窗口
    let _webview = WebviewWindowBuilder::new(&app_handle, &window_label, WebviewUrl::App("index.html".into()))
        .title(&format!("{} - {}", page_name, project_id))
        .inner_size(1200.0, 800.0)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    
    Ok(format!("页面 {} 已打开", page_name))
}

// 页面导航命令
#[tauri::command]
fn navigate_to_page(app_handle: tauri::AppHandle, page_name: String) -> Result<String, String> {
    println!("导航到页面: {}", page_name);
    
    // 加载页面配置缓存
    let mut page_config = load_page_config_cache().map_err(|e| format!("加载页面配置失败: {}", e))?;
    
    // 查找目标页面的索引
    let target_index = page_config.data.as_ref()
        .and_then(|pages| pages.iter().position(|page| page.name.as_ref().map(|n| n == &page_name).unwrap_or(false)))
        .ok_or_else(|| format!("未找到页面: {}", page_name))?;
    
    // 更新mainpage为目标页面索引
    page_config.mainpage = Some(target_index as i32);
    
    // 保存更新后的配置
    save_page_config_cache(&page_config).map_err(|e| format!("保存页面配置失败: {}", e))?;
    
    // 获取屏幕尺寸
    let screen_width = page_config.screenwidth.as_ref()
        .and_then(|w| w.as_str().and_then(|s| s.parse::<u32>().ok()))
        .unwrap_or(1200);
    let screen_height = page_config.screenheight.as_ref()
        .and_then(|h| h.as_str().and_then(|s| s.parse::<u32>().ok()))
        .unwrap_or(800);
    
    // 生成目标页面的HTML
    let html_content = generate_digital_human_html_with_page(&page_config, screen_width, screen_height, Some(&page_name));
    
    // 写入临时文件
    let temp_file = std::env::temp_dir().join(format!("digital_human_{}.html", page_name.replace(" ", "_")));
    std::fs::write(&temp_file, &html_content).map_err(|e| format!("写入临时文件失败: {}", e))?;
    
    // 创建或更新WebView窗口
    let window_label = "digital-human-html";
    if let Some(window) = app_handle.get_webview_window(window_label) {
        // 如果窗口已存在，重新加载内容
        let file_url = format!("file:///{}", temp_file.to_string_lossy().replace('\\', "/"));
        let url = tauri::Url::parse(&file_url).map_err(|e| e.to_string())?;
        window.navigate(url).map_err(|e| e.to_string())?;
        Ok(format!("页面已切换到: {}", page_name))
    } else {
        // 创建新窗口
        let file_url = format!("file:///{}", temp_file.to_string_lossy().replace('\\', "/"));
        let url = tauri::Url::parse(&file_url).map_err(|e| e.to_string())?;
        let _webview = WebviewWindowBuilder::new(&app_handle, window_label, WebviewUrl::External(url))
            .title(&format!("数字人 - {}", page_name))
            .inner_size(1200.0, 800.0)
            .center()
            .build()
            .map_err(|e| e.to_string())?;
        Ok(format!("页面已打开: {}", page_name))
    }
}

// 处理按钮点击命令 - 用于处理页面导航
#[tauri::command]
fn handle_page_navigation(app_handle: tauri::AppHandle, action: String, target: String) -> Result<String, String> {
    println!("处理页面导航: action={}, target={}", action, target);
    
    match action.as_str() {
        "navigate" | "navigatePage" => {
            if !target.is_empty() {
                navigate_to_page(app_handle, target)
            } else {
                Err("目标页面不能为空".to_string())
            }
        },
        "device_control" => {
            Ok("设备控制功能暂未实现".to_string())
        },
        "custom" => {
            Ok("自定义事件功能暂未实现".to_string())
        },
        _ => {
            Ok(format!("未知按钮事件类型: {}", action))
        }
    }
}

// 渲染页面到桌面命令
#[tauri::command]
async fn render_page_to_desktop(app_handle: tauri::AppHandle, page_config: PageConfig) -> Result<String, String> {
    println!("开始渲染页面到桌面...");
    println!("页面配置已接收，包含 {} 个页面", 
        page_config.data.as_ref().map(|d| d.len()).unwrap_or(0));
    
    // 获取屏幕尺寸
    let screen_width = page_config.screenwidth
        .as_ref()
        .and_then(|w| {
            match w {
                serde_json::Value::String(s) => s.parse::<f32>().ok(),
                serde_json::Value::Number(n) => n.as_f64().map(|f| f as f32),
                _ => None,
            }
        })
        .unwrap_or(1920.0);
    let screen_height = page_config.screenheight
        .as_ref()
        .and_then(|h| {
            match h {
                serde_json::Value::String(s) => s.parse::<f32>().ok(),
                serde_json::Value::Number(n) => n.as_f64().map(|f| f as f32),
                _ => None,
            }
        })
        .unwrap_or(1080.0);
    
    println!("屏幕尺寸: {}x{}", screen_width, screen_height);
    
    // 获取主页面索引
    let main_page_index = page_config.mainpage.unwrap_or(0);
    println!("主页面索引: {}", main_page_index);
    
    // 获取页面数据
    if let Some(pages) = page_config.data {
        if let Some(main_page) = pages.get(main_page_index as usize) {
            println!("渲染主页面: {:?}", main_page);
            
            // 创建原生桌面绘制窗口
            let window_label = format!("desktop_render_{}", main_page_index);
            
            // 检查窗口是否已存在
            if let Some(window) = app_handle.get_webview_window(&window_label) {
                window.set_focus().map_err(|e| e.to_string())?;
                return Ok(format!("桌面渲染窗口已存在，已聚焦"));
            }
            
            // 生成页面HTML（包含图片和元素）
            let background_style = if let Some(background) = &main_page.background {
                if let Some(image_url) = &background.image_url {
                    let resolved_url = resolve_image_url_like(image_url);
                    format!("background-image: url('{}'); background-size: cover; background-position: center;", resolved_url)
                } else if let Some(color) = &background.image_color {
                    format!("background-color: {};", color)
                } else {
                    "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
                }
            } else {
                "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
            };

            let elements_html = generate_elements_html(&main_page.elements.as_ref().unwrap_or(&vec![]));
            
            let simple_html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>桌面渲染</title>
    <style>
        body {{ 
            margin: 0; 
            padding: 0; 
            overflow: hidden; 
            font-family: Arial, sans-serif;
            width: 100vw;
            height: 100vh;
            {};
        }}
        .page-element {{
            position: absolute;
        }}
    </style>
</head>
<body>
    {}
</body>
</html>"#, background_style, elements_html);
            
            let _desktop_window = WebviewWindowBuilder::new(&app_handle, &window_label, WebviewUrl::External(simple_html.parse().unwrap()))
                .title(&format!("桌面渲染 - {}", main_page.name.as_deref().unwrap_or("未知页面")))
                .inner_size(screen_width as f64, screen_height as f64)
                .center()
                .resizable(false)
                .decorations(false) // 无边框窗口
                .always_on_top(true) // 始终置顶
                .transparent(true) // 透明背景
                .build()
                .map_err(|e| e.to_string())?;
            
            // 渲染背景
            if let Some(background) = &main_page.background {
                println!("背景配置: {:?}", background);
                if let Some(image_url) = &background.image_url {
                    println!("背景图片: {}", image_url);
                }
            }
            
            // 渲染元素
            if let Some(elements) = &main_page.elements {
                println!("元素数量: {}", elements.len());
                for (index, element) in elements.iter().enumerate() {
                    match element {
                        ElementConfig::Button(button) => {
                            println!("按钮 {}: 位置({:?}), 尺寸({:?}), 颜色({:?})", 
                                index,
                                button.base.position,
                                button.base.size,
                                button.color
                            );
                            if let Some(text) = &button.text {
                                println!("  按钮文本: {:?}", text.content);
                            }
                        },
                        ElementConfig::Text(text) => {
                            println!("文本 {}: 位置({:?}), 尺寸({:?}), 内容({:?})", 
                                index,
                                text.base.position,
                                text.base.size,
                                text.text
                            );
                        },
                        ElementConfig::Image(image) => {
                            println!("图片 {}: 位置({:?}), 尺寸({:?}), URL({:?})", 
                                index,
                                image.base.position,
                                image.base.size,
                                image.image_url
                            );
                        },
                        ElementConfig::Video(video) => {
                            println!("视频 {}: 位置({:?}), 尺寸({:?}), URL({:?})", 
                                index,
                                video.base.position,
                                video.base.size,
                                video.video_url
                            );
                        },
                    }
                }
            }
            
            Ok(format!("桌面渲染窗口已创建，共 {} 个元素", 
                main_page.elements.as_ref().map(|e| e.len()).unwrap_or(0)))
        } else {
            Err(format!("找不到主页面索引 {}", main_page_index))
        }
    } else {
        Err("没有页面数据".to_string())
    }
}

// 处理按钮点击事件
#[tauri::command]
fn handle_button_click(button_name: String) -> Result<String, String> {
    println!("按钮点击: {}", button_name);
    // TODO: 实现按钮点击逻辑
    Ok(format!("按钮 {} 被点击", button_name))
}

// 保持窗口置顶
#[tauri::command]
fn keep_window_on_top() -> Result<(), String> {
    // TODO: 实现窗口置顶逻辑
    Ok(())
}

// 清理PageConfig缓存
#[tauri::command]
fn clear_page_config_cache_command() -> Result<String, String> {
    clear_page_config_cache()?;
    Ok("缓存已清理".to_string())
}

// 写入PageConfig缓存（供前端固定页面拉取）
#[tauri::command]
fn set_page_config_cache_command(page_config: PageConfig) -> Result<String, String> {
    let json = serde_json::to_string(&page_config).map_err(|e| e.to_string())?;
    fs::write(PAGE_CONFIG_CACHE_FILE, json).map_err(|e| e.to_string())?;
    Ok("缓存已写入".to_string())
}

// 读取PageConfig缓存（供前端固定页面拉取）
#[tauri::command]
fn get_page_config_cache_command() -> Result<PageConfig, String> {
    load_page_config_cache()
}



// 创建WGPU桌面渲染窗口
async fn create_wgpu_desktop_window(page_config: &PageConfig, elements_count: usize) -> Result<String, String> {
    // 获取屏幕尺寸
    let screen_width = page_config.screenwidth
        .as_ref()
        .and_then(|w| {
            match w {
                serde_json::Value::String(s) => s.parse::<f32>().ok(),
                serde_json::Value::Number(n) => n.as_f64().map(|f| f as f32),
                _ => None,
            }
        })
        .unwrap_or(1920.0);
    let screen_height = page_config.screenheight
        .as_ref()
        .and_then(|h| {
            match h {
                serde_json::Value::String(s) => s.parse::<f32>().ok(),
                serde_json::Value::Number(n) => n.as_f64().map(|f| f as f32),
                _ => None,
            }
        })
        .unwrap_or(1080.0);
    
    // 获取主页面信息
    let main_page_index = page_config.mainpage.unwrap_or(0) as usize;
    let page_name = if let Some(pages) = &page_config.data {
        pages.get(main_page_index)
            .and_then(|page| page.name.as_ref())
            .map(|s| s.as_str())
            .unwrap_or("未知页面")
    } else {
        "默认页面"
    };
    
    println!("创建WGPU桌面渲染窗口: {}x{}, 页面: {}, 元素数: {}", 
        screen_width, screen_height, page_name, elements_count);
    
    // 在单独线程中运行WGPU渲染，避免阻塞Tauri主线程
    let page_config_clone = page_config.clone();
    let result = tokio::task::spawn_blocking(move || {
        // 使用WGPU渲染器创建窗口
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            wgpu_renderer::create_wgpu_desktop_window_with_data(page_config_clone).await
        })
    }).await.map_err(|e| format!("WGPU渲染线程失败: {}", e))?;
    
    match result {
        Ok(_) => Ok(format!("WGPU桌面渲染窗口已创建 - 页面: {}, 元素: {}, 尺寸: {}x{}", 
            page_name, elements_count, screen_width as i32, screen_height as i32)),
        Err(e) => Err(format!("WGPU渲染失败: {}", e))
    }
}


// 创建WebView窗口显示HTML页面
#[tauri::command]
async fn render_page_with_wgpu(page_config: PageConfig, app_handle: tauri::AppHandle, state: tauri::State<'_, DigitalHumanState>) -> Result<String, String> {
    // 暂时禁用防重复调用机制进行调试
    // {
    //     let mut in_progress = RENDER_IN_PROGRESS.lock().unwrap();
    //     if *in_progress {
    //         println!("渲染正在进行中，跳过重复请求");
    //         return Ok("渲染正在进行中，请稍候...".to_string());
    //     }
    //     *in_progress = true;
    // }
    
    // 使用defer模式确保在函数结束时重置状态
    
    // 允许所有类型页面打开桌面窗口；若无数字人配置，则按页面背景/元素渲染占位
    
    println!("开始创建 WebView 窗口显示HTML页面...");
    println!("页面配置已接收，包含 {} 个页面", 
        page_config.data.as_ref().map(|d| d.len()).unwrap_or(0));
    
    // 获取屏幕尺寸
    let screen_width = page_config.screenwidth.as_ref()
        .and_then(|w| {
            match w {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        })
        .unwrap_or(1920);
    let screen_height = page_config.screenheight.as_ref()
        .and_then(|h| {
            match h {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        })
        .unwrap_or(1080);
    
    println!("创建WebView窗口，尺寸: {}x{}", screen_width, screen_height);
    
    // 动态生成每个项目独立的HTML内容
    let html = generate_digital_human_html(&page_config, screen_width, screen_height);

    // 获取数字人配置
    let digital_human_config = page_config.digital_human.clone();
    
    // 通过临时文件方式打开（支持完全自定义、每项目不同的渲染）
    let result = match create_html_webview_window(&app_handle, screen_width, screen_height, &html, digital_human_config, Some(&state)).await {
        Ok(window_info) => {
            println!("HTML WebView窗口创建成功: {}", window_info);
            Ok(format!("HTML WebView窗口已创建: {}", window_info))
        },
        Err(e) => {
            println!("HTML WebView窗口创建失败: {}", e);
            Err(format!("HTML WebView窗口创建失败: {}", e))
        }
    };
    
    // 暂时禁用重置渲染状态
    // if let Ok(mut in_progress) = RENDER_IN_PROGRESS.lock() {
    //     *in_progress = false;
    // }
    
    result
}

// 动态生成包含数字人资源的HTML（多页面版本）
fn generate_digital_human_html(page_config: &PageConfig, screen_width: u32, screen_height: u32) -> String {
    generate_multi_page_html(page_config, screen_width, screen_height)
}

// 动态生成包含数字人资源的HTML（支持指定页面）
fn generate_digital_human_html_with_page(page_config: &PageConfig, screen_width: u32, screen_height: u32, target_page_name: Option<&str>) -> String {
    println!("开始生成数字人HTML界面...");
    
    // 确定要显示的页面
    let main_page = if let Some(page_name) = target_page_name {
        // 查找指定页面
        page_config.data.as_ref()
            .and_then(|pages| pages.iter().find(|page| page.name.as_ref().map(|n| n == page_name).unwrap_or(false)))
    } else {
        // 使用mainpage指定的页面
        let main_page_index = page_config.mainpage.unwrap_or(0) as usize;
        page_config.data.as_ref().and_then(|pages| pages.get(main_page_index))
    };
    
    let digital_human_config = page_config.digital_human.as_ref();

    let background_style = if let Some(page) = main_page {
        if let Some(background) = &page.background {
            if let Some(image_url) = &background.image_url {
                let resolved_url = resolve_image_url_like(image_url);
                format!("background-image: url('{}'); background-size: cover; background-position: center;", resolved_url)
            } else if let Some(color) = &background.image_color {
                format!("background-color: {};", color)
            } else {
                "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
            }
        } else {
            "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
        }
    } else {
        "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
    };

    let elements_html = if let Some(page) = main_page {
        generate_elements_html(&page.elements.as_ref().unwrap_or(&vec![]))
    } else { String::new() };

    let digital_human_html = if let Some(dh_config) = digital_human_config {
        let page_background = main_page.and_then(|p| p.background.as_ref());
        generate_digital_human_area_html(dh_config, page_background)
    } else { String::new() };

    // 根据项目类型决定是否生成聊天面板
    // 只有数字人工程才需要聊天面板，中控和一体机不需要
    let chat_panel_html = if let Some(dh_config) = digital_human_config {
        println!("🔍 数字人配置存在: {:?}", dh_config.name);
        if let Some(chat_panel) = &dh_config.chat_panel {
            println!("✅ 聊天面板配置存在，生成聊天面板HTML");
            generate_chat_panel_html(chat_panel, dh_config)
        } else { 
            println!("❌ 数字人配置中没有聊天面板配置");
            String::new() 
        }
    } else { 
        println!("❌ 没有数字人配置，跳过聊天面板生成（中控/一体机项目）");
        String::new() 
    };

    // 收集所有字体URL并生成字体CSS
    let mut font_css = String::new();
    if let Some(page) = main_page {
        if let Some(elements) = &page.elements {
            for element in elements {
                match element {
                    ElementConfig::Button(button) => {
                        if let Some(font_url) = button.text.as_ref().and_then(|t| t.font.as_ref()) {
                            if !font_url.is_empty() {
                                font_css.push_str(&generate_font_css(font_url));
                            }
                        }
                    },
                    ElementConfig::Text(text) => {
                        if let Some(font_url) = text.font.as_ref() {
                            if !font_url.is_empty() {
                                font_css.push_str(&generate_font_css(font_url));
                            }
                        }
                    },
                    _ => {}
                }
            }
        }
    }

    format!(r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>数字人界面</title>
    <style>
        {}
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{ font-family: "Microsoft YaHei", sans-serif; width: {}px; height: {}px; overflow: hidden; position: relative; {}; }}
        .page-container {{ position: relative; width: 100%; height: 100%; }}
        .page {{ position: absolute; top: 0; left: 0; width: 100%; height: 100%; display: none; }}
        .page.active {{ display: block; }}
        .digital-human-area {{ position: absolute; top: 50px; left: 50px; width: 300px; height: 400px; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); border-radius: 20px; box-shadow: 0 20px 40px rgba(0, 0, 0, 0.1); display: flex; flex-direction: column; align-items: center; justify-content: center; z-index: 10; }}
        .digital-human-avatar {{ font-size: 80px; color: white; margin-bottom: 20px; }}
        .digital-human-name {{ color: white; font-size: 18px; font-weight: bold; }}
        .chat-panel {{ position: absolute; bottom: 50px; right: 50px; width: 400px; height: 300px; background: rgba(255, 255, 255, 0.95); border-radius: 15px; box-shadow: 0 10px 30px rgba(0, 0, 0, 0.1); display: flex; flex-direction: column; z-index: 10; }}
        .chat-messages {{ flex: 1; padding: 20px; overflow-y: auto; border-bottom: 1px solid #eee; }}
        .chat-input {{ display: flex; padding: 15px; gap: 10px; }}
        .chat-input input {{ flex: 1; padding: 10px; border: 1px solid #ddd; border-radius: 20px; outline: none; }}
        .chat-input button {{ padding: 10px 20px; background: #667eea; color: white; border: none; border-radius: 20px; cursor: pointer; }}
        .page-element {{ position: absolute; z-index: 5; }}
        .element-button {{ background: #8B7CF6; color: white; border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; box-shadow: 0 2px 8px rgba(0,0,0,0.1); transition: all 0.3s ease; }}
        .element-button:hover {{ transform: translateY(-2px); box-shadow: 0 4px 12px rgba(0,0,0,0.15); }}
        .element-text {{ display: flex; align-items: center; justify-content: center; color: #333; }}
        .element-image {{ border-radius: 8px; display: flex; align-items: center; justify-content: center; font-size: 24px; }}
    </style>
    </head>
<body>
    <div class="page-container">
        {}
        {}
        {}
    </div>
    <script>
        // 页面切换函数
        function switchPage(pageName) {{
            console.log('切换到页面:', pageName);
            
            // 隐藏所有页面
            document.querySelectorAll('.page').forEach(page => {{
                page.classList.remove('active');
            }});
            
            // 显示目标页面
            const targetPage = document.getElementById(`page_${{pageName}}`);
            if (targetPage) {{
                targetPage.classList.add('active');
                console.log('页面切换成功:', pageName);
            }} else {{
                console.error('未找到页面:', pageName);
            }}
        }}
        
        document.addEventListener('DOMContentLoaded', function(){{
            console.log('多页面界面初始化完成');
            
            // 使用事件委托处理按钮点击
            document.addEventListener('click', function(e) {{
                if (e.target.classList.contains('element-button')) {{
                    const action = e.target.getAttribute('data-action');
                    const target = e.target.getAttribute('data-target');
                    
                    console.log('按钮点击:', {{ action, target }});
                    
                    if ((action === 'navigate' || action === 'navigatePage') && target) {{
                        switchPage(target);
                    }}
                }}
            }});
        }});
    </script>
</body>
</html>"#,
        font_css, screen_width, screen_height, background_style, elements_html, digital_human_html, chat_panel_html)
}

// 生成页面元素HTML（按钮/文本/图片，视频暂跳过）
fn generate_elements_html(elements: &[ElementConfig]) -> String {
    let mut html = String::new();
    for (index, element) in elements.iter().enumerate() {
        match element {
            ElementConfig::Button(button) => {
                let x = button.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = button.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = button.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                let height = button.base.size.as_ref().and_then(|s| s.height).unwrap_or(50.0) as i32;
                // 优先 text.content，其次使用按钮名称作为回退
                let text = button
                    .text
                    .as_ref()
                    .and_then(|t| t.content.as_ref())
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.as_str())
                    .or_else(|| button.base.name.as_ref().map(|s| s.as_str()))
                    .unwrap_or("按钮");
                let color = button.color.as_deref().unwrap_or("#8B7CF6");
                let text_color = button
                    .text
                    .as_ref()
                    .and_then(|t| t.text_color.as_ref())
                    .map(|s| s.as_str())
                    .unwrap_or("#fff");
                let font_size = button.text.as_ref().and_then(|t| t.font_size).unwrap_or(14);
                let font_family = if let Some(font_url) = button.text.as_ref().and_then(|t| t.font.as_ref()) {
                    if !font_url.is_empty() {
                        "CustomFont, \"Microsoft YaHei\", sans-serif"
                    } else {
                        "\"Microsoft YaHei\", sans-serif"
                    }
                } else {
                    "'Microsoft YaHei', sans-serif"
                };

                // 生成按钮ID和事件处理
                let button_id = format!("button_{}", index);
                let action_type = button.action_type.as_deref().unwrap_or("none");
                let target_page_id = button.target_page_id.as_deref().unwrap_or("");

                // 生成按钮点击URL
                let click_url = if action_type == "navigate" || action_type == "navigatePage" {
                    format!("javascript:switchPage('{}')", target_page_id)
                } else {
                    "javascript:void(0)".to_string()
                };

                // 使用 sprite_url 作为背景图片（若存在），否则使用纯色背景
                let background_style = if let Some(sprite_url) = &button.sprite_url {
                    if !sprite_url.is_empty() {
                        let resolved_url = resolve_image_url_like(sprite_url);
                        format!("background: url('{}') center/cover no-repeat, {};", resolved_url, color)
                    } else {
                        format!("background: {};", color)
                    }
                } else {
                    format!("background: {};", color)
                };

                html.push_str(&format!(
                    r#"<div id="{}" class="page-element element-button" style="left: {}px; top: {}px; width: {}px; height: {}px; {} color: {}; font-size: {}px; font-family: {}; cursor: pointer; border-radius: 8px; display: flex; align-items: center; justify-content: center; text-align: center;" data-action="{}" data-target="{}" onclick="{}">{}</div>"#,
                    button_id, x, y, width, height, background_style, text_color, font_size, font_family, action_type, target_page_id, click_url, text
                ));
            },
            ElementConfig::Text(text) => {
                let x = text.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = text.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = text.base.size.as_ref().and_then(|s| s.width).unwrap_or(200.0) as i32;
                let height = text.base.size.as_ref().and_then(|s| s.height).unwrap_or(30.0) as i32;
                let content = text.text.as_deref().unwrap_or("文本");
                let color = text.text_color.as_deref().unwrap_or("#333");
                let font_size = text.font_size.unwrap_or(16);
                let alignment = text.alignment.as_deref().unwrap_or("left");
                let font_family = if let Some(font_url) = text.font.as_ref() {
                    if !font_url.is_empty() {
                        "CustomFont, \"Microsoft YaHei\", sans-serif"
                    } else {
                        "\"Microsoft YaHei\", sans-serif"
                    }
                } else {
                    "'Microsoft YaHei', sans-serif"
                };
                
                // 根据对齐方式设置text-align样式
                let text_align = match alignment {
                    "center" => "center",
                    "right" => "right",
                    "justify" => "justify",
                    _ => "left"
                };
                
                html.push_str(&format!(
                    r#"<div class="page-element element-text" style="left: {}px; top: {}px; width: {}px; height: {}px; color: {}; font-size: {}px; font-family: {}; text-align: {}; display: flex; align-items: center;">{}</div>"#,
                    x, y, width, height, color, font_size, font_family, text_align, content
                ));
            },
            ElementConfig::Image(image) => {
                let x = image.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = image.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = image.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                let height = image.base.size.as_ref().and_then(|s| s.height).unwrap_or(100.0) as i32;
                let image_url = image.image_url.clone().unwrap_or_default();
                let image_color = image.image_color.as_deref().unwrap_or("#f0f0f0");
                if !image_url.is_empty() {
                    let resolved_url = resolve_image_url_like(&image_url);
                    html.push_str(&format!(
                        r#"<div class="page-element element-image" style="left: {}px; top: {}px; width: {}px; height: {}px; background: url('{}') center/cover no-repeat; border-radius: 8px;"></div>"#,
                        x, y, width, height, resolved_url
                    ));
                } else {
                    html.push_str(&format!(
                        r#"<div class="page-element element-image" style="left: {}px; top: {}px; width: {}px; height: {}px; background: {}; border-radius: 8px;">🖼️</div>"#,
                        x, y, width, height, image_color
                    ));
                }
            },
            ElementConfig::Video(_video) => {
                println!("跳过视频元素: {}", index);
            }
        }
    }
    html
}

// 下载数字人模型文件
async fn download_digital_human_model(model_id: &str) -> Result<String, String> {
    // 这里应该调用API下载数字人模型
    // 暂时返回错误，需要前端调用API
    println!("需要下载数字人模型: {}", model_id);
    Err("数字人模型下载功能需要前端API支持".to_string())
}

// 生成数字人区域（根据 modelID 查找本地模型文件，否则使用 modelURL）
fn generate_digital_human_area_html(dh_config: &DigitalHumanConfig, page_background: Option<&BackgroundConfig>) -> String {
    let x = dh_config.position.as_ref().and_then(|p| p.x).unwrap_or(50.0) as i32;
    let y = dh_config.position.as_ref().and_then(|p| p.y).unwrap_or(50.0) as i32;
    let width = dh_config.size.as_ref().and_then(|s| s.width).unwrap_or(300.0) as i32;
    let height = dh_config.size.as_ref().and_then(|s| s.height).unwrap_or(400.0) as i32;
    let name = dh_config.name.clone().unwrap_or("数字人".to_string());
    
    // 根据页面背景配置设置数字人区域背景
    let background_style = if let Some(background) = page_background {
        if let Some(image_url) = &background.image_url {
            let resolved_url = resolve_image_url_like(image_url);
            format!("background-image: url('{}'); background-size: cover; background-position: center;", resolved_url)
        } else if let Some(color) = &background.image_color {
            format!("background-color: {};", color)
        } else {
            "background: #D6D6D6;".to_string()
        }
    } else {
        "background: #D6D6D6;".to_string()
    };
    
    // 使用iframe加载Unity WebGL包
    return format!(
        r#"<div class="digital-human-area" style="
            position: absolute;
            left: {}px;
            top: {}px;
            width: {}px;
            height: {}px;
            {};
            border-radius: 8px;
            overflow: hidden;
            box-shadow: 0 4px 12px rgba(0,0,0,0.1);
        ">
            <iframe 
                src="http://localhost:5173/digital-human-webgl/index.html" 
                width="100%" 
                height="100%" 
                frameborder="0"
                style="border: none; border-radius: 8px;"
                allow="fullscreen; autoplay; microphone; camera"
            ></iframe>
            <div class="digital-human-name" style="
                position: absolute;
                bottom: 10px;
                left: 10px;
                right: 10px;
                text-align: center;
                color: white;
                background: rgba(0,0,0,0.5);
                padding: 5px;
                border-radius: 4px;
                font-size: 14px;
                font-weight: bold;
                pointer-events: none;
            ">{}</div>
        </div>"#,
        x, y, width, height, background_style, name
    );
}

fn generate_unity_webgl_script(unique_id: &str, webgl_path: &str) -> String {
    // 使用 include_str! 宏包含外部 JavaScript 文件
    let js_template = include_str!("unity_webgl_script.js");
    
    // 替换模板中的占位符
    let js_code = js_template
        .replace("{unique_id}", unique_id)
        .replace("{webgl_path}", webgl_path);
    
    format!("<script>\n{}\n</script>", js_code)
}

// 生成案例按钮HTML
fn generate_case_buttons_html(chat_panel: &ChatPanelConfig) -> String {
    let mut buttons_html = String::new();
    
    let case_buttons = [
        (&chat_panel.case_p_button1_image_id, 1),
        (&chat_panel.case_p_button2_image_id, 2),
        (&chat_panel.case_p_button3_image_id, 3),
        (&chat_panel.case_p_button4_image_id, 4),
    ];
    
    for (button_config, index) in case_buttons.iter() {
        if let Some(config) = button_config {
            if let Some(image_url) = &config.image_url {
                if !image_url.is_empty() {
                    let resolved_url = resolve_image_url_like(image_url);
                    // 检查是否是占位符图片（包含"图片加载失败"文本）
                    if !resolved_url.is_empty() && !resolved_url.contains("图片加载失败") {
                        buttons_html.push_str(&format!(
                         r#"<button class="suggestion-btn case-button" id="case-btn-{}" style="background: url('{}'); background-size: contain; background-repeat: no-repeat; background-position: center center; border: none; width: 80px; height: 40px; cursor: pointer; border-radius: 8px;"></button>"#,
                        index, resolved_url
                        ));
                    } else {
                        // 如果图片无法加载，显示默认按钮
                        buttons_html.push_str(&format!(
                         r#"<button class="suggestion-btn case-button" id="case-btn-{}" style="background: #007bff; color: white; border: none; width: 80px; height: 40px; cursor: pointer; border-radius: 8px; display: flex; align-items: center; justify-content: center; font-size: 12px;">按钮{}</button>"#,
                        index, index
                        ));
                    }
                }
            }
        }
    }
    
    buttons_html
}

// 生成控制按钮HTML
fn generate_control_buttons_html(chat_panel: &ChatPanelConfig) -> String {
    let mut buttons_html = String::new();
    
    // 打断按钮
    if let Some(config) = &chat_panel.interrupt_button_image_id {
        if let Some(image_url) = &config.image_url {
            if !image_url.is_empty() {
                let resolved_url = resolve_image_url_like(image_url);
                // 检查是否是占位符图片（包含"图片加载失败"文本）
                if !resolved_url.is_empty() && !resolved_url.contains("图片加载失败") {
                    buttons_html.push_str(&format!(
                       r#"<button id="interrupt-btn" style="background: url('{}') no-repeat center; background-size: contain; width: 36px; height: 36px; border: none; cursor: pointer; font-size: 12px; color: white; opacity: 0.9;"></button>"#,
    resolved_url
                      ));
                } else {
                    // 如果图片无法加载，显示默认按钮
                    buttons_html.push_str(r#"<button id="interrupt-btn" style="background: #f56c6c; color: white; border: none; width: 36px; height: 36px; cursor: pointer; font-size: 12px; display: flex; align-items: center; justify-content: center;">停</button>"#);
                }
            }
        }
    }
    
    // 静音/非静音按钮
    if let Some(config) = &chat_panel.mute_button_image_id {
        if let Some(image_url) = &config.image_url {
            if !image_url.is_empty() {
                let resolved_url = resolve_image_url_like(image_url);
                // 检查是否是占位符图片（包含"图片加载失败"文本）
                if !resolved_url.is_empty() && !resolved_url.contains("图片加载失败") {
                    buttons_html.push_str(&format!(
                       r#"<button id="mute-btn" style="background: url('{}') no-repeat center; background-size: contain; width: 36px; height: 36px; border: none; cursor: pointer; font-size: 12px; color: white; opacity: 0.9;"></button>"#,
    resolved_url
                        ));
                } else {
                    // 如果图片无法加载，显示默认按钮
                    buttons_html.push_str(r#"<button id="mute-btn" style="background: #909399; color: white; border: none; width: 36px; height: 36px; cursor: pointer; font-size: 12px; display: flex; align-items: center; justify-content: center;">音</button>"#);
                }
            }
        }
    }
    
    // 清除记忆按钮（没有专门图片，生成后备按钮）
    buttons_html.push_str(r#"<button id="clear-memory-btn" style="background: rgba(245, 158, 11, 0.8); color: white; border: none; padding: 6px 12px; border-radius: 12px; cursor: pointer; font-size: 12px; backdrop-filter: blur(10px);">清除记忆</button>"#);
    
    buttons_html
}

// 生成聊天面板容器 - 严格按照PageConfig配置和API文档
fn generate_chat_panel_html(chat_panel: &ChatPanelConfig, digital_human_config: &DigitalHumanConfig) -> String {
    let x = chat_panel.position.as_ref().and_then(|p| p.x).unwrap_or(50.0) as i32;
    let y = chat_panel.position.as_ref().and_then(|p| p.y).unwrap_or(50.0) as i32;
    let width = chat_panel.size.as_ref().and_then(|s| s.width).unwrap_or(400.0) as i32;
    let height = chat_panel.size.as_ref().and_then(|s| s.height).unwrap_or(500.0) as i32;
    
    // 设置聊天面板背景
   // 设置聊天面板背景
let background_style = if let Some(background_config) = &chat_panel.chat_panel_background_id {
    if let Some(image_url) = &background_config.image_url {
        let resolved_url = resolve_image_url_like(image_url);
        format!("background-image: url('{}'); background-size: cover; background-position: center;", resolved_url)
    } else if let Some(color) = &background_config.image_color {
        format!("background-color: {};", color)
    } else {
        "background: #f5f7fa;".to_string()
    }
} else {
    "background: #f5f7fa;".to_string()
};
    
   // 生成案例按钮HTML
let case_buttons_html = generate_case_buttons_html(chat_panel);

// 生成控制按钮HTML
let control_buttons_html = generate_control_buttons_html(chat_panel);
    
    // 将数字人配置转换为JSON字符串，供前端使用
    let digital_human_config_json = serde_json::to_string(digital_human_config).unwrap_or_else(|_| "{}".to_string());
    let chat_panel_config_json = serde_json::to_string(chat_panel).unwrap_or_else(|_| "{}".to_string());
    
    // 返回简洁语音聊天面板HTML
   // 返回支持三种状态的语音聊天面板HTML
format!(
    r#"<div class="voice-chat-panel" style="
        position: absolute;
        left: {}px;
        top: {}px;
        width: {}px;
        height: {}px;
        {};
        border-radius: 20px;
        overflow: hidden;
        box-shadow: 0 8px 32px rgba(0,0,0,0.1);
        display: flex;
        flex-direction: column;
        z-index: 1000;
        font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    ">
        <!-- 状态1: 初始语音输入界面 -->
        <div id="initial-state" class="chat-state" style="display: flex; flex-direction: column; height: 100%;">
            <!-- 顶部提示 -->
            <div style="padding: 20px 24px 16px; background: transparent;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px;">
                    <span style="color: #6b46c1; font-size: 16px; font-weight: 500;">你可以对我说:</span>
                    <div style="width: 8px; height: 8px; background: #10b981; border-radius: 50%; animation: pulse 2s infinite;"></div>
                </div>
                <div id="connection-status" style="color: #6b7280; font-size: 12px; margin-left: 4px;">连接中...</div>
            </div>
            
            <!-- 语音输入区域 -->
            <div style="flex: 1; display: flex; flex-direction: column; justify-content: center; padding: 0 24px;">
                <div style="display: flex; align-items: center; background: rgba(255, 255, 255, 0.8); border-radius: 25px; padding: 8px 16px; box-shadow: 0 4px 16px rgba(0,0,0,0.1); backdrop-filter: blur(10px);">
                    <!-- 麦克风按钮 -->
                    <button id="record-btn" style="width: 50px; height: 50px; border-radius: 50%; background: linear-gradient(135deg, #8b5cf6 0%, #a855f7 100%); border: none; cursor: pointer; display: flex; align-items: center; justify-content: center; margin-right: 16px; box-shadow: 0 4px 12px rgba(139, 92, 246, 0.4); transition: all 0.3s ease;">
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="white">
                            <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z"/>
                            <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z"/>
                        </svg>
                    </button>
                    
                    <!-- 输入框 -->
                    <input type="text" id="chat-input" placeholder="请说,我在听..." style="flex: 1; border: none; background: transparent; outline: none; font-size: 16px; color: #374151; padding: 8px 0;" />
                </div>
                
                <!-- 建议问题 -->
                <div style="margin-top: 24px;">
                    <div style="color: #6b46c1; font-size: 14px; margin-bottom: 12px; text-align: center;">您可以这样对我说</div>
                    <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 8px;">
                       {}
                    </div>
                </div>
            </div>
        </div>
        
        <!-- 状态2: 录音状态 -->
        <div id="recording-state" class="chat-state" style="display: none; flex-direction: column; height: 100%;">
            <!-- 顶部提示 -->
            <div style="padding: 20px 24px 16px; background: transparent;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px;">
                    <span style="color: #6b46c1; font-size: 16px; font-weight: 500;">正在录音中...</span>
                    <div style="width: 8px; height: 8px; background: #ef4444; border-radius: 50%; animation: pulse 1s infinite;"></div>
                </div>
            </div>
            
            <!-- 录音区域 -->
            <div style="flex: 1; display: flex; flex-direction: column; justify-content: center; align-items: center; padding: 0 24px;">
                <!-- 麦克风按钮 -->
                <button id="stop-record-btn" style="width: 80px; height: 80px; border-radius: 50%; background: linear-gradient(135deg, #ef4444 0%, #dc2626 100%); border: none; cursor: pointer; display: flex; align-items: center; justify-content: center; margin-bottom: 24px; box-shadow: 0 8px 24px rgba(239, 68, 68, 0.6); animation: pulse 1s infinite;">
                    <svg width="32" height="32" viewBox="0 0 24 24" fill="white">
                        <rect x="6" y="6" width="12" height="12" rx="2"/>
                    </svg>
                </button>
                
                <!-- 音频波形 -->
                <div id="audio-waveform" style="display: flex; align-items: center; gap: 3px; margin-bottom: 16px;">
                    <div class="wave-bar" style="width: 4px; height: 20px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite;"></div>
                    <div class="wave-bar" style="width: 4px; height: 30px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite 0.1s;"></div>
                    <div class="wave-bar" style="width: 4px; height: 25px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite 0.2s;"></div>
                    <div class="wave-bar" style="width: 4px; height: 35px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite 0.3s;"></div>
                    <div class="wave-bar" style="width: 4px; height: 20px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite 0.4s;"></div>
                    <div class="wave-bar" style="width: 4px; height: 28px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite 0.5s;"></div>
                    <div class="wave-bar" style="width: 4px; height: 22px; background: #8b5cf6; border-radius: 2px; animation: wave 1s infinite 0.6s;"></div>
                </div>
                
                <!-- 倒计时 -->
                <div id="countdown" style="color: #6b46c1; font-size: 18px; font-weight: 600;">50S</div>
            </div>
            
            <!-- 底部控制按钮 -->
            <div style="padding: 16px 24px; display: flex; justify-content: space-between; align-items: center;">
                <button id="cancel-record-btn" style="background: rgba(107, 114, 128, 0.8); color: white; border: none; padding: 8px 16px; border-radius: 12px; cursor: pointer; font-size: 14px;">取消</button>
                <button id="pause-record-btn" style="background: rgba(245, 158, 11, 0.8); color: white; border: none; padding: 8px 16px; border-radius: 12px; cursor: pointer; font-size: 14px;">暂停</button>
            </div>
        </div>
        
        <!-- 状态3: 聊天状态 -->
        <div id="chat-state" class="chat-state" style="display: none; flex-direction: column; height: 100%;">
            <!-- 顶部提示 -->
            <div style="padding: 20px 24px 16px; background: transparent;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px;">
                    <span style="color: #6b46c1; font-size: 16px; font-weight: 500;">数字人对话</span>
                    <div style="width: 8px; height: 8px; background: #10b981; border-radius: 50%; animation: pulse 2s infinite;"></div>
                </div>
                <div id="connection-status-chat" style="color: #6b7280; font-size: 12px; margin-left: 4px;">已连接</div>
            </div>
            
            <!-- 消息显示区域 -->
            <div id="chat-messages" style="flex: 1; padding: 0 24px 16px; overflow-y: auto; display: flex; flex-direction: column; gap: 12px; background: transparent;">
                <!-- 消息将通过JavaScript动态添加 -->
            </div>
            
            <!-- 语音输入区域 -->
            <div style="padding: 16px 24px; background: transparent;">
                <div style="display: flex; align-items: center; background: rgba(255, 255, 255, 0.8); border-radius: 25px; padding: 8px 16px; box-shadow: 0 4px 16px rgba(0,0,0,0.1); backdrop-filter: blur(10px);">
                    <!-- 麦克风按钮 -->
                    <button id="record-btn-chat" style="width: 40px; height: 40px; border-radius: 50%; background: linear-gradient(135deg, #8b5cf6 0%, #a855f7 100%); border: none; cursor: pointer; display: flex; align-items: center; justify-content: center; margin-right: 12px; box-shadow: 0 4px 12px rgba(139, 92, 246, 0.4); transition: all 0.3s ease;">
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="white">
                            <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z"/>
                            <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z"/>
                        </svg>
                    </button>
                    
                    <!-- 输入框 -->
                    <input type="text" id="chat-input-chat" placeholder="请说,我在听..." style="flex: 1; border: none; background: transparent; outline: none; font-size: 16px; color: #374151; padding: 8px 0;" />
                    
                    <!-- 发送按钮 -->
                    <button id="send-btn" style="width: 32px; height: 32px; border-radius: 50%; background: #10b981; border: none; cursor: pointer; display: flex; align-items: center; justify-content: center; margin-left: 8px; transition: all 0.3s ease;">
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="white">
                            <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"/>
                        </svg>
                    </button>
                </div>
                
                <!-- 控制按钮 -->
              <div style="display: flex; gap: 8px; margin-top: 12px; justify-content: center;">
                 {}
            </div>
            </div>
        </div>
    </div>
    
    <style>
        @keyframes pulse {{
            0%, 100% {{ opacity: 1; }}
            50% {{ opacity: 0.5; }}
        }}
        @keyframes wave {{
            0%, 100% {{ height: 20px; }}
            50% {{ height: 40px; }}
        }}
    </style>
    
    <!-- JavaScript功能实现 -->
    <script>
        // 全局变量
        let currentState = 'initial'; // initial, recording, chat
        let messages = [];
        let isRecording = false;
        let mediaRecorder = null;
        let audioChunks = [];
        let currentRequestId = null;
        let ws = null;
        let countdownTimer = null;
        let countdownSeconds = 50;
        
        // 状态管理
        function switchState(newState) {{
            // 隐藏所有状态
            document.querySelectorAll('.chat-state').forEach(state => {{
                state.style.display = 'none';
            }});
            
            // 显示目标状态
            document.getElementById(newState + '-state').style.display = 'flex';
            currentState = newState;
            
            console.log('切换到状态:', newState);
        }}
        
        // 全局错误处理
        window.addEventListener('error', function(event) {{
            console.error('全局错误:', event.error);
            console.error('错误位置:', event.filename + ':' + event.lineno);
            console.error('错误堆栈:', event.error?.stack);
        }});
        
        // 初始化
        document.addEventListener('DOMContentLoaded', function() {{
            console.log('语音聊天面板初始化');
            
            // 设置初始状态
            switchState('initial');
            
            // 预初始化麦克风权限（避免随后弹窗）
            preinitializeMicrophone();
            
            // 延迟绑定事件，确保DOM完全渲染
            setTimeout(() => {{
                // 检查关键元素是否存在
                const requiredElements = [
                    'record-btn', 'stop-record-btn', 'cancel-record-btn', 
                    'pause-record-btn', 'record-btn-chat', 'send-btn',
                    'chat-input-chat', 'interrupt-btn', 'mute-btn', 'clear-memory-btn'
                ];
                
                const missingElements = requiredElements.filter(id => !document.getElementById(id));
                if (missingElements.length > 0) {{
                    console.warn('缺少以下元素:', missingElements);
                    // 再次延迟尝试
                    setTimeout(() => {{
                        bindEvents();
                        console.log('延迟事件绑定完成');
                    }}, 200);
                }} else {{
                    bindEvents();
                    console.log('事件绑定完成');
                }}
            }}, 100);
            
            // 初始化WebSocket
            initWebSocket();
        }});
        
        // 麦克风权限全局变量（避免重复申请权限）
        let audioStream = null;
        let audioContext = null;
        
        // 静音状态管理
        let isMuted = false;
        
        // 麦克风权限预初始化 - 避免录音时弹权限框
        async function preinitializeMicrophone() {{
            try {{
                // 请求高质量音频权限
                audioStream = await navigator.mediaDevices.getUserMedia({{ 
                    audio: {{ 
                        echoCancellation: true, 
                        noiseSuppression: true, 
                        sampleRate: 44100,
                        channelCount: 1,
                        autoGainControl: true
                    }} 
                }});
                
                // 预加载WebAudio Context用于未来音频增强
                audioContext = new AudioContext({{sampleRate: 44100}});
                
                console.log('✅ 麦克风权限和AudioContext已预获取，按住麦克风将直接录音');
            }} catch (error) {{
                console.log('⚠️ 语音权限未预获取，首次录制时需要用户授权');
                console.log('错误详情:', error.message);
            }}
        }}
        
        // 检查DOM元素是否存在
        function ensureElementExists(elementId, callback) {{
            const element = document.getElementById(elementId);
            if (element) {{
                callback(element);
                return true;
            }} else {{
                console.error('元素 ' + elementId + ' 未找到');
                return false;
            }}
        }}
        
        // 绑定事件
        function bindEvents() {{
            console.log('开始绑定事件...');
            
            // 初始状态事件
            ensureElementExists('record-btn', (btn) => {{
                btn.addEventListener('mousedown', startRecording);
                btn.addEventListener('mouseup', stopRecording);
                btn.addEventListener('mouseleave', stopRecording);
            }});
            
            // 建议按钮事件
            document.querySelectorAll('.suggestion-btn').forEach(btn => {{
                btn.addEventListener('click', function() {{
                    const text = this.textContent;
                    const chatInput = document.getElementById('chat-input');
                    if (chatInput) {{
                        chatInput.value = text;
                        sendTextMessage();
                    }}
                }});
            }});
            
            // 录音状态事件
            ensureElementExists('stop-record-btn', (btn) => {{
                btn.addEventListener('click', stopRecording);
            }});
            
            ensureElementExists('cancel-record-btn', (btn) => {{
                btn.addEventListener('click', cancelRecording);
            }});
            
            ensureElementExists('pause-record-btn', (btn) => {{
                btn.addEventListener('click', pauseRecording);
            }});
            
            // 聊天状态事件
            ensureElementExists('record-btn-chat', (btn) => {{
                btn.addEventListener('mousedown', startRecording);
                btn.addEventListener('mouseup', stopRecording);
                btn.addEventListener('mouseleave', stopRecording);
                btn.addEventListener('touchstart', startRecording);
                btn.addEventListener('touchend', stopRecording);
            }});
            
            ensureElementExists('send-btn', (btn) => {{
                btn.addEventListener('click', sendTextMessage);
            }});
            
            ensureElementExists('chat-input-chat', (btn) => {{
                btn.addEventListener('keypress', function(e) {{
                    if (e.key === 'Enter') sendTextMessage();
                }});
            }});
            
            ensureElementExists('interrupt-btn', (btn) => {{
                btn.addEventListener('click', interruptConversation);
            }});
            
            ensureElementExists('mute-btn', (btn) => {{
                btn.addEventListener('click', toggleMute);
            }});
            
            ensureElementExists('clear-memory-btn', (btn) => {{
                btn.addEventListener('click', clearMemory);
            }});
            
            console.log('事件绑定完成');
        }}
        
        // 开始录音 - 优化版（参考同事程序架构）
        async function startRecording() {{
            // 检查静音状态，如果已静音则不允许录音
            if (isMuted) {{
                console.log('🔇 当前处于静音状态，无法开始录音');
                addMessage('当前已静音，无法录音', false, 'text');
                return;
            }}
            
            try {{
                // 优先使用预申请的音频流，避免重复请求权限
                let stream;
                if (!audioStream) {{
                    console.log('音频流未预获取，申请新的麦克风权限');
                    stream = await navigator.mediaDevices.getUserMedia({{ 
                        audio: {{ 
                            echoCancellation: true, 
                            noiseSuppression: true, 
                            sampleRate: 16000 
                        }} 
                    }});
                }} else {{
                    stream = audioStream;
                    console.log('使用预申请的音频流，将不会有权限弹框');
                }}
                
                // 增强MediaRecorder设置（参考AVProMovieCapture的编码优化）
                // 检查浏览器支持的MIME类型
                let mimeType = 'audio/webm;codecs=opus';
                if (!MediaRecorder.isTypeSupported(mimeType)) {{
                    mimeType = 'audio/webm';
                    if (!MediaRecorder.isTypeSupported(mimeType)) {{
                        mimeType = 'audio/mp4';
                        if (!MediaRecorder.isTypeSupported(mimeType)) {{
                            mimeType = 'audio/wav';
                        }}
                    }}
                }}
                
                console.log('使用MIME类型:', mimeType);
                
                const recorderOptions = {{}};
                if (mimeType) {{
                    recorderOptions.mimeType = mimeType;
                }}
                if (MediaRecorder.isTypeSupported(mimeType + ';audioBitsPerSecond=64000')) {{
                    recorderOptions.audioBitsPerSecond = 64000;
                }}
                
                mediaRecorder = new MediaRecorder(stream, recorderOptions);
                audioChunks = [];
                
                mediaRecorder.ondataavailable = (event) => {{
                    if (event.data.size > 0) audioChunks.push(event.data);
                }};
                
                mediaRecorder.onstop = async () => {{
                    const audioBlob = new Blob(audioChunks, {{ type: 'audio/webm' }});
                    const audioArrayBuffer = await audioBlob.arrayBuffer();
                    const base64Audio = btoa(String.fromCharCode(...new Uint8Array(audioArrayBuffer)));
                    
                    if (ws && ws.readyState === WebSocket.OPEN) {{
                        const config = window.digitalHumanConfig || {{}};
                        const chatConfig = window.chatPanelConfig || {{}};
                        
                        const messageData = {{
                            user_input: {{
                                type: 'bytes',
                                bytes: base64Audio,
                                projectId: config.projectId || chatConfig.project_id || 'default',
                                user_id: config.userId || chatConfig.user_id || 'default',
                                role_id: chatConfig.role_id || 'default',
                                llm_id: chatConfig.llm_id || 'default',
                                rag_id: chatConfig.rag_id || 'default',
                                speakerId: chatConfig.speaker_id || 'default',
                                engineeringId: chatConfig.engineering_id || 'default',
                                digital_human_id: chatConfig.digital_human_id || 'default',
                                request_id: currentRequestId || 'req_' + Date.now(),
                                timestamp: Date.now()
                            }},
                            device_control_info: getDeviceControlInfo()
                        }};
                        
                        ws.send(JSON.stringify(messageData));
                        currentRequestId = messageData.user_input.request_id;
                        
                        // 切换到聊天状态
                        switchState('chat');
                        addMessage('语音消息', true, 'audio');
                    }}
                    
                    stream.getTracks().forEach(track => track.stop());
                }};
                
                // 检查MediaRecorder状态
                if (mediaRecorder.state === 'inactive') {{
                    try {{
                mediaRecorder.start();
                isRecording = true;
                        console.log('MediaRecorder启动成功');
                    }} catch (startError) {{
                        console.error('MediaRecorder.start()失败:', startError);
                        throw new Error('MediaRecorder启动失败: ' + startError.message);
                    }}
                }} else {{
                    console.log('MediaRecorder状态异常:', mediaRecorder.state);
                    throw new Error('MediaRecorder状态异常: ' + mediaRecorder.state);
                }}
                
                // 切换到录音状态
                switchState('recording');
                startCountdown();
                
            }} catch (error) {{
                console.error('录音启动失败:', error);
                
                // 详细的错误分类处理（参考同事桌面应用架构）
                if (error.name === 'NotAllowedError') {{
                    console.log('用户拒绝了麦克风权限，提示用户授权');
                    alert('麦克风权限被拒绝，请在浏览器设置中允许麦克风访问后重试');
                }} else if (error.name === 'NotFoundError') {{
                    console.log('未找到麦克风设备');
                    alert('未检测到麦克风设备，请连接麦克风后重试');
                }} else if (error.name === 'NotReadableError') {{
                    console.log('麦克风被其他应用占用');
                    alert('麦克风设备被其他应用占用，请关闭其他录音应用后重试');
                    // 清除预申请权限，下次重新获取
                    audioStream = null;
                }} else {{
                    console.log('录音设备无法访问:', error.message);
                    alert('录音设备无法访问: ' + error.message);
                    
                    // 权限失败时清除缓存音频流，下次重新申请
                    audioStream = null;
                    audioContext = null;
                }}
            }}
        }}
        
        // 停止录音
        function stopRecording() {{
            if (mediaRecorder && mediaRecorder.state === 'recording') {{
                mediaRecorder.stop();
            }}
            isRecording = false;
            stopCountdown();
        }}
        
        // 取消录音
        function cancelRecording() {{
            if (mediaRecorder && mediaRecorder.state === 'recording') {{
                mediaRecorder.stop();
            }}
            isRecording = false;
            stopCountdown();
            switchState('initial');
        }}
        
        // 暂停录音
        function pauseRecording() {{
            if (mediaRecorder && mediaRecorder.state === 'recording') {{
                mediaRecorder.pause();
            }} else if (mediaRecorder && mediaRecorder.state === 'paused') {{
                mediaRecorder.resume();
            }}
        }}
        
        // 倒计时
        function startCountdown() {{
            countdownSeconds = 50;
            const countdownElement = document.getElementById('countdown');
            
            countdownTimer = setInterval(() => {{
                countdownSeconds--;
                countdownElement.textContent = countdownSeconds + 'S';
                
                if (countdownSeconds <= 0) {{
                    stopRecording();
                }}
            }}, 1000);
        }}
        
        function stopCountdown() {{
            if (countdownTimer) {{
                clearInterval(countdownTimer);
                countdownTimer = null;
            }}
        }}
        
        // 发送文本消息
        function sendTextMessage() {{
            const input = currentState === 'initial' ? 
                document.getElementById('chat-input') : 
                document.getElementById('chat-input-chat');
            const text = input.value.trim();
            
            if (!text || !ws || ws.readyState !== WebSocket.OPEN) return;
            
            input.value = '';
            
            // 切换到聊天状态
            if (currentState === 'initial') {{
                switchState('chat');
            }}
            
            addMessage(text, true, 'text');
            
            const config = window.digitalHumanConfig || {{}};
            const chatConfig = window.chatPanelConfig || {{}};
            
            const messageData = {{
                user_input: {{
                    text: text,
                    projectId: config.projectId || chatConfig.project_id || 'default',
                    user_id: config.userId || chatConfig.user_id || 'default',
                    role_id: chatConfig.role_id || 'default',
                    llm_id: chatConfig.llm_id || 'default',
                    rag_id: chatConfig.rag_id || 'default',
                    speakerId: chatConfig.speaker_id || 'default',
                    engineeringId: chatConfig.engineering_id || 'default',
                    digital_human_id: chatConfig.digital_human_id || 'default',
                    request_id: currentRequestId || 'req_' + Date.now(),
                    timestamp: Date.now()
                }},
                device_control_info: getDeviceControlInfo()
            }};
            
            ws.send(JSON.stringify(messageData));
            currentRequestId = messageData.user_input.request_id;
        }}
        
        // 添加消息
        function addMessage(content, isUser, type) {{
            const messagesContainer = document.getElementById('chat-messages');
            if (!messagesContainer) return;
            
            const messageDiv = document.createElement('div');
            messageDiv.style.cssText = `
                display: flex;
                flex-direction: column;
                max-width: 80%;
                margin-bottom: 12px;
                align-self: ${{isUser ? 'flex-end' : 'flex-start'}};
            `;
            
            messageDiv.innerHTML = `
                <div style="
                    padding: 12px 16px;
                    border-radius: 12px;
                    word-wrap: break-word;
                    background: ${{isUser ? '#409eff' : '#8b5cf6'}};
                    color: white;
                ">${{content}}</div>
                <div style="
                    font-size: 11px;
                    color: #999;
                    margin-top: 4px;
                    text-align: ${{isUser ? 'right' : 'left'}};
                ">${{new Date().toLocaleTimeString('zh-CN')}}</div>
            `;
            
            messagesContainer.appendChild(messageDiv);
            messagesContainer.scrollTop = messagesContainer.scrollHeight;
        }}
        
        // WebSocket连接
        function initWebSocket() {{
            const wsUrl = 'ws://111.9.5.222:8084/v1/ws/chat';
            ws = new WebSocket(wsUrl);
            
            ws.onopen = function() {{
                updateConnectionStatus('connected', '已连接');
                console.log('WebSocket连接已建立');
            }};
            
            ws.onmessage = function(event) {{
                try {{
                    if (event.data instanceof Blob) return;
                    const data = JSON.parse(event.data);
                    handleWebSocketMessage(data);
                }} catch (e) {{
                    console.error('消息解析失败:', e);
                }}
            }};
            
            ws.onclose = function() {{
                updateConnectionStatus('disconnected', '已断开');
                console.log('WebSocket连接已关闭');
            }};
            
            ws.onerror = function(error) {{
                updateConnectionStatus('disconnected', '连接错误');
                console.error('WebSocket错误:', error);
                
                // 详细的错误处理
                handleWebSocketError(error);
            }};
        }}
        
        // 音频播放器相关变量（已在上面声明）
        // let audioContext = null; // 已在上面声明
        let currentAudioSource = null;
        let isPlayingAudio = false;
        
        // 处理WebSocket消息
        function handleWebSocketMessage(data) {{
            switch(data.type) {{
                case 'text':
                    addMessage(data.content, false, 'text');
                    break;
                case 'audio_data':
                    // 处理音频数据 - 完整实现
                    handleAudioResponse(data);
                    break;
                case 'conversation_interrupted':
                    addMessage('对话已被打断', false, 'text');
                    currentRequestId = null;
                    // 停止当前音频播放
                    stopCurrentAudio();
                    break;
                case 'action':
                    // 处理动画指令
                    handleAnimationAction(data);
                    break;
                case 'device_control':
                    // 处理设备控制指令
                    handleDeviceControl(data);
                    break;
                default:
                    // 处理HTML流式内容 (html_stream_*)
                    if (data.type && data.type.startsWith('html_stream_')) {{
                        handleHtmlStream(data);
                    }} else {{
                        console.log('未知消息类型:', data.type, data);
                    }}
                    break;
            }}
        }}
        
        // 处理音频响应 - 完整实现
        function handleAudioResponse(data) {{
            try {{
                if (data.content && typeof data.content === 'string') {{
                    // Base64音频数据
                    playAudioFromBase64(data.content);
                }} else if (data.audioData) {{
                    // 二进制音频数据
                    playAudioFromBlob(data.audioData);
                }} else {{
                    console.error('音频数据格式不正确:', data);
                    addMessage('音频数据格式错误', false, 'text');
                }}
            }} catch (error) {{
                console.error('音频播放失败:', error);
                addMessage('音频播放失败: ' + error.message, false, 'text');
            }}
        }}
        
        // 从Base64播放音频
        function playAudioFromBase64(base64Data) {{
            try {{
                // 移除可能的data URL前缀
                const cleanBase64 = base64Data.replace(/^data:audio\/[^;]+;base64,/, '');
                
                // 转换为ArrayBuffer
                const binaryString = atob(cleanBase64);
                const bytes = new Uint8Array(binaryString.length);
                for (let i = 0; i < binaryString.length; i++) {{
                    bytes[i] = binaryString.charCodeAt(i);
                }}
                
                const audioBlob = new Blob([bytes], {{ type: 'audio/webm' }});
                playAudioFromBlob(audioBlob);
                
            }} catch (error) {{
                console.error('Base64音频解码失败:', error);
                addMessage('音频解码失败', false, 'text');
            }}
        }}
        
        // 从Blob播放音频
        function playAudioFromBlob(audioBlob) {{
            try {{
                // 停止当前播放的音频
                stopCurrentAudio();
                
                // 创建音频URL
                const audioUrl = URL.createObjectURL(audioBlob);
                
                // 创建音频元素
                const audio = new Audio(audioUrl);
                audio.preload = 'auto';
                
                // 音频播放事件
                audio.onloadstart = () => {{
                    console.log('🎵 开始加载音频');
                    addMessage('正在播放数字人回复...', false, 'audio');
                }};
                
                audio.oncanplay = () => {{
                    console.log('🎵 音频可以播放');
                }};
                
                audio.onplay = () => {{
                    isPlayingAudio = true;
                    console.log('🎵 开始播放音频');
                }};
                
                audio.onended = () => {{
                    isPlayingAudio = false;
                    console.log('🎵 音频播放结束');
                    // 清理URL对象
                    URL.revokeObjectURL(audioUrl);
                }};
                
                audio.onerror = (error) => {{
                    isPlayingAudio = false;
                    handleAudioError(error, 'Audio Playback');
                    URL.revokeObjectURL(audioUrl);
                }};
                
                // 开始播放
                audio.play().catch(error => {{
                    handleAudioError(error, 'Audio Play Start');
                    URL.revokeObjectURL(audioUrl);
                }});
                
                // 保存当前音频引用
                currentAudioSource = audio;
                
            }} catch (error) {{
                handleAudioError(error, 'Audio Blob Playback');
            }}
        }}
        
        // 停止当前音频播放
        function stopCurrentAudio() {{
            if (currentAudioSource) {{
                try {{
                    currentAudioSource.pause();
                    currentAudioSource.currentTime = 0;
                    currentAudioSource = null;
                    isPlayingAudio = false;
                    console.log('🔇 已停止音频播放');
                }} catch (error) {{
                    console.error('停止音频播放失败:', error);
                }}
            }}
        }}
        
        // 处理动画指令
        function handleAnimationAction(data) {{
            console.log('🎭 收到动画指令:', data);
            if (data.content) {{
                addMessage(`执行动画: ${{data.content}}`, false, 'action');
                
                // 执行具体的动画控制逻辑
                executeAnimationAction(data.content);
            }}
        }}
        
        // 执行动画动作
        function executeAnimationAction(animationName) {{
            try {{
                console.log(`🎭 执行动画: ${{animationName}}`);
                
                // 动画控制逻辑
                switch(animationName.toLowerCase()) {{
                    case 'wave':
                    case '挥手':
                        triggerWaveAnimation();
                        break;
                    case 'nod':
                    case '点头':
                        triggerNodAnimation();
                        break;
                    case 'shake':
                    case '摇头':
                        triggerShakeAnimation();
                        break;
                    case 'smile':
                    case '微笑':
                        triggerSmileAnimation();
                        break;
                    case 'idle':
                    case '待机':
                        triggerIdleAnimation();
                        break;
                    default:
                        triggerCustomAnimation(animationName);
                        break;
                }}
                
            }} catch (error) {{
                console.error('🎭 动画执行失败:', error);
                addMessage(`动画执行失败: ${{error.message}}`, false, 'text');
            }}
        }}
        
        // 触发挥手动画
        function triggerWaveAnimation() {{
            console.log('🎭 触发挥手动画');
            // 这里可以添加具体的动画触发逻辑
            // 例如：通过WebSocket发送动画指令到数字人模型
            sendAnimationCommand('wave');
        }}
        
        // 触发点头动画
        function triggerNodAnimation() {{
            console.log('🎭 触发点头动画');
            sendAnimationCommand('nod');
        }}
        
        // 触发摇头动画
        function triggerShakeAnimation() {{
            console.log('🎭 触发摇头动画');
            sendAnimationCommand('shake');
        }}
        
        // 触发微笑动画
        function triggerSmileAnimation() {{
            console.log('🎭 触发微笑动画');
            sendAnimationCommand('smile');
        }}
        
        // 触发待机动画
        function triggerIdleAnimation() {{
            console.log('🎭 触发待机动画');
            sendAnimationCommand('idle');
        }}
        
        // 触发自定义动画
        function triggerCustomAnimation(animationName) {{
            console.log(`🎭 触发自定义动画: ${{animationName}}`);
            sendAnimationCommand(animationName);
        }}
        
        // 发送动画指令
        function sendAnimationCommand(animationName) {{
            try {{
                // 这里可以通过WebSocket发送动画指令
                // 或者调用数字人模型的API
                if (ws && ws.readyState === WebSocket.OPEN) {{
                    const animationData = {{
                        type: 'animation_control',
                        animation: animationName,
                        timestamp: Date.now()
                    }};
                    ws.send(JSON.stringify(animationData));
                    console.log(`🎭 已发送动画指令: ${{animationName}}`);
                }} else {{
                    console.log(`🎭 模拟动画执行: ${{animationName}}`);
                    // 如果WebSocket未连接，可以模拟动画效果
                    simulateAnimationEffect(animationName);
                }}
            }} catch (error) {{
                console.error('🎭 发送动画指令失败:', error);
            }}
        }}
        
        // 模拟动画效果（用于测试）
        function simulateAnimationEffect(animationName) {{
            // 这里可以添加一些视觉反馈
            // 例如：改变UI元素的样式来表示动画状态
            const chatContainer = document.getElementById('chat-container');
            if (chatContainer) {{
                chatContainer.style.transform = 'scale(1.05)';
                chatContainer.style.transition = 'transform 0.3s ease';
                
                setTimeout(() => {{
                    chatContainer.style.transform = 'scale(1)';
                }}, 300);
            }}
            
            console.log(`🎭 模拟动画效果: ${{animationName}}`);
        }}
        
        // 处理设备控制指令
        function handleDeviceControl(data) {{
            console.log('🎮 收到设备控制指令:', data);
            if (data.content && Array.isArray(data.content)) {{
                data.content.forEach(control => {{
                    console.log('执行设备控制:', control);
                    addMessage(`设备控制: ${{control.command || '未知指令'}}`, false, 'device');
                    
                    // 执行具体的设备控制逻辑
                    executeDeviceControl(control);
                }});
            }}
        }}
        
        // 执行设备控制指令
        async function executeDeviceControl(control) {{
            try {{
                const {{ targetIp, port, command, commandType, payload, isHex }} = control;
                
                if (!targetIp || !port) {{
                    console.error('设备控制参数不完整:', control);
                    addMessage('设备控制参数不完整', false, 'text');
                    return;
                }}
                
                let url;
                if (commandType === 'GET') {{
                    url = `http://${{targetIp}}:${{port}}/${{command}}`;
                }} else {{
                    url = `http://${{targetIp}}:${{port}}/${{command}}`;
                }}
                
                console.log(`🎮 发送设备控制请求: ${{commandType}} ${{url}}`);
                
                const requestOptions = {{
                    method: commandType,
                    headers: {{
                        'Content-Type': 'application/json',
                    }},
                }};
                
                if (commandType !== 'GET' && payload) {{
                    requestOptions.body = isHex ? payload : JSON.stringify({{ payload }});
                }}
                
                const response = await fetch(url, requestOptions);
                
                if (response.ok) {{
                    const result = await response.text();
                    console.log('🎮 设备控制成功:', result);
                    addMessage(`设备控制成功: ${{command}}`, false, 'device');
                }} else {{
                    const error = new Error(`HTTP ${{response.status}}: ${{response.statusText}}`);
                    error.status = response.status;
                    handleDeviceControlError(error, 'Device Control Response');
                }}
                
            }} catch (error) {{
                handleDeviceControlError(error, 'Device Control Execution');
            }}
        }}
        
        // 处理HTML流式内容
        function handleHtmlStream(data) {{
            console.log('📄 收到HTML流式内容:', data);
            if (data.content) {{
                // 处理不同类型的HTML流式内容
                const streamType = data.type.replace('html_stream_', '');
                renderHtmlStream(data.content, streamType);
            }}
        }}
        
        // 渲染HTML流式内容
        function renderHtmlStream(content, streamType) {{
            try {{
                console.log(`📄 渲染HTML流式内容: ${{streamType}}`);
                
                switch(streamType) {{
                    case 'start':
                        // 开始HTML流
                        startHtmlStream(content);
                        break;
                    case 'chunk':
                        // HTML流片段
                        appendHtmlStreamChunk(content);
                        break;
                    case 'end':
                        // 结束HTML流
                        endHtmlStream(content);
                        break;
                    case 'complete':
                        // 完整HTML内容
                        renderCompleteHtml(content);
                        break;
                    default:
                        // 默认处理
                        renderDefaultHtml(content);
                        break;
                }}
                
            }} catch (error) {{
                console.error('📄 HTML流式内容渲染失败:', error);
                addMessage(`HTML渲染失败: ${{error.message}}`, false, 'text');
            }}
        }}
        
        // 开始HTML流
        function startHtmlStream(content) {{
            console.log('📄 开始HTML流');
            
            // 创建HTML流容器
            const htmlStreamContainer = document.createElement('div');
            htmlStreamContainer.id = 'html-stream-container';
            htmlStreamContainer.className = 'html-stream-container';
            htmlStreamContainer.style.cssText = `
                background: rgba(255, 255, 255, 0.95);
                border-radius: 12px;
                padding: 16px;
                margin: 8px 0;
                border: 1px solid rgba(0, 0, 0, 0.1);
                backdrop-filter: blur(10px);
                max-height: 300px;
                overflow-y: auto;
            `;
            
            // 添加流式内容
            htmlStreamContainer.innerHTML = content;
            
            // 添加到聊天容器
            const chatMessages = document.getElementById('chat-messages');
            if (chatMessages) {{
                chatMessages.appendChild(htmlStreamContainer);
                chatMessages.scrollTop = chatMessages.scrollHeight;
            }}
            
            // 保存容器引用
            window.currentHtmlStreamContainer = htmlStreamContainer;
        }}
        
        // 追加HTML流片段
        function appendHtmlStreamChunk(content) {{
            console.log('📄 追加HTML流片段');
            
            const container = window.currentHtmlStreamContainer;
            if (container) {{
                container.innerHTML += content;
                container.scrollTop = container.scrollHeight;
            }} else {{
                // 如果没有容器，创建一个新的
                startHtmlStream(content);
            }}
        }}
        
        // 结束HTML流
        function endHtmlStream(content) {{
            console.log('📄 结束HTML流');
            
            const container = window.currentHtmlStreamContainer;
            if (container) {{
                if (content) {{
                    container.innerHTML += content;
                }}
                
                // 添加结束标记
                const endMarker = document.createElement('div');
                endMarker.className = 'html-stream-end';
                endMarker.style.cssText = `
                    text-align: center;
                    color: #666;
                    font-size: 12px;
                    margin-top: 8px;
                    padding-top: 8px;
                    border-top: 1px solid rgba(0, 0, 0, 0.1);
                `;
                endMarker.textContent = 'HTML内容加载完成';
                container.appendChild(endMarker);
                
                // 清理引用
                window.currentHtmlStreamContainer = null;
            }}
        }}
        
        // 渲染完整HTML内容
        function renderCompleteHtml(content) {{
            console.log('📄 渲染完整HTML内容');
            
            // 创建HTML内容容器
            const htmlContainer = document.createElement('div');
            htmlContainer.className = 'html-content-container';
            htmlContainer.style.cssText = `
                background: rgba(255, 255, 255, 0.95);
                border-radius: 12px;
                padding: 16px;
                margin: 8px 0;
                border: 1px solid rgba(0, 0, 0, 0.1);
                backdrop-filter: blur(10px);
                max-height: 400px;
                overflow-y: auto;
            `;
            
            // 安全地设置HTML内容
            try {{
                htmlContainer.innerHTML = content;
            }} catch (error) {{
                console.error('HTML内容设置失败:', error);
                htmlContainer.textContent = 'HTML内容渲染失败';
            }}
            
            // 添加到聊天容器
            const chatMessages = document.getElementById('chat-messages');
            if (chatMessages) {{
                chatMessages.appendChild(htmlContainer);
                chatMessages.scrollTop = chatMessages.scrollHeight;
            }}
        }}
        
        // 默认HTML处理
        function renderDefaultHtml(content) {{
            console.log('📄 默认HTML处理');
            
            // 简单的HTML内容显示
            addMessage(content, false, 'html');
        }}
        
        // 详细的错误处理系统
        function handleWebSocketError(error) {{
            try {{
                console.error('🔴 WebSocket错误详情:', error);
                
                // 错误分类处理
                if (error.code) {{
                    switch(error.code) {{
                        case 1006:
                            addMessage('连接异常关闭，请检查网络连接', false, 'error');
                            break;
                        case 1000:
                            addMessage('连接正常关闭', false, 'info');
                            break;
                        case 1001:
                            addMessage('连接端点离开，正在重连...', false, 'warning');
                            setTimeout(() => initWebSocket(), 3000);
                            break;
                        case 1002:
                            addMessage('协议错误，请刷新页面重试', false, 'error');
                            break;
                        case 1003:
                            addMessage('数据类型错误', false, 'error');
                            break;
                        case 1004:
                            addMessage('保留状态码', false, 'error');
                            break;
                        case 1005:
                            addMessage('无状态码，连接异常', false, 'error');
                            break;
                        case 1007:
                            addMessage('数据格式错误', false, 'error');
                            break;
                        case 1008:
                            addMessage('策略违规', false, 'error');
                            break;
                        case 1009:
                            addMessage('消息过大', false, 'error');
                            break;
                        case 1010:
                            addMessage('扩展协商失败', false, 'error');
                            break;
                        case 1011:
                            addMessage('服务器错误', false, 'error');
                            break;
                        case 1012:
                            addMessage('服务重启', false, 'info');
                            setTimeout(() => initWebSocket(), 5000);
                            break;
                        case 1013:
                            addMessage('服务过载', false, 'warning');
                            setTimeout(() => initWebSocket(), 10000);
                            break;
                        case 1014:
                            addMessage('网关错误', false, 'error');
                            break;
                        case 1015:
                            addMessage('TLS握手失败', false, 'error');
                            break;
                        default:
                            addMessage(`未知错误代码: ${{error.code}}`, false, 'error');
                            break;
                    }}
                }} else {{
                    // 通用错误处理
                    addMessage('WebSocket连接错误，请检查网络', false, 'error');
                }}
                
                // 记录错误到控制台
                console.error('错误详情:', {{
                    code: error.code,
                    reason: error.reason,
                    wasClean: error.wasClean,
                    timestamp: new Date().toISOString()
                }});
                
            }} catch (e) {{
                console.error('错误处理函数本身出错:', e);
                addMessage('系统错误，请刷新页面', false, 'error');
            }}
        }}
        
        // 网络错误处理
        function handleNetworkError(error, context) {{
            console.error(`🔴 网络错误 [${{context}}]:`, error);
            
            if (error.name === 'TypeError' && error.message.includes('fetch')) {{
                addMessage('网络连接失败，请检查网络设置', false, 'error');
            }} else if (error.name === 'AbortError') {{
                addMessage('请求被取消', false, 'warning');
            }} else if (error.name === 'TimeoutError') {{
                addMessage('请求超时，请重试', false, 'warning');
            }} else {{
                addMessage(`网络错误: ${{error.message}}`, false, 'error');
            }}
        }}
        
        // 音频错误处理
        function handleAudioError(error, context) {{
            console.error(`🔴 音频错误 [${{context}}]:`, error);
            
            if (error.name === 'NotAllowedError') {{
                addMessage('音频权限被拒绝，请在浏览器设置中允许音频播放', false, 'error');
            }} else if (error.name === 'NotSupportedError') {{
                addMessage('浏览器不支持音频播放', false, 'error');
            }} else if (error.name === 'AbortError') {{
                addMessage('音频播放被中断', false, 'warning');
            }} else {{
                addMessage(`音频错误: ${{error.message}}`, false, 'error');
            }}
        }}
        
        // 设备控制错误处理
        function handleDeviceControlError(error, context) {{
            console.error(`🔴 设备控制错误 [${{context}}]:`, error);
            
            if (error.name === 'TypeError' && error.message.includes('fetch')) {{
                addMessage('设备连接失败，请检查设备网络', false, 'error');
            }} else if (error.status === 404) {{
                addMessage('设备接口不存在', false, 'error');
            }} else if (error.status === 500) {{
                addMessage('设备内部错误', false, 'error');
            }} else if (error.status === 403) {{
                addMessage('设备访问被拒绝', false, 'error');
            }} else {{
                addMessage(`设备控制错误: ${{error.message}}`, false, 'error');
            }}
        }}
        
        // 全局错误捕获
        window.addEventListener('error', function(event) {{
            console.error('🔴 全局错误:', event.error);
            
            // 根据错误类型进行分类处理
            if (event.error && event.error.name) {{
                switch(event.error.name) {{
                    case 'TypeError':
                        if (event.error.message.includes('fetch')) {{
                            handleNetworkError(event.error, 'Global');
                        }} else {{
                            addMessage(`类型错误: ${{event.error.message}}`, false, 'error');
                        }}
                        break;
                    case 'ReferenceError':
                        addMessage(`引用错误: ${{event.error.message}}`, false, 'error');
                        break;
                    case 'SyntaxError':
                        addMessage(`语法错误: ${{event.error.message}}`, false, 'error');
                        break;
                    default:
                        addMessage(`未知错误: ${{event.error.message}}`, false, 'error');
                        break;
                }}
            }} else {{
                addMessage('发生未知错误，请刷新页面重试', false, 'error');
            }}
        }});
        
        // Promise错误捕获
        window.addEventListener('unhandledrejection', function(event) {{
            console.error('🔴 未处理的Promise错误:', event.reason);
            addMessage(`异步操作失败: ${{event.reason}}`, false, 'error');
        }});
        
        // 更新连接状态
        function updateConnectionStatus(status, text) {{
            const statusElements = document.querySelectorAll('[id^="connection-status"]');
            statusElements.forEach(element => {{
                element.textContent = text;
                element.style.color = status === 'connected' ? '#67c23a' : '#f56c6c';
            }});
        }}
        
        // 打断对话
        function interruptConversation() {{
            if (currentRequestId && ws && ws.readyState === WebSocket.OPEN) {{
                const messageData = {{
                    type: 'interrupt',
                    interrupted_request_id: currentRequestId,
                    timestamp: Date.now()
                }};
                ws.send(JSON.stringify(messageData));
                addMessage('已发送打断指令', false, 'text');
                currentRequestId = null;
                
                // 停止当前音频播放
                stopCurrentAudio();
            }}
        }}
        
        // 静音切换 - 完整实现
        function toggleMute() {{
            const muteBtn = document.getElementById('mute-btn');
            isMuted = !isMuted;
            
            if (isMuted) {{
                // 静音状态：停止当前录音，禁用麦克风，停止音频播放
                if (mediaRecorder && mediaRecorder.state === 'recording') {{
                    mediaRecorder.stop();
                    isRecording = false;
                    stopCountdown();
                    switchState('initial');
                }}
                
                // 停止当前音频播放
                stopCurrentAudio();
                
                // 更新UI为静音状态
                muteBtn.textContent = '取消静音';
                muteBtn.style.background = 'rgba(239, 68, 68, 0.8)';
                muteBtn.style.opacity = '0.6';
                
                // 禁用所有麦克风按钮
                const recordBtns = ['record-btn', 'record-btn-chat'];
                recordBtns.forEach(btnId => {{
                    const btn = document.getElementById(btnId);
                    if (btn) {{
                        btn.style.opacity = '0.3';
                        btn.style.pointerEvents = 'none';
                    }}
                }});
                
                addMessage('已静音，麦克风和音频播放已禁用', false, 'text');
                console.log('🔇 静音模式已启用');
                
            }} else {{
                // 取消静音状态：恢复麦克风功能
                muteBtn.textContent = '静音';
                muteBtn.style.background = 'rgba(107, 114, 128, 0.8)';
                muteBtn.style.opacity = '1';
                
                // 恢复所有麦克风按钮
                const recordBtns = ['record-btn', 'record-btn-chat'];
                recordBtns.forEach(btnId => {{
                    const btn = document.getElementById(btnId);
                    if (btn) {{
                        btn.style.opacity = '1';
                        btn.style.pointerEvents = 'auto';
                    }}
                }});
                
                addMessage('已取消静音，麦克风已恢复', false, 'text');
                console.log('🔊 静音模式已关闭');
            }}
        }}
        
        // 清除记忆
        async function clearMemory() {{
            try {{
                const response = await fetch('http://10.11.100.187:8092/chat/clean_short_memory', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify({{
                        uuid: 'key',
                        user: '用户',
                        assistant: '数字人',
                        chat_id: window.digitalHumanConfig?.projectId || 'default'
                    }})
                }});
                
                if (response.ok) {{
                    addMessage('对话记忆已清除', false, 'text');
                }} else {{
                    console.error('清除记忆失败:', response.status, response.statusText);
                    addMessage('清除记忆失败: ' + response.statusText, false, 'error');
                }}
            }} catch (error) {{
                console.error('清除记忆失败:', error);
                addMessage('清除记忆失败: ' + error.message, false, 'error');
            }}
        }}
        
        // 设置全局配置
        window.digitalHumanConfig = {{}};
        window.chatPanelConfig = {{}};
        
        try {{
            window.digitalHumanConfig = JSON.parse('{}');
            window.chatPanelConfig = JSON.parse('{}');
            
            // 打印配置信息用于调试
            console.log('数字人配置:', window.digitalHumanConfig);
            console.log('聊天面板配置:', window.chatPanelConfig);
        }} catch (e) {{
            console.error('配置解析失败:', e);
        }}
        
        // 获取设备控制配置
        function getDeviceControlInfo() {{
            const config = window.digitalHumanConfig || {{}};
            const chatConfig = window.chatPanelConfig || {{}};
            
            // 这里可以根据配置返回设备控制信息
            // 例如：根据项目ID或用户ID获取特定的设备控制配置
            return {{
                // 示例设备控制配置
                button_name: [
                    {{
                        targetIp: config.deviceIp || '192.168.1.100',
                        port: config.devicePort || 8080,
                        command: 'status',
                        commandType: 'GET',
                        payload: '',
                        isHex: false
                    }}
                ]
            }};
        }}
    </script>
    "#,
    x, y, width, height, background_style,
    case_buttons_html,
    control_buttons_html,
    digital_human_config_json, chat_panel_config_json
)
}

// 非数字人类型的通用简单页面（避免一体机/中控看到数字人样式）
// 移除 generic 页面，恢复原先单一数字人页面生成逻辑

// 创建HTML WebView窗口（临时文件方式）
// duplicate removed
/* async fn create_html_webview_window(app_handle: &tauri::AppHandle, width: u32, height: u32, html_content: &str, digital_human_config: Option<DigitalHumanConfig>, state: Option<&DigitalHumanState>) -> Result<String, String> {
    use tauri::{WebviewWindowBuilder, WebviewUrl};
    use std::{fs, path::PathBuf};

    println!("开始创建HTML WebView窗口(临时文件方式)...");

    // 写入临时HTML文件
    let mut temp_path: PathBuf = std::env::temp_dir();
    let file_name = format!("digital_human_{}.html", chrono::Local::now().timestamp_millis());
    temp_path.push(file_name);
    
    fs::write(&temp_path, html_content).map_err(|e| e.to_string())?;
    
    // 拼接 file:// URL（Windows斜杠处理）
    let file_url = format!("file:///{}", temp_path.to_string_lossy().replace('\\', "/"));
    println!("加载临时页面: {}", file_url);
    
    // 创建WebView窗口
    let window = WebviewWindowBuilder::new(
        app_handle,
        "digital-human-webview",
        WebviewUrl::External(file_url.parse::<url::Url>().map_err(|e| e.to_string())?)
    )
    .title("数字人页面")
    .inner_size(width as f64, height as f64)
    .resizable(false)
    .build()
    .map_err(|e| e.to_string())?;

    // 将数字人配置存储到Tauri状态
    if let Some(config) = digital_human_config {
        if let Some(state) = state {
            if let Ok(mut guard) = state.lock() {
                *guard = Some(config);
            }
        }
    }
    
    Ok(format!("窗口ID: {}", window.label()))
} */

// 新的HTML WebView渲染命令
// 重复定义已清理，保留上方唯一实现

#[allow(dead_code)]
fn parse_page_config_to_elements_legacy1(_page_config: &PageConfig) -> Vec<wgpu_renderer::PageElement> {
    Vec::new()
}

// 解析颜色字符串为RGB数组
// 重复定义移除（保留下方功能更完整的实现）

// 辅助函数：解析URL，如果是本地文件ID，则转换为文件路径
fn resolve_font_url_like(url: &str) -> String {
    if url.is_empty() { return String::new(); }
    url.to_string()
}

// 非数字人类型的通用简单页面（避免一体机/中控看到数字人样式）
// 移除 generic 页面，恢复原先单一数字人页面生成逻辑

// 非数字人类型的通用简单页面（避免一体机/中控看到数字人样式）
// 移除 generic 页面，恢复原先单一数字人页面生成逻辑
// 删除重复的旧实现，保留单一实现

// 新的HTML WebView渲染命令
#[tauri::command]
async fn render_html_with_webview(html_data: serde_json::Value, app_handle: tauri::AppHandle, digital_human_config: Option<DigitalHumanConfig>, state: tauri::State<'_, DigitalHumanState>) -> Result<String, String> {
    println!("开始渲染HTML WebView...");
    
    // 解析HTML数据
    let project_id = html_data["projectId"].as_str().unwrap_or("unknown");
    let project_name = html_data["projectName"].as_str().unwrap_or("数字人");
    let html_content = html_data["htmlContent"].as_str().unwrap_or("");
    let screen_width = html_data["screenWidth"].as_u64().unwrap_or(1920) as u32;
    let screen_height = html_data["screenHeight"].as_u64().unwrap_or(1080) as u32;
    
    println!("项目ID: {}, 项目名称: {}", project_id, project_name);
    println!("HTML内容长度: {}", html_content.len());
    println!("屏幕尺寸: {}x{}", screen_width, screen_height);
    
    // 创建WebView窗口显示HTML内容
    create_html_webview_window(&app_handle, screen_width, screen_height, html_content, digital_human_config, Some(&state)).await
}

#[allow(dead_code)]
fn parse_page_config_to_elements_legacy2(_page_config: &PageConfig) -> Vec<wgpu_renderer::PageElement> {
    Vec::new()
}

// 解析颜色字符串为RGB数组
// duplicate removed
/* fn parse_color_to_rgb(color_str: &str) -> [f32; 3] {
    let color_str = color_str.trim_start_matches('#');
    
    if color_str.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&color_str[0..2], 16),
            u8::from_str_radix(&color_str[2..4], 16),
            u8::from_str_radix(&color_str[4..6], 16),
        ) {
            return [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
        }
    }
    // 默认返回黑色
    [0.0, 0.0, 0.0]
} */

// 辅助函数：解析URL，如果是本地文件ID，则转换为文件路径
// 重复定义移除（保留下方功能更完整的实现）

// 检查字符串是否符合UUID格式
fn is_uuid_format(s: &str) -> bool {
    // 检查是否包含UUID部分（带连字符，长度合理）
    s.len() == 36 && s.chars().filter(|&c| c == '-').count() == 4 && s.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

// 检查路径是否安全，防止路径遍历攻击
fn is_safe_path(path: &std::path::Path, base: &std::path::Path) -> bool {
    path.starts_with(base) && !path.to_string_lossy().contains("..")
}

// 辅助函数：获取文件下载URL（简化版，实际应调用后端API）
fn get_file_download_url(_file_id: &str) -> Option<String> {
    // 简化方案：直接返回None，让系统使用本地文件查找
    None
}

// 辅助函数：在本地查找下载的文件
fn lookup_download_map(file_id: &str) -> Option<String> {
    use std::fs;
    let project_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    
    println!("🔍 查找文件ID: {}", file_id);
    
    // 首先在assets目录中查找（主要位置）
    let assets_dir = project_root.join("assets");
    println!("🔍 在assets目录中查找: {:?}", assets_dir);
    
    if let Ok(entries) = fs::read_dir(&assets_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() {
                if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                    println!("🔍 检查文件: {}", file_name);
                    // 检查文件名是否包含file_id
                    if file_name.contains(file_id) {
                        // 返回相对于frontend/public的路径
                        let relative_path = format!("assets/{}", file_name);
                        println!("✅ 在assets目录中找到文件: {} -> {}", file_name, relative_path);
                        return Some(relative_path);
                    }
                }
            }
        }
    } else {
        println!("❌ 无法读取assets目录: {:?}", assets_dir);
    }
    
    // 如果assets目录没找到，再在downloads目录中查找
    let download_dir = project_root.join("frontend").join("public").join("downloads");
    println!("🔍 在downloads目录中查找: {:?}", download_dir);

    if let Ok(entries) = fs::read_dir(&download_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() {
                if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                    println!("🔍 检查文件: {}", file_name);
                    // 检查文件名是否包含file_id
                    if file_name.contains(file_id) {
                        // 返回相对于frontend/public的路径
                        if let Ok(relative_path) = path.strip_prefix(&project_root.join("frontend").join("public")) {
                            println!("✅ 在downloads目录中找到文件: {} -> {}", file_name, relative_path.to_string_lossy());
                            return Some(relative_path.to_string_lossy().into_owned());
                        }
                    }
                }
            }
        }
    } else {
        println!("❌ 无法读取downloads目录: {:?}", download_dir);
    }
    
    println!("❌ 未找到文件ID: {}", file_id);
    None
}

// 辅助函数：解析图片URL，如果是本地文件ID，则转换为文件路径
fn resolve_image_url_like(url: &str) -> String {
    println!("解析图片URL: '{}'", url);
    if url.is_empty() {
        return String::new();
    }

    // 检查是否是本地文件ID
    if is_uuid_format(url) {
        if let Some(path) = lookup_download_map(url) {
            let project_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
            let absolute_path = project_root.join(path);
            return format!("file:///{}", absolute_path.to_string_lossy().replace('\\', "/"));
        } else {
            // 如果本地找不到文件，直接返回原URL，让前端处理
            println!("本地未找到文件ID: {}, 返回原URL", url);
            return url.to_string();
        }
    }
    url.to_string()
}

// 生成字体CSS
fn generate_font_css(font_url: &str) -> String {
    if font_url.is_empty() {
        return String::new();
    }
    format!(
        r#"
        @font-face {{
            font-family: 'CustomFont';
            src: url('{}') format('woff2'),
                 url('{}') format('woff');
            font-weight: normal;
            font-style: normal;
        }}
        "#,
        font_url, font_url
    )
}

// 生成多页面HTML
fn generate_elements_html_with_page_prefix(elements: &[ElementConfig], page_name: &str) -> String {
    let mut html = String::new();
    for element_config in elements {
        match element_config {
            ElementConfig::Button(button_config) => {
                let x = button_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = button_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = button_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                let height = button_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(50.0) as i32;
                let background_color = button_config.color.clone().unwrap_or_else(|| "#007bff".to_string());
                let text = button_config.text.as_ref().and_then(|t| t.content.clone()).unwrap_or_else(|| "Button".to_string());
                let text_color = button_config.text.as_ref().and_then(|t| t.text_color.clone()).unwrap_or_else(|| "#ffffff".to_string());
                let font_size = button_config.text.as_ref().and_then(|t| t.font_size).unwrap_or(16) as i32;
                let action_type = button_config.action_type.clone().unwrap_or_else(|| "none".to_string());
                let target_page_id = button_config.target_page_id.clone().unwrap_or_else(|| "".to_string());
                let sprite_url = button_config.sprite_url.clone().unwrap_or_else(|| "".to_string());
                let color = button_config.color.clone().unwrap_or_else(|| "transparent".to_string());

                let font_family = if let Some(font_config) = &button_config.text {
                    if let Some(font_url) = &font_config.font {
                        if !font_url.is_empty() {
                            "CustomFont, \"Microsoft YaHei\", sans-serif"
                        } else {
                            "\"Microsoft YaHei\", sans-serif"
                        }
                    } else {
                        "\"Microsoft YaHei\", sans-serif"
                    }
                } else {
                    "'Microsoft YaHei', sans-serif"
                };

                let click_url = if action_type == "navigate" || action_type == "navigatePage" {
                    format!("javascript:switchPage('{}')", target_page_id)
                } else {
                    format!("javascript:if(window.__TAURI__ && window.__TAURI__.invoke) {{ window.__TAURI__.invoke('handle_button_click', {{ button_name: '{}' }}) }} else {{ console.log('Tauri invoke not available, button clicked: {}') }}", button_config.base.name.clone().unwrap_or_default(), button_config.base.name.clone().unwrap_or_default())
                };

                let background_style = if !sprite_url.is_empty() {
                    let resolved_url = resolve_image_url_like(&sprite_url);
                    format!("background: url('{}') center/cover no-repeat, {};", resolved_url, color)
                } else {
                    format!("background-color: {};", background_color)
                };

                html.push_str(&format!(
                    r#"<button id="{}-{}" class="page-element element-button" data-action="{}" data-target="{}" onclick="{}" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; {}; color: {}; font-size: {}px; font-family: {}; border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; text-align: center; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{}</button>"#,
                    page_name,
                    button_config.base.name.clone().unwrap_or_default(),
                    action_type,
                    target_page_id,
                    click_url,
                    x, y, width, height,
                    background_style,
                    text_color,
                    font_size,
                    font_family,
                    text
                ));
            },
            ElementConfig::Image(image_config) => {
                let x = image_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = image_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = image_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                let height = image_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(100.0) as i32;
                let image_url = image_config.image_url.clone().unwrap_or_else(|| "".to_string());
                let resolved_url = resolve_image_url_like(&image_url);

                html.push_str(&format!(
                    r#"<div class="page-element element-image" style="left: {}px; top: {}px; width: {}px; height: {}px; background: url('{}') center/cover no-repeat; border-radius: 8px;"></div>"#,
                    x, y, width, height, resolved_url
                ));
            },
            ElementConfig::Text(text_config) => {
                let x = text_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = text_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = text_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(200.0) as i32;
                let height = text_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(30.0) as i32;
                let text = text_config.text.clone().unwrap_or_else(|| "Text".to_string());
                let color = text_config.text_color.clone().unwrap_or_else(|| "#000000".to_string());
                let font_size = text_config.font_size.unwrap_or(16) as i32;
                let font_family = if let Some(font) = &text_config.font {
                    if !font.is_empty() { "CustomFont, \"Microsoft YaHei\", sans-serif" } else { "\"Microsoft YaHei\", sans-serif" }
                } else {
                    "'Microsoft YaHei', sans-serif"
                };

                html.push_str(&format!(
                    r#"<div class="page-element element-text" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; color: {}; font-size: {}px; font-family: {}; display: flex; align-items: center; justify-content: center; text-align: center; overflow: hidden;">{}</div>"#,
                    x, y, width, height, color, font_size, font_family, text
                ));
            },
            ElementConfig::Video(video_config) => {
                let x = video_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = video_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = video_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(640.0) as i32;
                let height = video_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(360.0) as i32;
                let video_url = video_config.video_url.clone().unwrap_or_else(|| "".to_string());
                let autoplay = video_config.auto_play.unwrap_or(false);
                let loop_video = video_config.loop_.unwrap_or(false);
                let controls = video_config.controls.is_some();
                let muted = video_config.is_mute.unwrap_or(false);

                html.push_str(&format!(
                    r#"<video class="page-element element-video" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; border-radius: 8px; overflow: hidden;" src="{}" {} {} {} {}></video>"#,
                    x, y, width, height, video_url,
                    if autoplay { "autoplay" } else { "" },
                    if loop_video { "loop" } else { "" },
                    if controls { "controls" } else { "" },
                    if muted { "muted" } else { "" }
                ));
            }
        }
    }
    html
}

// 非数字人类型的通用简单页面（避免一体机/中控看到数字人样式）
// 移除 generic 页面，恢复原先单一数字人页面生成逻辑

// 创建HTML WebView窗口（临时文件方式）
async fn create_html_webview_window(app_handle: &tauri::AppHandle, width: u32, height: u32, html_content: &str, digital_human_config: Option<DigitalHumanConfig>, state: Option<&DigitalHumanState>) -> Result<String, String> {
    use tauri::{WebviewWindowBuilder, WebviewUrl};
    use std::{fs, path::PathBuf};

    println!("开始创建HTML WebView窗口(临时文件方式)...");

    // 写入临时HTML文件
    let mut temp_path: PathBuf = std::env::temp_dir();
    let file_name = format!("digital_human_{}.html", chrono::Local::now().timestamp_millis());
    temp_path.push(file_name);
    fs::write(&temp_path, html_content).map_err(|e| format!("写入临时HTML失败: {}", e))?;

    // 拼接 file:// URL（Windows斜杠处理）
    let file_url = format!("file:///{}", temp_path.to_string_lossy().replace('\\', "/"));
    println!("加载临时页面: {}", file_url);
    
    let window = WebviewWindowBuilder::new(
        app_handle,
        "digital-human-html",
        WebviewUrl::External(file_url.parse().map_err(|e| format!("无效URL: {}", e))?)
    )
    .title("数字人界面")
    .inner_size(width as f64, height as f64)
    .decorations(false)
    .resizable(false)
    .fullscreen(true)
    .build()
    .map_err(|e| format!("创建WebView窗口失败: {}", e))?;
    
    println!("WebView窗口创建成功，窗口ID: {}", window.label());
    
    // 数字人模型加载完成，更新API服务状态
    if let Some(dh_config) = digital_human_config {
        println!("数字人模型加载完成，更新API服务状态");
        println!("数字人配置: {:?}", dh_config);
        
        // 直接更新全局状态
        if let Some(state) = state {
            if let Ok(mut state_guard) = state.lock() {
                *state_guard = Some(dh_config);
                println!("✅ 数字人配置已更新到API服务全局状态");
            } else {
                println!("❌ 无法获取状态锁");
            }
        } else {
            println!("❌ 无法获取数字人状态");
        }
    }
    
    Ok(format!("窗口ID: {}", window.label()))
}

// 新的HTML WebView渲染命令
// 重复定义移除（保留上方唯一实现）

// 解析页面配置为渲染元素
fn parse_page_config_to_elements(page_config: &PageConfig) -> Vec<wgpu_renderer::PageElement> {
    let mut elements = Vec::new();
    
    println!("开始解析PageConfig...");
    println!("PageConfig结构: {:?}", page_config);
    
    // 获取主页面索引
    let main_page_index = page_config.mainpage.unwrap_or(0) as usize;
    println!("主页面索引: {}", main_page_index);
    
    if let Some(pages) = &page_config.data {
        println!("找到页面数据，共 {} 页", pages.len());
        
        if let Some(main_page) = pages.get(main_page_index) {
            println!("解析主页面: {:?}", main_page.name);
            println!("主页面元素数量: {:?}", main_page.elements.as_ref().map(|e| e.len()));
            
            // 解析页面元素
            if let Some(page_elements) = &main_page.elements {
                println!("开始解析 {} 个页面元素", page_elements.len());
                for (i, element) in page_elements.iter().enumerate() {
                    println!("解析元素 {}: {:?}", i, element);
                    match element {
                        ElementConfig::Button(button) => {
                            let color = parse_color_to_rgb(button.color.as_deref().unwrap_or("#409eff"));
                            // 修复按钮文本提取逻辑
                            let text = button.text.as_ref()
                                .and_then(|t| t.content.as_ref())
                                .filter(|s| !s.trim().is_empty())
                                .cloned()
                                .or_else(|| Some(format!("按钮{}", i + 1)));
                            
                            elements.push(wgpu_renderer::PageElement {
                                element_type: "Button".to_string(),
                                name: button.base.name.clone().unwrap_or("按钮".to_string()),
                                x: button.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                                y: button.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                                width: button.base.size.as_ref().map(|s| s.width.unwrap_or(100.0)).unwrap_or(100.0),
                                height: button.base.size.as_ref().map(|s| s.height.unwrap_or(50.0)).unwrap_or(50.0),
                                color,
                                text,
                                image_url: button.sprite_url.clone(),
                            });
                        },
                        ElementConfig::Text(text) => {
                            elements.push(wgpu_renderer::PageElement {
                                element_type: "Text".to_string(),
                                name: text.base.name.clone().unwrap_or("文本".to_string()),
                                x: text.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                                y: text.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                                width: text.base.size.as_ref().map(|s| s.width.unwrap_or(200.0)).unwrap_or(200.0),
                                height: text.base.size.as_ref().map(|s| s.height.unwrap_or(30.0)).unwrap_or(30.0),
                                color: parse_color_to_rgb(text.text_color.as_deref().unwrap_or("#000000")),
                                text: text.text.clone(),
                                image_url: None,
                            });
                        },
                        ElementConfig::Image(image) => {
                            elements.push(wgpu_renderer::PageElement {
                                element_type: "Image".to_string(),
                                name: image.base.name.clone().unwrap_or("图片".to_string()),
                                x: image.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                                y: image.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                                width: image.base.size.as_ref().map(|s| s.width.unwrap_or(100.0)).unwrap_or(100.0),
                                height: image.base.size.as_ref().map(|s| s.height.unwrap_or(100.0)).unwrap_or(100.0),
                                color: parse_color_to_rgb(image.image_color.as_deref().unwrap_or("#ffffff")),
                                text: None,
                                image_url: image.image_url.clone(),
                            });
                        },
                        ElementConfig::Video(video) => {
                            elements.push(wgpu_renderer::PageElement {
                                element_type: "Video".to_string(),
                                name: video.base.name.clone().unwrap_or("视频".to_string()),
                                x: video.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                                y: video.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                                width: video.base.size.as_ref().map(|s| s.width.unwrap_or(200.0)).unwrap_or(200.0),
                                height: video.base.size.as_ref().map(|s| s.height.unwrap_or(150.0)).unwrap_or(150.0),
                                color: [0.0, 0.0, 0.0], // 视频默认黑色
                                text: None,
                                image_url: video.video_url.clone(),
                            });
                        },
                    }
                }
            }
        }
    }
    
    // 如果没有解析到元素，添加一些默认元素
    if elements.is_empty() {
        println!("警告：没有解析到任何元素，使用默认元素");
    }
    
    println!("最终解析结果：共 {} 个元素", elements.len());
    for (i, element) in elements.iter().enumerate() {
        println!("最终元素 {}: {:?}", i, element);
    }
    
    elements
}

// 解析颜色字符串为RGB数组
fn parse_color_to_rgb(color_str: &str) -> [f32; 3] {
    let color_str = color_str.trim_start_matches('#');
    
    // 处理 8 位颜色（包含 alpha 通道）
    if color_str.len() == 8 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&color_str[0..2], 16),
            u8::from_str_radix(&color_str[2..4], 16),
            u8::from_str_radix(&color_str[4..6], 16),
        ) {
            return [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
        }
    }
    
    // 处理 6 位颜色
    if color_str.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&color_str[0..2], 16),
            u8::from_str_radix(&color_str[2..4], 16),
            u8::from_str_radix(&color_str[4..6], 16),
        ) {
            return [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
        }
    }
    
    // 默认返回橙色（#FF7F4C）
    [1.0, 0.498, 0.298]
}

// 解析字体URL，支持http/https、data URL、本地文件路径、文件ID
// duplicate removed
/* fn resolve_font_url_like(url: &str) -> String {
    if url.is_empty() {
        return "".to_string();
    }
    
    // 已经是完整URL
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("data:") {
        return url.to_string();
    }
    
    // 处理文件ID（如 "Fonts/font_0001" 或 UUID格式）
    if url.starts_with("Fonts/") || url.contains("-") {
        // 这里应该通过接口获取文件URL，暂时跳过字体加载
        // TODO: 实现文件ID到URL的转换
        println!("字体文件ID: {}, 暂时跳过字体加载", url);
        return "".to_string(); // 返回空字符串，跳过字体加载
    }
    
    // 相对路径，转换为绝对路径
    if url.starts_with("./") || url.starts_with("../") || (!url.starts_with("/") && !url.contains("://")) {
        let project_root = std::env::current_dir().unwrap_or_default();
        let absolute_path = project_root.join("frontend").join("public").join(url);
        return format!("file:///{}", absolute_path.to_string_lossy().replace('\\', "/"));
    }
    
    url.to_string()
} */

// 验证UUID格式（支持带后缀如:1）
// duplicate removed
/* fn is_uuid_format(s: &str) -> bool {
    // 检查是否包含UUID部分（带连字符，长度合理）
    let uuid_part = if let Some(colon_pos) = s.find(':') {
        &s[..colon_pos]
    } else {
        s
    };
    
    uuid_part.contains("-") && uuid_part.len() > 20 && uuid_part.len() < 50 && 
    uuid_part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
} */

// 验证路径安全性
// duplicate removed
/* fn is_safe_path(path: &std::path::Path, base: &std::path::Path) -> bool {
    path.starts_with(base) && !path.to_string_lossy().contains("..")
} */

// 尝试通过后端接口获取文件下载URL
// duplicate removed
/* fn get_file_download_url(file_id: &str) -> Option<String> {
    // 简化方案：直接返回None，让系统使用本地文件查找
    // 这样避免了复杂的异步HTTP调用
    println!("文件ID: {} - 使用本地文件查找", file_id);
    None
} */

// 从 assets/download_map.json 读取 file_id → url 的映射（临时方案）
// duplicate removed
/* fn lookup_download_map(file_id: &str) -> Option<String> {
    use std::fs;
    use std::path::PathBuf;

    let project_root = std::env::current_dir().ok()?;
    let map_path: PathBuf = project_root.join("assets").join("download_map.json");
    
    // 如果映射文件不存在，返回None
    if !map_path.exists() {
        return None;
    }
    
    let content = fs::read_to_string(map_path).ok()?;
    let map_json: serde_json::Value = serde_json::from_str(&content).ok()?;
    
    // 支持 {"<id>": "http(s)://..."} 或 {"mappings": {"<id>": "..."}}
    if let Some(url) = map_json.get(file_id).and_then(|v| v.as_str()) {
        return Some(url.to_string());
    }
    if let Some(obj) = map_json.get("mappings").and_then(|v| v.as_object()) {
        if let Some(v) = obj.get(file_id).and_then(|v| v.as_str()) {
            return Some(v.to_string());
        }
    }
    None
} */

// 解析图片URL，支持http/https、data URL、本地文件路径、文件ID
// duplicate removed
/* fn resolve_image_url_like(url: &str) -> String {
    println!("解析图片URL: '{}'", url);
    
    if url.is_empty() {
        return "".to_string();
    }
    
    // 已经是完整URL，直接返回
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("data:") {
        return url.to_string();
    }
    
    // 清理URL，去掉可能的后缀
    let clean_url = if url.contains(":") && !url.starts_with("http") && !url.starts_with("data:") {
        &url[..url.find(':').unwrap_or(url.len())]
    } else {
        url
    };

    // 处理文件ID（UUID格式）
    if is_uuid_format(clean_url) {
        let clean_uuid = if let Some(colon_pos) = clean_url.find(':') {
            &clean_url[..colon_pos]
        } else {
            clean_url
        };
        
        println!("查找文件ID: {}", clean_uuid);
        
        // 直接查找本地assets目录
        if let Ok(project_root) = std::env::current_dir() {
            let assets_dir = project_root.join("assets");
            
            // 1. 精确匹配
            let candidate = assets_dir.join(clean_uuid);
            if is_safe_path(&candidate, &project_root) && candidate.exists() {
                let file_url = format!("file:///{}", candidate.to_string_lossy().replace('\\', "/"));
                println!("找到本地文件: {}", file_url);
                return file_url;
            }
            
            // 2. 尝试常见扩展名
            for ext in [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp"] {
                let p = assets_dir.join(format!("{}{}", clean_uuid, ext));
                if is_safe_path(&p, &project_root) && p.exists() {
                    let file_url = format!("file:///{}", p.to_string_lossy().replace('\\', "/"));
                    println!("找到本地文件(带扩展): {}", file_url);
                    return file_url;
                }
            }
            
            // 3. 模糊匹配
            if let Ok(entries) = std::fs::read_dir(&assets_dir) {
                for entry in entries.flatten() {
                    if let Some(file_name) = entry.file_name().to_str() {
                        if file_name.contains(clean_uuid) {
                            let file_url = format!("file:///{}", entry.path().to_string_lossy().replace('\\', "/"));
                            println!("找到本地文件(模糊匹配): {}", file_url);
                            return file_url;
                        }
                    }
                }
            }
        }

        // 4. 如果都找不到，返回占位符
        println!("未找到文件: {}，使用占位符", clean_uuid);
        return format!("https://via.placeholder.com/300x200/FF8A65/FFFFFF?text={}", &clean_uuid[0..8]);
    }
    
    // 相对路径，转换为绝对路径
    if clean_url.starts_with("./") || clean_url.starts_with("../") || (!clean_url.starts_with("/") && !clean_url.contains("://")) {
        let project_root = std::env::current_dir().unwrap_or_default();
        let absolute_path = project_root.join("frontend").join("public").join(clean_url);
        return format!("file:///{}", absolute_path.to_string_lossy().replace('\\', "/"));
    }
    
    clean_url.to_string()
} */

// 生成字体CSS样式
// duplicate removed
/* fn generate_font_css(font_url: &str) -> String {
    if font_url.is_empty() {
        return "".to_string();
    }
    
    let resolved_url = resolve_font_url_like(font_url);
    if resolved_url.is_empty() {
        return "".to_string();
    }
    
    // 生成@font-face CSS
    format!(
        r#"@font-face {{
            font-family: 'CustomFont';
            src: url('{}') format('truetype');
        }}"#,
        resolved_url
    );
} */

// 生成页面元素HTML（带页面前缀）
// duplicate removed
/* fn generate_elements_html_with_page_prefix(elements: &[ElementConfig], page_name: &str) -> String {
    let mut html = String::new();
    for (index, element) in elements.iter().enumerate() {
        match element {
            ElementConfig::Button(button) => {
                let x = button.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = button.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = button.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                let height = button.base.size.as_ref().and_then(|s| s.height).unwrap_or(50.0) as i32;
                let background_color = button.color.clone().unwrap_or_else(|| "#007bff".to_string());
                let text = button.text.as_ref().and_then(|t| t.content.clone()).unwrap_or_else(|| "Button".to_string());
                let text_color = button.text.as_ref().and_then(|t| t.text_color.clone()).unwrap_or_else(|| "#ffffff".to_string());
                let font_size = button.text.as_ref().and_then(|t| t.font_size).unwrap_or(16) as i32;
                let action_type = button.action_type.clone().unwrap_or_else(|| "none".to_string());
                let target_page_id = button.target_page_id.clone().unwrap_or_else(|| "".to_string());
                let sprite_url = button.sprite_url.clone().unwrap_or_else(|| "".to_string());
                let color = button.color.clone().unwrap_or_else(|| "transparent".to_string());

                let font_family = if let Some(font_config) = &button.text {
                    if let Some(font_url) = &font_config.font {
                    if !font_url.is_empty() {
                        "CustomFont, \"Microsoft YaHei\", sans-serif"
                        } else {
                            "\"Microsoft YaHei\", sans-serif"
                        }
                    } else {
                        "\"Microsoft YaHei\", sans-serif"
                    }
                } else {
                    "'Microsoft YaHei', sans-serif"
                };
                
                let click_url = if action_type == "navigate" || action_type == "navigatePage" {
                    format!("javascript:switchPage('{}')", target_page_id)
                } else {
                    format!("javascript:if(window.__TAURI__ && window.__TAURI__.invoke) {{ window.__TAURI__.invoke('handle_button_click', {{ button_name: '{}' }}) }} else {{ console.log('Tauri invoke not available, button clicked: {}') }}", button_config.base.name.clone().unwrap_or_default(), button_config.base.name.clone().unwrap_or_default())
                };

                let background_style = if !sprite_url.is_empty() {
                    let resolved_url = resolve_image_url_like(&sprite_url);
                        format!("background: url('{}') center/cover no-repeat, {};", resolved_url, color)
                    } else {
                    format!("background-color: {};", background_color)
                };

                html.push_str(&format!(
                    r#"<button id="{}-{}" class="page-element element-button" data-action="{}" data-target="{}" onclick="{}" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; {}; color: {}; font-size: {}px; font-family: {}; border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; text-align: center; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{}</button>"#,
                    page_name,
                    button_config.base.name.clone().unwrap_or_default(),
                    action_type,
                    target_page_id,
                    click_url,
                    x, y, width, height,
                    background_style,
                    text_color,
                    font_size,
                    font_family,
                    text
                ));
            },
            ElementConfig::Image(image_config) => {
                let x = image_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = image_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = image_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                let height = image_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(100.0) as i32;
                let image_url = image_config.image_url.clone().unwrap_or_else(|| "".to_string());
                let resolved_url = resolve_image_url_like(&image_url);

                html.push_str(&format!(
                    r#"<div class="page-element element-image" style="left: {}px; top: {}px; width: {}px; height: {}px; background: url('{}') center/cover no-repeat; border-radius: 8px;"></div>"#,
                    x, y, width, height, resolved_url
                ));
            },
            ElementConfig::Text(text_config) => {
                let x = text_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = text_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = text_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(200.0) as i32;
                let height = text_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(30.0) as i32;
                let text = text_config.text.clone().unwrap_or_else(|| "Text".to_string());
                let color = text_config.text_color.clone().unwrap_or_else(|| "#000000".to_string());
                let font_size = text_config.font_size.unwrap_or(16) as i32;
                let font_family = if let Some(font) = &text_config.font {
                    if !font.is_empty() { "CustomFont, \"Microsoft YaHei\", sans-serif" } else { "\"Microsoft YaHei\", sans-serif" }
                } else {
                    "'Microsoft YaHei', sans-serif"
                };
                
                html.push_str(&format!(
                    r#"<div class="page-element element-text" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; color: {}; font-size: {}px; font-family: {}; display: flex; align-items: center; justify-content: center; text-align: center; overflow: hidden;">{}</div>"#,
                    x, y, width, height, color, font_size, font_family, text
                ));
            },
            ElementConfig::Video(video_config) => {
                let x = video_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                let y = video_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                let width = video_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(640.0) as i32;
                let height = video_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(360.0) as i32;
                let video_url = video_config.video_url.clone().unwrap_or_else(|| "".to_string());
                let autoplay = video_config.auto_play.unwrap_or(false);
                let loop_video = video_config.loop_.unwrap_or(false);
                let controls = video_config.controls.is_some();
                let muted = video_config.is_mute.unwrap_or(false);

                html.push_str(&format!(
                    r#"<video class="page-element element-video" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; border-radius: 8px; overflow: hidden;" src="{}" {} {} {} {}></video>"#,
                    x, y, width, height, video_url,
                    if autoplay { "autoplay" } else { "" },
                    if loop_video { "loop" } else { "" },
                    if controls { "controls" } else { "" },
                    if muted { "muted" } else { "" }
                ));
            }
        }
    }
    html
} */

// 生成包含所有页面的HTML（单页面应用）
fn generate_multi_page_html(page_config: &PageConfig, screen_width: u32, screen_height: u32) -> String {
    println!("开始生成多页面HTML界面...");
    
    // 获取所有页面
    let empty_vec = vec![];
    let pages = page_config.data.as_ref().unwrap_or(&empty_vec);
    let main_page_index = page_config.mainpage.unwrap_or(0) as usize;
    
    // 生成所有页面的HTML
    let mut all_pages_html = String::new();
    for (page_index, page) in pages.iter().enumerate() {
        let default_name = format!("page_{}", page_index);
        let page_name = page.name.as_deref().unwrap_or(&default_name);
        let is_active = if page_index == main_page_index { "active" } else { "" };
        
        // 生成页面背景
        let background_style = if let Some(background) = &page.background {
            if let Some(image_url) = &background.image_url {
                let resolved_url = resolve_image_url_like(image_url);
                format!("background-image: url('{}'); background-size: cover; background-position: center;", resolved_url)
            } else if let Some(color) = &background.image_color {
                format!("background-color: {};", color)
            } else {
                "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
            }
        } else {
            "background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);".to_string()
        };
        
        // 生成页面元素（带页面前缀）
        let elements_html = generate_elements_html_with_page_prefix(&page.elements.as_ref().unwrap_or(&vec![]), page_name);
        
        // 生成数字人区域（只有主页面有）
        let digital_human_html = if page_index == main_page_index {
            if let Some(dh_config) = page_config.digital_human.as_ref() {
                let page_background = page.background.as_ref();
                generate_digital_human_area_html(dh_config, page_background)
            } else { String::new() }
        } else { String::new() };
        
        // 生成聊天面板（只有数字人工程才需要聊天面板）
        let chat_panel_html = if let Some(dh_config) = page_config.digital_human.as_ref() {
            if let Some(chat_panel) = &dh_config.chat_panel {
                println!("🔍 为页面 {} 生成聊天面板（数字人工程）", page_name);
                generate_chat_panel_html(chat_panel, dh_config)
            } else { 
                println!("❌ 页面 {} 的数字人配置中没有聊天面板", page_name);
                String::new() 
            }
        } else { 
            println!("❌ 页面 {} 没有数字人配置，跳过聊天面板生成（中控/一体机项目）", page_name);
            String::new()
        };
        
        all_pages_html.push_str(&format!(
            r#"<div id="page_{}" class="page {}" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; {}">
                {}
                {}
                {}
            </div>"#,
            page_name, is_active, background_style, elements_html, digital_human_html, chat_panel_html
        ));
    }
    
    // 收集所有字体URL并生成字体CSS
    let mut font_css = String::new();
    for page in pages {
        if let Some(elements) = &page.elements {
            for element in elements {
                match element {
                    ElementConfig::Button(button) => {
                        if let Some(font_url) = button.text.as_ref().and_then(|t| t.font.as_ref()) {
                            if !font_url.is_empty() {
                                font_css.push_str(&generate_font_css(font_url));
                            }
                        }
                    },
                    ElementConfig::Text(text) => {
                        if let Some(font_url) = text.font.as_ref() {
                            if !font_url.is_empty() {
                                font_css.push_str(&generate_font_css(font_url));
                            }
                        }
                    },
                    _ => {}
                }
            }
        }
    }
    
    format!(r#"<!DOCTYPE html>
<html lang="zh-CN">
    <head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>多页面界面</title>
    <style>
        {}
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{ font-family: "Microsoft YaHei", sans-serif; width: {}px; height: {}px; overflow: hidden; position: relative; }}
        .page-container {{ position: relative; width: 100%; height: 100%; }}
        .page {{ position: absolute; top: 0; left: 0; width: 100%; height: 100%; display: none; }}
        .page.active {{ display: block; }}
        .digital-human-area {{ position: absolute; top: 50px; left: 50px; width: 300px; height: 400px; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); border-radius: 20px; box-shadow: 0 20px 40px rgba(0, 0, 0, 0.1); display: flex; flex-direction: column; align-items: center; justify-content: center; z-index: 10; }}
        .digital-human-avatar {{ font-size: 80px; color: white; margin-bottom: 20px; }}
        .digital-human-name {{ color: white; font-size: 18px; font-weight: bold; }}
        .chat-panel {{ position: absolute; bottom: 50px; right: 50px; width: 400px; height: 300px; background: rgba(255, 255, 255, 0.95); border-radius: 15px; box-shadow: 0 10px 30px rgba(0, 0, 0, 0.1); display: flex; flex-direction: column; z-index: 10; }}
        .chat-messages {{ flex: 1; padding: 20px; overflow-y: auto; border-bottom: 1px solid #eee; }}
        .chat-input {{ display: flex; padding: 15px; gap: 10px; }}
        .chat-input input {{ flex: 1; padding: 10px; border: 1px solid #ddd; border-radius: 20px; outline: none; }}
        .chat-input button {{ padding: 10px 20px; background: #667eea; color: white; border: none; border-radius: 20px; cursor: pointer; }}
        .page-element {{ position: absolute; z-index: 5; }}
        .element-button {{ background: #8B7CF6; color: white; border: none; border-radius: 8px; cursor: pointer; display: flex; align-items: center; justify-content: center; box-shadow: 0 2px 8px rgba(0,0,0,0.1); transition: all 0.3s ease; }}
        .element-button:hover {{ transform: translateY(-2px); box-shadow: 0 4px 12px rgba(0,0,0,0.15); }}
        .element-text {{ display: flex; align-items: center; justify-content: center; color: #333; }}
        .element-image {{ border-radius: 8px; display: flex; align-items: center; justify-content: center; font-size: 24px; }}
    </style>
    </head>
<body>
    <div class="page-container">
        {}
    </div>
    <script>
        // 页面切换函数
        function switchPage(pageName) {{
            console.log('切换到页面:', pageName);
            
            // 隐藏所有页面
            document.querySelectorAll('.page').forEach(page => {{
                page.classList.remove('active');
            }});
            
            // 显示目标页面
            const targetPage = document.getElementById(`page_${{pageName}}`);
            if (targetPage) {{
                targetPage.classList.add('active');
                console.log('页面切换成功:', pageName);
            }} else {{
                console.error('未找到页面:', pageName);
            }}
        }}
        
        document.addEventListener('DOMContentLoaded', function(){{
            console.log('多页面界面初始化完成');
            
            // 使用事件委托处理按钮点击
            document.addEventListener('click', function(e) {{
                if (e.target.classList.contains('element-button')) {{
                    const action = e.target.getAttribute('data-action');
                    const target = e.target.getAttribute('data-target');
                    
                    console.log('按钮点击:', {{ action, target }});
                    
                    if ((action === 'navigate' || action === 'navigatePage') && target) {{
                        switchPage(target);
                    }}
                }}
            }});
        }});
    </script>
</body>
</html>"#,
        font_css, screen_width, screen_height, all_pages_html)
}

// Tauri命令：获取文件下载URL
#[tauri::command]
fn get_file_download_url_command(file_id: String) -> Result<String, String> {
    println!("获取文件下载URL: {}", file_id);
    
    // 这里应该调用前端的networkService.getDownloadUrl
    // 但由于我们在Rust后端，暂时返回错误
    // 实际实现需要前端调用这个命令，然后前端再调用networkService
    Err("需要前端调用networkService.getDownloadUrl".to_string())
}

// Tauri命令：保存下载的文件到assets目录
#[tauri::command]
fn save_downloaded_file(fileName: String, fileData: Vec<u8>) -> Result<String, String> {
    println!("保存下载的文件: {}", fileName);
    
    // 确保assets目录存在
    let assets_dir = std::env::current_dir()
        .map_err(|e| format!("获取当前目录失败: {}", e))?
        .join("frontend").join("public").join("assets");
    
    if !assets_dir.exists() {
        std::fs::create_dir_all(&assets_dir)
            .map_err(|e| format!("创建assets目录失败: {}", e))?;
    }
    
    // 构建文件路径
    let file_path = assets_dir.join(&fileName);
    
    // 写入文件
    std::fs::write(&file_path, &fileData)
        .map_err(|e| format!("写入文件失败: {}", e))?;
    
    println!("文件保存成功: {:?}", file_path);
    Ok(format!("文件已保存到: {:?}", file_path))
}

// 更新数字人配置状态
#[tauri::command]
async fn update_digital_human_config(
    config: DigitalHumanConfig,
    state: tauri::State<'_, DigitalHumanState>
) -> Result<String, String> {
    println!("更新数字人配置状态: {:?}", config);
    
    let mut state_guard = state.lock().map_err(|e| format!("获取状态锁失败: {}", e))?;
    *state_guard = Some(config);
    
    println!("数字人配置状态已更新，API服务现在可以提供数据");
    Ok("数字人配置状态更新成功".to_string())
}

// 启动数字人配置API服务
async fn start_digital_human_api_server(state: DigitalHumanState) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("启动数字人配置API服务...");
    
    // 创建API路由
    let digital_human_state = state.clone();
    let digital_human_route = warp::path("api")
        .and(warp::path("digital-human"))
        .and(warp::get())
        .and_then(move || {
            let state = digital_human_state.clone();
            async move {
                let state_guard = state.lock().unwrap();
                match state_guard.as_ref() {
                    Some(config) => {
                        let response = DigitalHumanApiResponse {
                            digital_human: config.clone(),
                            timestamp: chrono::Utc::now().to_rfc3339(),
                            status: "loaded".to_string(),
                        };
                        Ok::<_, warp::Rejection>(warp::reply::json(&ApiResponse {
                            success: true,
                            data: Some(response),
                            message: "数字人配置获取成功".to_string(),
                        }))
                    }
                    None => {
                        Ok::<_, warp::Rejection>(warp::reply::json(&ApiResponse::<DigitalHumanApiResponse> {
                            success: false,
                            data: None,
                            message: "数字人配置未加载".to_string(),
                        }))
                    }
                }
            }
        });

    // 健康检查路由
    let health_route = warp::path("health")
        .and(warp::get())
        .map(|| warp::reply::json(&ApiResponse::<String> {
            success: true,
            data: Some("数字人API服务运行正常".to_string()),
            message: "服务正常".to_string(),
        }));

    // 根路径路由
    let root_route = warp::path::end()
        .and(warp::get())
        .map(|| warp::reply::html(r#"
<!DOCTYPE html>
<html>
<head>
    <title>数字人API服务</title>
    <meta charset="utf-8">
</head>
<body>
    <h1>数字人API服务</h1>
    <p>服务正在运行中...</p>
    <h2>可用端点：</h2>
    <ul>
        <li><a href="/api/digital-human">GET /api/digital-human</a> - 获取数字人配置</li>
        <li><a href="/health">GET /health</a> - 健康检查</li>
    </ul>
</body>
</html>
        "#));

    // 组合所有路由
    let routes = digital_human_route
        .or(health_route)
        .or(root_route)
        .with(warp::cors()
            .allow_any_origin()
            .allow_headers(vec!["content-type"])
            .allow_methods(vec!["GET", "POST", "PUT", "DELETE"]));

    // 启动服务器
    let port = 8080;
    println!("🚀 数字人API服务启动在端口: {}", port);
    println!("📡 API端点:");
    println!("  🌐 http://localhost:{}/ - 服务首页", port);
    println!("  📊 http://localhost:{}/api/digital-human - 获取数字人配置", port);
    println!("  ❤️  http://localhost:{}/health - 健康检查", port);
    println!("✅ 服务启动成功，等待请求...");
    
    warp::serve(routes)
        .run(([127, 0, 0, 1], port))
        .await;
    
    Ok(())
}

// 创建HTML桌面窗口（替代wgpu方案）
#[tauri::command]
async fn create_html_desktop_window_with_exit(
    page_config: PageConfig,
    app_handle: tauri::AppHandle
) -> Result<String, String> {
    // 获取屏幕尺寸
    let screen_width = page_config.screenwidth
        .as_ref()
        .and_then(|w| {
            match w {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        })
        .unwrap_or(1920);
    let screen_height = page_config.screenheight
        .as_ref()
        .and_then(|h| {
            match h {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        })
        .unwrap_or(1080);

    println!("创建HTML无边框桌面窗口: {}x{}", screen_width, screen_height);
    
    // ✅ 生成带双击退出功能HTML内容
    let html_content = generate_html_with_double_click_exit(&page_config)?;
    
    // ✅ 创建临时文件（复用项目现有模式）
    let mut temp_path: std::path::PathBuf = std::env::temp_dir();
    let file_name = format!("html_desktop_{}.html", chrono::Local::now().timestamp_millis());
    temp_path.push(file_name);
    std::fs::write(&temp_path, &html_content).map_err(|e| format!("写入临时HTML失败: {}", e))?;
    
    let file_url = format!("file:///{}", temp_path.to_string_lossy().replace('\\', "/"));
    
    // ✅ 创建WebView窗口
    let window = tauri::WebviewWindowBuilder::new(
        &app_handle,
        "html-desktop-window", 
        tauri::WebviewUrl::External(file_url.parse().map_err(|e| format!("无效URL: {}", e))?)
    )
    .title("桌面视图")
    .inner_size(screen_width as f64, screen_height as f64)
    .decorations(false)
    .resizable(false)
    .always_on_top(true)
    .transparent(false)
    .build()
    .map_err(|e| format!("创建桌面窗口失败: {}", e))?;

    // ✅ 监听双击退出事件
    window.listen("close-by-double-click", move |_| {
        println!("双击退出事件触发");
        if let Some(target_window) = app_handle.get_webview_window("html-desktop-window") {
            let _ = target_window.close();
        }
    });
    
    println!("✅ HTML无边框桌面窗口创建成功");
    Ok(format!("桌面窗口已创建 - 双击任意位置退出，尺寸: {}x{}", screen_width, screen_height))
}

// 关闭HTML桌面窗口命令
#[tauri::command] 
fn close_html_desktop_window(app_handle: tauri::AppHandle) -> Result<String, String> {
    if let Some(window) = app_handle.get_webview_window("html-desktop-window") {
        window.close().map_err(|e| format!("关闭窗口失败: {}", e))?;
        Ok("HTML桌面窗口已关闭".to_string())
    } else {
        Err("找不到要关闭的桌面窗口".to_string())
    }
}

// 生成带双击退出HTML内容的函数
fn generate_html_with_double_click_exit(page_config: &PageConfig) -> Result<String, String> {
    // 从PageConfig生成页面元素HTML
    let main_page_index = page_config.mainpage.unwrap_or(0) as usize;
    let page_content = if let Some(pages) = &page_config.data {
        if let Some(main_page) = pages.get(main_page_index) {
            generate_page_elements_html(main_page)?
        } else {
            "<div>没有找到主页面</div>".to_string()
        }
    } else {
        "<div>没有页面数据</div>".to_string()
    };
    
    // CSS样式部分
    let css_content = generate_page_css()?;
    
    let full_html = format!(r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>桌面视图</title>
    <style>
        body {{
            margin: 0;
            padding: 0;
            background: #000;
            font-family: Arial, sans-serif;
            cursor: pointer;
            user-select: none;
            overflow: hidden;
        }}
        
        .double-click-hint {{
            position: fixed;
            bottom: 10px;
            right: 10px; 
            color: rgba(255, 255, 255, 0.6);
            font-size: 11px;
            background: rgba(0, 0, 0, 0.3);
            padding: 4px 8px;
            border-radius: 3px;
            pointer-events: none;
        }}
        
        {}
    </style>
</head>
<body>
    <!-- 双击提示-只在前3秒显示 -->
    <div class="double-click-hint" id="hint">双击任意位置退出</div>
    
    <!-- 页面内容 -->
    {}
    
    <script>
        // ✅ 双击退出核心实现
        let hint = document.getElementById('hint');
        let isClosing = false;
        
        // 显示提示3秒后隐藏
        setTimeout(() => {{
            if (hint) hint.style.display = 'none';
        }}, 3000);
        
        // 标准双击监听  
        document.addEventListener('dblclick', function(event) {{
            if (isClosing) return;
            
            console.log('检测到双击，正在退出...');
            isClosing = true;
            if (window.__TAURI__) {{
                window.__TAURI__.event.emit('close-by-double-click');
            }} else {{
                console.log('Tauri API不可用，但双击功能已触发');
            }}
        }});
        
        // 防止右键菜单影响
        document.addEventListener('contextmenu', event => event.preventDefault());
    </script>
</body>
</html>"#, 
        css_content,
        page_content
    );
    
    Ok(full_html)
}

// 生成页面元素HTML
fn generate_page_elements_html(page: &Page) -> Result<String, String> {
    let mut html = String::new();
    
    if let Some(elements) = &page.elements {
        for element in elements {
            match element {
                ElementConfig::Text(text_config) => {
                    let x = text_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                    let y = text_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                    let width = text_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(200.0) as i32;
                    let height = text_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(30.0) as i32;
                    let text = text_config.text.clone().unwrap_or_else(|| "Text".to_string());
                    let color = text_config.text_color.clone().unwrap_or_else(|| "#ffffff".to_string());
                    let font_size = text_config.font_size.unwrap_or(16) as i32;
                    
                    html.push_str(&format!(
                        r#"<div class="page-element element-text" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; color: {}; font-size: {}px; display: flex; align-items: center; justify-content: center; text-align: center; overflow: hidden;">{}</div>"#,
                        x, y, width, height, color, font_size, text
                    ));
                },
                ElementConfig::Button(button_config) => {
                    let x = button_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                    let y = button_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                    let width = button_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                    let height = button_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(50.0) as i32;
                    let text = button_config.text.as_ref().and_then(|t| t.content.clone()).unwrap_or_else(|| "Button".to_string());
                    let color = button_config.color.clone().unwrap_or_else(|| "#409eff".to_string());
                    
                    html.push_str(&format!(
                        r#"<div class="page-element element-button" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; background-color: {}; color: white; display: flex; align-items: center; justify-content: center; text-align: center; border-radius: 4px;">{}</div>"#,
                        x, y, width, height, color, text
                    ));
                },
                ElementConfig::Image(image_config) => {
                    let x = image_config.base.position.as_ref().and_then(|p| p.x).unwrap_or(0.0) as i32;
                    let y = image_config.base.position.as_ref().and_then(|p| p.y).unwrap_or(0.0) as i32;
                    let width = image_config.base.size.as_ref().and_then(|s| s.width).unwrap_or(100.0) as i32;
                    let height = image_config.base.size.as_ref().and_then(|s| s.height).unwrap_or(100.0) as i32;
                    let image_url = image_config.image_url.clone().unwrap_or_else(|| "".to_string());
                    let resolved_url = resolve_image_url_like(&image_url);
                    
                    html.push_str(&format!(
                        r#"<div class="page-element element-image" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; background: url('{}') center/cover no-repeat; border-radius: 4px;"></div>"#,
                        x, y, width, height, resolved_url
                    ));
                },
                _ => {
                    // 其他元素类型的处理
                }
            }
        }
    }
    
    Ok(html)
}

// 生成CSS样式  
fn generate_page_css() -> Result<String, String> {
    let css = r#"
        .page-element {
            pointer-events: auto; 
        }
        .element-button {
            cursor: pointer;
            border: none;
        }
        .element-text {
            font-family: 'Microsoft YaHei', sans-serif;
        }
    "#;
    
    Ok(css.to_string())
}

fn main() {
    // 创建全局状态
    let digital_human_state: DigitalHumanState = Arc::new(Mutex::new(None));
    
    // 启动API服务
    let state_clone = digital_human_state.clone();
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Runtime::new() {
            Ok(rt) => rt,
            Err(e) => {
                eprintln!("❌ 创建Tokio运行时失败: {}", e);
                return;
            }
        };
        
        rt.block_on(async {
            println!("🔄 正在启动数字人API服务...");
            if let Err(e) = start_digital_human_api_server(state_clone).await {
                eprintln!("❌ API服务启动失败: {}", e);
            } else {
                println!("✅ API服务已停止");
            }
        });
    });

    tauri::Builder::default()
        .manage(digital_human_state)
        .invoke_handler(tauri::generate_handler![
            greet,
            save_downloaded_file,
            create_project,
            load_projects,
            save_project_config,
            open_page,
            navigate_to_page,
            handle_page_navigation,
            render_page_to_desktop,
            update_digital_human_config,
            handle_button_click,
            keep_window_on_top,
            render_page_with_wgpu,
            render_html_with_webview,
            create_html_desktop_window_with_exit,
            close_html_desktop_window,
            clear_page_config_cache_command,
            set_page_config_cache_command,
            get_page_config_cache_command,
            get_file_download_url_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}