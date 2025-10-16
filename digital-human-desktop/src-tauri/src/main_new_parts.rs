// 新功能：HTML桌面窗口+双击退出

// 1. 新增的HTML桌面窗口函数（在 start_digital_human_api_server 函数之后，main 函数之前）

// 创建HTML桌面窗口（替代wgpu方案）
#[tauri::command]
async fn create_html_desktop_window_with_exit(
    page_config: &PageConfig,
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
    let html_content = generate_html_with_double_click_exit(page_config)?;
    
    // ✅ 创建临时文件（复用项目现有模式）
    let mut temp_path: std::path::PathBuf = std::env::temp_dir();
    let file_name = format!("html_desktop_{}.html", chrono::Local::now().timestamp_millis());
    temp_path.push(file_name);
    std::fs::write(&temp_path, &html_content).map_err(|e| format!("写入临时HTML失败: {}", e))?;
    
    // file:// URL 生成
    let file_url = format!("file:///{}", temp_path.to_string_lossy().replace('\\', "/"));
    println!("HTML桌面页面加载URL: {}", file_url);
    
    // ✅ 创建WebView窗口
    let window = tauri::WebviewWindowBuilder::new(
        &app_handle,
        "html-desktop-window",  // 唯一 window_label，避免冲突
        tauri::WebviewUrl::External(file_url.parse().map_err(|e| format!("无效URL: {}", e))?)
    )
    .title("桌面视图")
    .inner_size(screen_width as f64, screen_height as f64)
    .decorations(false)    // 无边框
    .resizable(false)      // 禁止调整 
    .always_on_top(true)   // 置顶
    .transparent(false)    // 非透明
    .build()
    .map_err(|e| format!("创建桌面窗口失败: {}", e))?;

    // ✅ 监听双击退出事件
    let window_clone = window.clone();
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
        
        // 快速双击监听（兼容性）
        let clickCount = 0;
        let clickTimer: number;
        const clickDelay = 400;
        
        document.addEventListener('click', function(event) {{
            if (isClosing) return;
            
            clickCount++;
            if (clickCount == 1) {{
                clickTimer = setTimeout(() => {{
                    clickCount = 0; 
                }}, clickDelay);
            }} else if (clickCount == 2) {{
                // 双击或连续两次快速点击
                clearTimeout(clickTimer);
                clickCount = 0;
                isClosing = true;
                console.log('快速双击检测到，正在退出...');
                if (window.__TAURI__) {{
                    window.__TAURI__.event.emit('close-by-double-click');
                }}
            }}
        }});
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
                    
                    html.push_str(&format!(
                        r#"<div class="page-element element-image" style="position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; background: url('{}') center/cover no-repeat; border-radius: 4px;"></div>"#,
                        x, y, width, height, image_url
                    ));
                },
                _ => {} // 其他元素类型的处理可以扩展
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
