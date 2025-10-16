# New HTML Desktop Window Implementation for Tauri
# This script will add the new functionality to main.rs

# Here are the new functions I will add after line 2943 (end of start_digital_human_api_server function)

# Function to create HTML desktop window with double-click exit
async fn create_html_desktop_window_with_exit(
    page_config: &PageConfig, 
    app_handle: tauri::AppHandle
) -> Result<String, String> {
    // 获取屏幕尺寸
    let screen_width = page_config.screenwidth.as_ref()
        .and_then(|w| {
            match w {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        }).unwrap_or(1920);
    let screen_height = page_config.screenheight.as_ref()
        .and_then(|h| {
            match h {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        }).unwrap_or(1080);

    println!("创建HTML无边框桌面窗口: {}x{}", screen_width, screen_height);
    
    // 生成带双击退出HTML内容
    let html_content = generate_html_with_double_click_exit(page_config)?;
    
    // 创建临时文件
    let mut temp_path: std::path::PathBuf = std::env::temp_dir();
    let file_name = format!("html_desktop_{}.html", chrono::Local::now().timestamp_millis());
    temp_path.push(file_name);
    std::fs::write(&temp_path, &html_content).map_err(|e| format!("写入临时HTML失败: {}", e))?;
    
    let file_url = format!("file:///{}", temp_path.to_string_lossy().replace('\\', "/"));
    
    // 创建 WebView窗口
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

    // 监听双击退出事件  
    window.listen("close-by-double-click", move |_| {
        println!("双击退出事件触发");
        if let Some(target_window) = app_handle.get_webview_window("html-desktop-window") {
            let _ = target_window.close();
        }
    });
    
    Ok(format!("桌面窗口已创建 - 双击任意位置退出，尺寸: {}x{}", screen_width, screen_height))
}
