use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
    platform::windows::EventLoopBuilderExtWindows,
};
use wgpu::util::DeviceExt;
use std::sync::{Arc, Mutex};
use serde::{Deserialize, Serialize};

// 顶点结构体
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
    tex_coords: [f32; 2],
}

impl Vertex {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 6]>() as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

// 页面元素结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageElement {
    pub element_type: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: [f32; 3],
    pub text: Option<String>,
    pub image_url: Option<String>,
}


// 纹理结构体
struct Texture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
}

// wgpu 渲染器
pub struct WgpuRenderer {
    window: Arc<Window>,
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    surface: Arc<wgpu::Surface<'static>>,
    config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    elements: Vec<PageElement>,
    screen_width: f32,
    screen_height: f32,
    depth_texture: wgpu::Texture,
    depth_texture_view: wgpu::TextureView,
    textures: std::collections::HashMap<String, Texture>, // 纹理缓存
}

impl WgpuRenderer {
    // 加载纹理
    async fn load_texture(&mut self, image_url: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.textures.contains_key(image_url) {
            return Ok(()); // 纹理已存在
        }

        println!("尝试加载纹理: {}", image_url);
        
        // 尝试从本地文件加载
        let img = if image_url.starts_with("http") {
            // 网络图片，暂时跳过
            println!("跳过网络图片: {}", image_url);
            return Ok(());
        } else if image_url.starts_with("/") || image_url.contains("\\") {
            // 本地文件路径
            println!("尝试加载绝对路径图片: {}", image_url);
            match image::open(image_url) {
                Ok(img) => {
                    println!("成功从绝对路径加载图片: {}", image_url);
                    img
                },
                Err(e) => {
                    println!("从绝对路径加载图片失败 {}: {}", image_url, e);
                    return Ok(()); // 失败时继续，不中断渲染
                }
            }
        } else {
            // 相对路径，尝试在项目目录中查找
            let project_path = format!("./assets/{}", image_url);
            println!("尝试加载相对路径图片: {}", project_path);
            match image::open(&project_path) {
                Ok(img) => {
                    println!("成功从assets目录加载图片: {}", project_path);
                    img
                },
                Err(_) => {
                    // 尝试其他可能的位置
                    let alt_path = format!("./frontend/public/{}", image_url);
                    println!("尝试加载public目录图片: {}", alt_path);
                    match image::open(&alt_path) {
                        Ok(img) => {
                            println!("成功从public目录加载图片: {}", alt_path);
                            img
                        },
                        Err(e) => {
                            println!("所有路径都加载图片失败 {}: {}", image_url, e);
                            println!("尝试过的路径: {}, {}", project_path, alt_path);
                            return Ok(()); // 失败时继续，不中断渲染
                        }
                    }
                }
            }
        };

        let rgba = img.to_rgba8();
        let dimensions = rgba.dimensions();

        let texture_size = wgpu::Extent3d {
            width: dimensions.0,
            height: dimensions.1,
            depth_or_array_layers: 1,
        };

        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            label: Some(image_url),
            view_formats: &[],
        });

        self.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * dimensions.0),
                rows_per_image: Some(dimensions.1),
            },
            texture_size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        self.textures.insert(image_url.to_string(), Texture {
            texture,
            view,
            sampler,
        });

        println!("成功加载纹理: {}", image_url);
        Ok(())
    }
    pub async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let screen_width = size.width as f32;
        let screen_height = size.height as f32;
        
        // 创建 wgpu 实例
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        
        // 创建 surface，使用 unsafe 方法处理 Arc<Window> 的生命周期
        let surface = unsafe { 
            instance.create_surface_unsafe(
                wgpu::SurfaceTargetUnsafe::from_window(&*window).unwrap()
            ).unwrap() 
        };
        
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();
        
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    label: None,
                },
                None,
            )
            .await
            .unwrap();
        
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);
        
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        
        // 创建渲染管线
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/texture_shader.wgsl").into()),
        });
        
        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });
        
        
        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, // 禁用背面剔除，确保所有三角形都渲染
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });
        
        // 创建初始顶点数据
        let vertices = Self::create_background_vertices(screen_width, screen_height);
        
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        // 创建深度纹理
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: size.width,
                height: size.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        
        let depth_texture_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        Self {
            window,
            device: Arc::new(device),
            queue: Arc::new(queue),
            surface: Arc::new(surface),
            config,
            render_pipeline,
            vertex_buffer,
            elements: vec![],
            screen_width,
            screen_height,
            depth_texture,
            depth_texture_view,
            textures: std::collections::HashMap::new(),
        }
    }
    
    
    
    // 创建背景顶点
    fn create_background_vertices(_width: f32, _height: f32) -> Vec<Vertex> {
        vec![
            // 背景矩形
            Vertex { position: [-1.0, -1.0, 0.0], color: [0.1, 0.1, 0.1], tex_coords: [0.0, 1.0] },
            Vertex { position: [1.0, -1.0, 0.0], color: [0.1, 0.1, 0.1], tex_coords: [1.0, 1.0] },
            Vertex { position: [1.0, 1.0, 0.0], color: [0.1, 0.1, 0.1], tex_coords: [1.0, 0.0] },
            Vertex { position: [-1.0, -1.0, 0.0], color: [0.1, 0.1, 0.1], tex_coords: [0.0, 1.0] },
            Vertex { position: [1.0, 1.0, 0.0], color: [0.1, 0.1, 0.1], tex_coords: [1.0, 0.0] },
            Vertex { position: [-1.0, 1.0, 0.0], color: [0.1, 0.1, 0.1], tex_coords: [0.0, 0.0] },
        ]
    }
    
    // 更新元素
    pub async fn update_elements(&mut self, elements: Vec<PageElement>) {
        // 先加载所有需要的纹理
        for element in &elements {
            if let Some(image_url) = &element.image_url {
                if let Err(e) = self.load_texture(image_url).await {
                    println!("加载纹理失败 {}: {}", image_url, e);
                }
            }
        }
        
        self.elements = elements;
        self.rebuild_vertex_buffer();
    }
    
    // 简单渲染方法，使用内部 surface
    pub fn render_simple(&mut self) -> Result<(), wgpu::SurfaceError> {
        // 克隆 Arc 来避免借用冲突
        let surface = Arc::clone(&self.surface);
        self.render_with_surface(&surface)
    }
    
    // 真正的渲染方法，使用外部 surface
    pub fn render_with_surface(&mut self, surface: &wgpu::Surface<'_>) -> Result<(), wgpu::SurfaceError> {
        let output = surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });
        
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,  // 黑色背景，让PageConfig的背景元素显示
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            
            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            
            // 计算总顶点数
            let vertex_size = std::mem::size_of::<Vertex>() as u64;
            if vertex_size > 0 {
                let total_vertices = self.vertex_buffer.size() / vertex_size;
                if total_vertices > 0 {
                    // 绘制所有顶点
                    render_pass.draw(0..total_vertices as u32, 0..1);
                }
            }
        }
        
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        
        Ok(())
    }
    
    
    // 重建顶点缓冲区
    fn rebuild_vertex_buffer(&mut self) {
        let mut vertices = Vec::new();
        
        // 先渲染背景，再渲染其他元素
        let mut background_elements = Vec::new();
        let mut other_elements = Vec::new();
        
        for element in &self.elements {
            if element.element_type == "Background" {
                background_elements.push(element);
            } else {
                other_elements.push(element);
            }
        }
        
        // 先添加背景元素
        for (i, element) in background_elements.iter().enumerate() {
            let element_vertices = self.create_element_vertices(element);
            println!("背景元素 {} 创建了 {} 个顶点: 类型={}, 位置=({}, {}), 尺寸=({}, {}), 颜色={:?}", 
                i, element_vertices.len(), element.element_type, element.x, element.y, element.width, element.height, element.color);
            vertices.extend(element_vertices);
        }
        
        // 再添加其他元素
        for (i, element) in other_elements.iter().enumerate() {
            let element_vertices = self.create_element_vertices(element);
            println!("元素 {} 创建了 {} 个顶点: 类型={}, 位置=({}, {}), 尺寸=({}, {}), 颜色={:?}", 
                i, element_vertices.len(), element.element_type, element.x, element.y, element.width, element.height, element.color);
            vertices.extend(element_vertices);
        }
        
        println!("总共创建了 {} 个顶点，背景元素: {}, 其他元素: {}", 
            vertices.len(), background_elements.len(), other_elements.len());
        
        self.vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Updated Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
    }
    
    // 为元素创建顶点
    fn create_element_vertices(&self, element: &PageElement) -> Vec<Vertex> {
        // 将屏幕坐标转换为 NDC 坐标 (-1.0 到 1.0)
        // 注意：Y 轴需要翻转，因为屏幕坐标 (0,0) 在左上角，而 NDC (0,0) 在中心
        let x1 = (element.x / self.screen_width) * 2.0 - 1.0;
        let y1 = 1.0 - (element.y / self.screen_height) * 2.0;
        let x2 = ((element.x + element.width) / self.screen_width) * 2.0 - 1.0;
        let y2 = 1.0 - ((element.y + element.height) / self.screen_height) * 2.0;
        
        // 调试输出：检查坐标转换
        println!("=== 坐标转换调试 ===");
        println!("屏幕尺寸: {}x{}", self.screen_width, self.screen_height);
        println!("元素: {} - 屏幕坐标: ({}, {}) 尺寸: {}x{}", 
            element.name, element.x, element.y, element.width, element.height);
        println!("NDC坐标: ({}, {}) 到 ({}, {})", x1, y1, x2, y2);
        
        // 为不同元素类型设置不同的 Z 坐标，确保渲染顺序
        // 背景在最后面，按钮在前面
        let z = match element.element_type.as_str() {
            "Background" => -0.5,      // 背景在最后面
            "Button" => 0.0,           // 按钮在中间
            "Text" => 0.1,             // 文本在按钮前面
            "Image" => 0.2,            // 图片在前面
            "Video" => 0.3,            // 视频在前面
            "DigitalHuman" => 0.4,     // 数字人在最前面
            "ChatPanelImage" => 0.5,   // 聊天面板在最前面
            _ => 0.0,
        };
        
        println!("元素 {} 坐标转换: 屏幕({}, {}) -> NDC({}, {}) Z={}", 
            element.name, element.x, element.y, x1, y1, z);
        println!("  矩形范围: NDC({}, {}) 到 ({}, {})", x1, y1, x2, y2);
        println!("  颜色: {:?}", element.color);
        
        // 创建两个三角形来组成矩形
        vec![
            // 第一个三角形
            Vertex { position: [x1, y1, z], color: element.color, tex_coords: [0.0, 1.0] },
            Vertex { position: [x2, y1, z], color: element.color, tex_coords: [1.0, 1.0] },
            Vertex { position: [x2, y2, z], color: element.color, tex_coords: [1.0, 0.0] },
            // 第二个三角形
            Vertex { position: [x1, y1, z], color: element.color, tex_coords: [0.0, 1.0] },
            Vertex { position: [x2, y2, z], color: element.color, tex_coords: [1.0, 0.0] },
            Vertex { position: [x1, y2, z], color: element.color, tex_coords: [0.0, 0.0] },
        ]
    }
    
    pub fn render(&mut self, surface: &wgpu::Surface<'_>) -> Result<(), wgpu::SurfaceError> {
        let output = surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });
        
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,  // 黑色背景，让PageConfig的背景元素显示
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            
            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.draw(0..self.vertex_buffer.size() as u32 / std::mem::size_of::<Vertex>() as u32, 0..1);
        }
        
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        
        Ok(())
    }
    
    pub fn window(&self) -> &Window {
        &self.window
    }
    
    pub fn surface(&self) -> &Arc<wgpu::Surface<'static>> {
        &self.surface
    }
    
    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.screen_width = new_size.width as f32;
            self.screen_height = new_size.height as f32;
            
            // 重新创建深度纹理
            self.depth_texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Depth Texture"),
                size: wgpu::Extent3d {
                    width: new_size.width,
                    height: new_size.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            
            self.depth_texture_view = self.depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
            
            // 配置将在外部处理
            self.rebuild_vertex_buffer();
        }
    }
}

// 创建 wgpu 渲染器（不创建独立事件循环）
pub async fn create_wgpu_renderer_for_tauri_window(window: winit::window::Window) -> Result<WgpuRenderer, Box<dyn std::error::Error + Send + Sync>> {
    // 将 winit::Window 转换为 Arc<Window> 用于 WgpuRenderer
    let window_arc = Arc::new(window);
    let renderer = WgpuRenderer::new(window_arc).await;
    Ok(renderer)
}

// 创建 wgpu 桌面窗口（带真实数据）- 已废弃，仅用于测试
pub async fn create_wgpu_desktop_window_with_data(page_config: crate::PageConfig) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 注意：这个函数不应该在Tauri命令中直接调用，因为会创建新的事件循环
    // 应该使用Tauri的窗口管理API
    eprintln!("警告：此函数会创建新的事件循环，可能导致与Tauri主事件循环冲突");
    
    // 创建新的 EventLoop，使用 any_thread 来允许在非主线程创建
    let event_loop = EventLoopBuilder::new()
        .with_any_thread(true)
        .build()
        .map_err(|e| format!("创建EventLoop失败: {}。请等待现有窗口完全关闭后再试。", e))?;
    
    // 从 PageConfig 中获取窗口尺寸
    let width = page_config.screenwidth
        .as_ref()
        .and_then(|w| {
            match w {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        })
        .unwrap_or(1920);
    let height = page_config.screenheight
        .as_ref()
        .and_then(|h| {
            match h {
                serde_json::Value::String(s) => s.parse::<u32>().ok(),
                serde_json::Value::Number(n) => n.as_u64().map(|u| u as u32),
                _ => None,
            }
        })
        .unwrap_or(1080);
    
    println!("使用页面配置的窗口尺寸: {}x{}", width, height);
    println!("PageConfig原始尺寸数据: screenwidth={:?}, screenheight={:?}", 
        page_config.screenwidth, page_config.screenheight);
    
    let window = Arc::new(WindowBuilder::new()
        .with_title("数字人桌面渲染")
        .with_inner_size(winit::dpi::LogicalSize::new(width, height))
        .with_decorations(false) // 无边框，符合PageConfig配置
        .with_resizable(false) // 禁止调整大小
        .with_fullscreen(Some(winit::window::Fullscreen::Borderless(None))) // 全屏显示
        .build(&event_loop)?);
    
    // 直接创建 renderer
    let mut renderer = WgpuRenderer::new(window.clone()).await;
    println!("Surface 配置完成: {}x{}", width, height);
    
    // 从真实的页面配置中解析元素
    println!("接收到的PageConfig: {:?}", page_config);
    let real_elements = parse_page_config_to_elements(&page_config);
    println!("解析到 {} 个真实元素", real_elements.len());
    for (i, element) in real_elements.iter().enumerate() {
        println!("元素 {}: {:?}", i, element);
    }
    
    // 设置屏幕尺寸到渲染器
    renderer.screen_width = width as f32;
    renderer.screen_height = height as f32;
    
    renderer.update_elements(real_elements).await;
    
    let window_clone = window.clone();
    let renderer = Arc::new(Mutex::new(renderer));
    
    // 请求初始重绘，确保窗口显示内容
    window_clone.request_redraw();
    
    println!("开始运行事件循环...");
    event_loop.run(move |event, target| {
        target.set_control_flow(ControlFlow::Wait);
        
        match event {
            Event::WindowEvent {
                ref event,
                window_id,
            } if window_id == window_clone.id() => match event {
                WindowEvent::CloseRequested => {
                    target.exit();
                }
                WindowEvent::Resized(physical_size) => {
                    if let Ok(mut renderer) = renderer.lock() {
                        renderer.resize(*physical_size);
                    }
                }
                WindowEvent::RedrawRequested => {
                    // 只在需要时渲染
                    if let Ok(mut renderer) = renderer.lock() {
                        match renderer.render_simple() {
                            Ok(_) => {
                                // 渲染成功，不需要额外操作
                            }
                            Err(wgpu::SurfaceError::OutOfMemory) => {
                                eprintln!("渲染内存不足，退出窗口");
                                target.exit();
                            }
                            Err(e) => {
                                eprintln!("渲染错误: {:?}", e);
                                // 不要因为渲染错误就退出，继续运行
                            }
                        }
                    }
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if event.state == ElementState::Pressed {
                        match event.logical_key {
                            winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) => {
                                target.exit();
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            },
            Event::AboutToWait => {
                // 不需要主动请求重绘，只在窗口事件时重绘
            }
            _ => {}
        }
    })?;
    
    Ok(())
}


// 解析页面配置为渲染元素
fn parse_page_config_to_elements(page_config: &crate::PageConfig) -> Vec<PageElement> {
    let mut elements = Vec::new();
    
    println!("开始解析PageConfig...");
    println!("PageConfig结构: {:?}", page_config);
    println!("PageConfig.data: {:?}", page_config.data);
    if let Some(pages) = &page_config.data {
        println!("找到 {} 个页面", pages.len());
        for (i, page) in pages.iter().enumerate() {
            println!("页面 {}: name={:?}, background={:?}, elements={:?}", 
                i, page.name, page.background, page.elements.as_ref().map(|e| e.len()));
        }
    } else {
        println!("警告：PageConfig.data 为 None！");
    }
    
    // 获取主页面索引
    let main_page_index = page_config.mainpage.unwrap_or(0) as usize;
    println!("主页面索引: {}", main_page_index);
    
    if let Some(pages) = &page_config.data {
        println!("找到页面数据，共 {} 页", pages.len());
        
        if let Some(main_page) = pages.get(main_page_index) {
            println!("解析主页面: {:?}", main_page.name);
            println!("主页面元素数量: {:?}", main_page.elements.as_ref().map(|e| e.len()));
            
            // 首先添加背景（无论PageConfig中是否有背景配置）
            let screen_width = page_config.screenwidth.as_ref()
                .and_then(|w| {
                    match w {
                        serde_json::Value::String(s) => s.parse::<f32>().ok(),
                        serde_json::Value::Number(n) => n.as_f64().map(|f| f as f32),
                        _ => None,
                    }
                })
                .unwrap_or(1920.0);
            let screen_height = page_config.screenheight.as_ref()
                .and_then(|h| {
                    match h {
                        serde_json::Value::String(s) => s.parse::<f32>().ok(),
                        serde_json::Value::Number(n) => n.as_f64().map(|f| f as f32),
                        _ => None,
                    }
                })
                .unwrap_or(1080.0);
            
            println!("屏幕尺寸: {}x{}", screen_width, screen_height);
            
            if let Some(background) = &main_page.background {
                if let Some(image_url) = &background.image_url {
                    println!("添加背景图片: {}", image_url);
                    elements.push(PageElement {
                        element_type: "Background".to_string(),
                        name: "背景".to_string(),
                        x: 0.0,
                        y: 0.0,
                        width: screen_width,
                        height: screen_height,
                        color: [0.3, 0.3, 0.5], // 带点蓝色的背景，表示有背景图
                        text: Some(format!("背景图: {}", image_url)),
                        image_url: Some(image_url.clone()),
                    });
                } else {
                    // 检查是否有背景颜色配置
                    let bg_color = if let Some(image_color) = &background.image_color {
                        println!("使用配置的背景颜色: {}", image_color);
                        parse_color_to_rgb(image_color)
                    } else {
                        println!("使用默认背景颜色");
                        [0.96, 0.96, 0.96] // 浅灰色 #F5F5F5
                    };
                    
                    elements.push(PageElement {
                        element_type: "Background".to_string(),
                        name: "背景".to_string(),
                        x: 0.0,
                        y: 0.0,
                        width: screen_width,
                        height: screen_height,
                        color: bg_color,
                        text: Some("纯色背景".to_string()),
                        image_url: None,
                    });
                }
            } else {
                // 如果没有背景配置，添加默认背景
                println!("PageConfig中没有背景配置，添加默认背景");
                elements.push(PageElement {
                    element_type: "Background".to_string(),
                    name: "默认背景".to_string(),
                    x: 0.0,
                    y: 0.0,
                    width: screen_width,
                    height: screen_height,
                    color: [0.4, 0.4, 0.6], // 更亮的蓝灰色背景，更容易看到
                    text: Some("默认背景".to_string()),
                    image_url: None,
                });
            }
            
            // 解析数字人配置（如果有的话）
            if let Some(digital_human) = &main_page.digital_human {
                println!("发现数字人配置: {:?}", digital_human.name);
                elements.push(PageElement {
                    element_type: "DigitalHuman".to_string(),
                    name: digital_human.name.clone().unwrap_or("数字人".to_string()),
                    x: digital_human.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                    y: digital_human.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                    width: digital_human.size.as_ref().map(|s| s.width.unwrap_or(300.0)).unwrap_or(300.0),
                    height: digital_human.size.as_ref().map(|s| s.height.unwrap_or(400.0)).unwrap_or(400.0),
                    color: [0.8, 0.8, 0.8], // 数字人默认颜色
                    text: Some(format!("数字人: {}", digital_human.model_id.as_deref().unwrap_or("未知模型"))),
                    image_url: None,
                });
                
                // 如果有聊天面板配置，也解析聊天面板
                if let Some(chat_panel) = &digital_human.chat_panel {
                    println!("发现聊天面板配置");
                    
                    // 添加聊天面板背景
                    if let Some(panel_bg) = &chat_panel.chat_panel_background_id {
                        elements.push(PageElement {
                            element_type: "ChatPanelImage".to_string(),
                            name: "聊天面板背景".to_string(),
                            x: panel_bg.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                            y: panel_bg.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                            width: panel_bg.base.size.as_ref().map(|s| s.width.unwrap_or(400.0)).unwrap_or(400.0),
                            height: panel_bg.base.size.as_ref().map(|s| s.height.unwrap_or(300.0)).unwrap_or(300.0),
                            color: parse_color_to_rgb(panel_bg.image_color.as_deref().unwrap_or("#f0f0f0")),
                            text: None,
                            image_url: panel_bg.image_url.clone(),
                        });
                    }
                    
                    // 添加发送按钮
                    if let Some(send_btn) = &chat_panel.send_button_image_id {
                        elements.push(PageElement {
                            element_type: "Button".to_string(),
                            name: "发送按钮".to_string(),
                            x: send_btn.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                            y: send_btn.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                            width: send_btn.base.size.as_ref().map(|s| s.width.unwrap_or(80.0)).unwrap_or(80.0),
                            height: send_btn.base.size.as_ref().map(|s| s.height.unwrap_or(40.0)).unwrap_or(40.0),
                            color: [0.2, 0.6, 1.0], // 发送按钮蓝色
                            text: Some("发送".to_string()),
                            image_url: send_btn.image_url.clone(),
                        });
                    }
                }
            }
            
            // 解析页面元素
            if let Some(page_elements) = &main_page.elements {
                println!("开始解析 {} 个页面元素", page_elements.len());
                for (i, element) in page_elements.iter().enumerate() {
                    println!("解析元素 {}: {:?}", i, element);
                    match element {
                        crate::ElementConfig::Button(button) => {
                            println!("解析按钮元素: name={:?}, sprite_url={:?}, color={:?}", 
                                button.base.name, button.sprite_url, button.color);
                            let color_str = button.color.as_deref().unwrap_or("#FF7F4C80");
                            println!("按钮颜色字符串: '{}'", color_str);
                            let color = parse_color_to_rgb(color_str);
                            println!("解析后的按钮颜色: {:?}", color);
                            // 修复按钮文本解析逻辑，与main.rs保持一致
                            let text = button.text.as_ref()
                                .and_then(|t| t.content.as_ref())
                                .filter(|s| !s.trim().is_empty())
                                .cloned()
                                .or_else(|| Some(format!("按钮{}", i + 1)));
                            
                            elements.push(PageElement {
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
                        crate::ElementConfig::Text(text) => {
                            elements.push(PageElement {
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
                        crate::ElementConfig::Image(image) => {
                            println!("解析图片元素: name={:?}, image_url={:?}", 
                                image.base.name, image.image_url);
                            elements.push(PageElement {
                                element_type: "Image".to_string(),
                                name: image.base.name.clone().unwrap_or("图片".to_string()),
                                x: image.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                                y: image.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                                width: image.base.size.as_ref().map(|s| s.width.unwrap_or(100.0)).unwrap_or(100.0),
                                height: image.base.size.as_ref().map(|s| s.height.unwrap_or(100.0)).unwrap_or(100.0),
                                color: parse_color_to_rgb(image.image_color.as_deref().unwrap_or("#ffffff")),
                                text: image.image_url.clone().map(|url| format!("图片: {}", url)),
                                image_url: image.image_url.clone(),
                            });
                        },
                        crate::ElementConfig::Video(video) => {
                            println!("解析视频元素: name={:?}, video_url={:?}", 
                                video.base.name, video.video_url);
                            elements.push(PageElement {
                                element_type: "Video".to_string(),
                                name: video.base.name.clone().unwrap_or("视频".to_string()),
                                x: video.base.position.as_ref().map(|p| p.x.unwrap_or(0.0)).unwrap_or(0.0),
                                y: video.base.position.as_ref().map(|p| p.y.unwrap_or(0.0)).unwrap_or(0.0),
                                width: video.base.size.as_ref().map(|s| s.width.unwrap_or(200.0)).unwrap_or(200.0),
                                height: video.base.size.as_ref().map(|s| s.height.unwrap_or(150.0)).unwrap_or(150.0),
                                color: [0.2, 0.2, 0.2], // 视频区域用深灰色表示
                                text: video.video_url.clone().map(|url| format!("视频: {}", url)),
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
        elements.push(PageElement {
            element_type: "Text".to_string(),
            name: "欢迎".to_string(),
            x: 100.0,
            y: 100.0,
            width: 400.0,
            height: 50.0,
            color: [1.0, 1.0, 1.0],
            text: Some("欢迎使用数字人系统".to_string()),
            image_url: None,
        });
        elements.push(PageElement {
            element_type: "Button".to_string(),
            name: "测试按钮".to_string(),
            x: 200.0,
            y: 200.0,
            width: 150.0,
            height: 50.0,
            color: [0.0, 0.5, 1.0],
            text: Some("测试按钮".to_string()),
            image_url: None,
        });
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
    println!("解析颜色: '{}' (长度: {})", color_str, color_str.len());
    
    // 处理8位颜色码（包含Alpha通道）
    if color_str.len() == 8 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&color_str[0..2], 16),
            u8::from_str_radix(&color_str[2..4], 16),
            u8::from_str_radix(&color_str[4..6], 16),
        ) {
            let result = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
            println!("8位颜色解析成功: RGB({}, {}, {}) -> {:?}", r, g, b, result);
            return result;
        } else {
            println!("8位颜色解析失败");
        }
    }
    // 处理6位颜色码
    else if color_str.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&color_str[0..2], 16),
            u8::from_str_radix(&color_str[2..4], 16),
            u8::from_str_radix(&color_str[4..6], 16),
        ) {
            let result = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0];
            println!("6位颜色解析成功: RGB({}, {}, {}) -> {:?}", r, g, b, result);
            return result;
        } else {
            println!("6位颜色解析失败");
        }
    }
    
    // 默认颜色（橙色，匹配PageConfig中的颜色）
    println!("使用默认橙色");
    [1.0, 0.498, 0.298]
}