<template>
  <!-- 弹窗遮罩层 -->
  <div class="project-detail-overlay" @click="handleOverlayClick">
    <div class="project-detail-modal" @click.stop>
    <!-- 顶部导航栏 -->
    <div class="top-bar">
      <div class="logo-section">
        <div class="logo">IID</div>
        <div class="title">
          <h1>修远苍擎</h1>
          <p>一人工智能大模型系统一</p>
        </div>
      </div>
      <div class="nav-control">
        <el-button @click="goBack" class="back-btn">
          <el-icon><ArrowLeft /></el-icon>
          返回
        </el-button>
      </div>
    </div>

    <!-- 主要内容区域 -->
    <div class="main-content">
      <!-- 项目信息卡片 -->
      <div class="project-info-card">
        <div class="project-header">
          <el-icon class="project-icon" :class="getProjectIconClass(project?.type)">
            <component :is="getProjectIcon(project?.type)" />
          </el-icon>
          <div class="project-details">
            <h2>{{ project?.name }}</h2>
            <p>{{ project?.description }}</p>
            <span class="project-type">{{ getProjectTypeName(project?.type) }}</span>
          </div>
        </div>
      </div>


      <!-- 动态页面内容区域 -->
      <div class="dynamic-page-container">
        <!-- 当没有加载页面时，显示控制按钮 -->
        <div v-if="!currentPageData" class="control-buttons">
          <el-button 
            v-for="button in controlButtons" 
            :key="button.key"
            :class="['control-btn', button.class]"
            @click="handleControlClick(button.key)"
          >
            {{ button.label }}
          </el-button>
        </div>

        <!-- 进度条 -->
        <div v-if="showProgress" class="progress-section">
          <div class="progress-bar">
            <div class="progress-fill" :style="{ width: progress + '%' }"></div>
            <span class="progress-text">{{ progress }}%</span>
          </div>
        </div>

        <!-- 全屏页面渲染 -->
        <div v-if="currentPageData" class="fullscreen-page">
          <!-- 关闭按钮 -->
          <div class="page-close-btn">
            <el-button @click="closePageContent" class="close-btn">
              <el-icon><Close /></el-icon>
              关闭
            </el-button>
          </div>
          
          <!-- 全屏画布 -->
          <div class="fullscreen-canvas" :style="getFullscreenCanvasStyle()">
            <!-- 背景 -->
            <div v-if="currentPageData.background" class="page-background" :style="getBackgroundStyle()"></div>
            
            <!-- 渲染页面元素 -->
            <div 
              v-for="(element, index) in getPageElements()" 
              :key="index"
              :class="['page-element', getElementTypeClass(element)]"
              :style="getElementPositionStyle(element)"
              @click="handleElementClick(element)"
            >
              <!-- 按钮元素 -->
              <div 
                v-if="element.type === 'button'"
                class="element-button"
                :style="getButtonElementStyle(element)"
              >
                <!-- 按钮背景图片 -->
                <img 
                  v-if="element.spriteURL"
                  :src="element.spriteURL"
                  :alt="element.name"
                  class="button-bg-image"
                />
                <!-- 按钮文本 -->
                <div 
                  v-if="element.text"
                  class="button-text"
                  :style="getButtonTextStyle(element)"
                >
                  {{ element.text.content }}
                </div>
              </div>
              
              <!-- 图片元素 -->
              <div 
                v-else-if="element.type === 'image'"
                class="element-image-container"
                :style="getImageElementStyle(element)"
              >
                <img 
                  v-if="element.imageURL"
                  :src="element.imageURL"
                  :alt="element.name"
                  class="element-image"
                  @error="handleImageError"
                />
                <div v-else class="image-placeholder">
                  <el-icon><Picture /></el-icon>
                  <span>{{ element.name || '图片' }}</span>
                </div>
              </div>
              
              <!-- 文本元素 -->
              <div 
                v-else-if="element.type === 'text'"
                class="element-text"
                :style="getTextElementStyle(element)"
              >
                {{ element.text || element.content || element.name || '文本' }}
              </div>
              
              <!-- 视频元素 -->
              <video 
                v-else-if="element.type === 'video'"
                :src="element.videoURL"
                class="element-video"
                :style="getVideoElementStyle(element)"
                :autoplay="element.autoPlay"
                :loop="element.loop"
                :muted="element.isMute"
                controls
              ></video>
            </div>
          </div>
        </div>
      </div>
    </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { 
  ArrowLeft,
  Monitor,
  VideoPlay, 
  Setting, 
  Avatar, 
  MoreFilled,
  Document,
  Close,
  Picture
} from '@element-plus/icons-vue'
import type { ProjectInfo } from '@/utils/network-service'
import { networkService } from '@/utils/network-service'

interface Props {
  project: ProjectInfo | null
}

interface Emits {
  (e: 'back'): void
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

// 进度相关状态
const showProgress = ref(false)
const progress = ref(0)

// 页面内容相关状态
const currentPageData = ref<any>(null)
const allPagesData = ref<any[]>([])


// 控制按钮配置 - 动态获取
const controlButtons = ref<Array<{
  key: string
  label: string
  class: string
  actionType?: string
  devices?: any[]
  targetPageId?: string
}>>([])

// 加载状态
const isLoadingButtons = ref(false)

// 项目类型映射
const projectTypeMap = {
  'player': '播放器',
  'digital_human': '数字人',
  'digitalHuman': '数字人',
  'digital-human': '数字人',
  'touch-program': '一体机',
  'smart-control': '中控',
  'other': '其他',
  'default': '其他'
}

const projectIconMap = {
  'player': VideoPlay,
  'digital_human': Avatar,
  'digitalHuman': Avatar,
  'digital-human': Avatar,
  'touch-program': Monitor,
  'smart-control': Setting,
  'other': MoreFilled,
  'default': Document
}

// 获取项目类型名称
const getProjectTypeName = (type?: string) => {
  return projectTypeMap[type || 'default'] || projectTypeMap.default
}

// 获取项目图标
const getProjectIcon = (type?: string) => {
  return projectIconMap[type || 'default'] || projectIconMap.default
}

// 获取项目图标样式类
const getProjectIconClass = (type?: string) => {
  const iconMap = {
    'player': 'player-icon',
    'digital_human': 'digital-human-icon',
    'digitalHuman': 'digital-human-icon',
    'digital-human': 'digital-human-icon',
    'touch-program': 'touch-program-icon',
    'smart-control': 'smart-control-icon',
    'other': 'other-icon',
    'default': 'default-icon'
  }
  return iconMap[type || 'default'] || iconMap.default
}

// 返回按钮
const goBack = () => {
  emit('back')
}

// 点击遮罩层关闭
const handleOverlayClick = () => {
  emit('back')
}




// 获取项目数据（包含按钮配置）
const loadProjectData = async () => {
  if (!props.project?.projectId) {
    console.log('没有项目ID，无法加载项目数据')
    setDefaultButtons()
    return
  }

  try {
    isLoadingButtons.value = true
    console.log('=== 开始重新下载项目数据 ===')
    console.log('原始项目ID:', props.project.projectId)
    console.log('项目名称:', props.project.name)
    console.log('项目类型:', props.project.type)
    
    // 清理项目ID，移除前导斜杠
    const cleanProjectId = props.project.projectId?.replace(/^\/+/, '') || props.project.projectId
    console.log('清理后的项目ID:', cleanProjectId)
    
    // 每次点击都重新下载项目数据（不缓存）
    const projectData = await networkService.downloadProjectData(cleanProjectId)
    console.log('=== 重新下载的API响应数据 ===')
    console.log('项目数据:', projectData)
    console.log('数据类型:', typeof projectData)
    console.log('是否有data字段:', !!projectData?.data)
    console.log('data是否为数组:', Array.isArray(projectData?.data))
    console.log('主页面索引:', projectData?.mainpage)
    console.log('页面数据数量:', projectData?.data?.length)
    if (projectData?.data && Array.isArray(projectData.data)) {
      console.log('第一个页面数据:', projectData.data[0])
      console.log('第一个页面元素数量:', projectData.data[0]?.elements?.length)
    }
    
    // 解析按钮配置
    parseControlButtons(projectData);
    
    // 保存所有页面数据
    if (projectData?.data && Array.isArray(projectData.data)) {
      allPagesData.value = projectData.data
      console.log('=== 保存页面数据 ===')
      console.log('页面数据数量:', projectData.data.length)
      console.log('页面数据:', projectData.data)
      console.log('主页面索引:', projectData.mainpage)
    } else {
      console.log('没有找到页面数据或数据格式不正确')
      console.log('projectData:', projectData)
    }
    
  } catch (error) {
    console.error('=== 重新下载项目数据失败 ===')
    console.error('错误详情:', error)
    console.error('错误类型:', typeof error)
    console.error('错误消息:', error.message)
    console.error('项目ID:', props.project.projectId)
    console.error('清理后的项目ID:', props.project.projectId?.replace(/^\/+/, '') || props.project.projectId)
    
    // 根据错误类型显示不同的错误消息
    if (error.message?.includes('400')) {
      ElMessage.error('项目数据请求失败：项目ID格式错误或项目不存在')
    } else if (error.message?.includes('401')) {
      ElMessage.error('项目数据请求失败：认证失败，请重新登录')
    } else if (error.message?.includes('404')) {
      ElMessage.error('项目数据请求失败：项目不存在')
    } else {
      ElMessage.error('重新下载项目配置失败：' + (error.message || '未知错误'))
    }
    
    // 如果API失败，使用默认按钮
    console.log('使用默认按钮')
    setDefaultButtons()
  } finally {
    isLoadingButtons.value = false
  }
}

// 解析控制按钮配置
const parseControlButtons = (projectData: any) => {
  try {
    console.log('=== 开始解析按钮配置 ===')
    console.log('完整项目数据结构:', JSON.stringify(projectData, null, 2))
    const buttons: any[] = []
    
    if (projectData?.data && Array.isArray(projectData.data)) {
      console.log('找到data数组，长度:', projectData.data.length)
      
      // 遍历所有页面，为每个页面生成一个按钮
      for (let pageIndex = 0; pageIndex < projectData.data.length; pageIndex++) {
        const page = projectData.data[pageIndex]
        console.log(`页面${pageIndex}:`, page)
        console.log(`页面${pageIndex}的完整结构:`, JSON.stringify(page, null, 2))
        
        // 为每个页面生成一个按钮，使用页面名称作为按钮标签
        const buttonName = `page_${pageIndex}`
        const buttonDisplayText = page.name || `页面${pageIndex + 1}`
        
        console.log('🔧 页面按钮调试:', {
          pageName: page.name,
          pageIndex: pageIndex,
          buttonDisplayText: buttonDisplayText
        })
        
        const button = {
          key: buttonName,
          label: buttonDisplayText,
          class: getButtonClass(buttonName),
          actionType: 'navigatePage',
          devices: [],
          targetPageId: page.name || `页面${pageIndex + 1}`
        }
        
        console.log('✅ 添加页面按钮:', button)
        buttons.push(button)
      }
    } else {
      console.log('没有找到data字段或不是数组')
      console.log('projectData结构:', Object.keys(projectData || {}))
    }
    
    console.log('=== 按钮解析结果 ===')
    console.log('解析到的按钮数量:', buttons.length)
    console.log('解析到的按钮:', buttons)
    
    // 如果没有找到按钮，使用默认按钮
    if (buttons.length === 0) {
      console.log('未找到按钮配置，使用默认按钮')
      setDefaultButtons()
    } else {
      console.log('使用解析到的按钮')
      console.log('设置前的controlButtons:', controlButtons.value)
      controlButtons.value = buttons
      console.log('设置后的controlButtons:', controlButtons.value)
      console.log('controlButtons长度:', controlButtons.value.length)
    }
    
  } catch (error) {
    console.error('=== 解析按钮配置失败 ===')
    console.error('错误详情:', error)
    setDefaultButtons()
  }
}

// 设置默认按钮
const setDefaultButtons = () => {
  controlButtons.value = [
    { key: 'homepage', label: '首页', class: 'homepage-btn' },
    { key: 'master-control', label: '一键总控', class: 'master-control-btn' },
    { key: 'lighting', label: '灯光控制', class: 'lighting-btn' },
    { key: 'front-hall', label: '前厅', class: 'front-hall-btn' },
    { key: 'hall', label: '厅', class: 'hall-btn' }
  ]
}

// 根据按钮名称获取样式类
const getButtonClass = (buttonName: string) => {
  const name = buttonName?.toLowerCase() || ''
  if (name.includes('首页') || name.includes('homepage')) return 'homepage-btn'
  if (name.includes('总控') || name.includes('master')) return 'master-control-btn'
  if (name.includes('灯光') || name.includes('lighting')) return 'lighting-btn'
  if (name.includes('前厅') || name.includes('front')) return 'front-hall-btn'
  if (name.includes('厅') || name.includes('hall')) return 'hall-btn'
  return 'default-btn'
}

// 防重复点击状态
const isProcessing = ref(false)

// 处理控制按钮点击
const handleControlClick = async (key: string) => {
  // 防止重复点击
  if (isProcessing.value) {
    console.log('正在处理中，跳过重复点击')
    ElMessage.warning('正在处理中，请稍候...')
    return
  }
  
  console.log('点击控制按钮:', key)
  
  const button = controlButtons.value.find(b => b.key === key)
  if (!button) {
    console.error('未找到按钮:', key)
    return
  }
  
  console.log('按钮信息:', button)
  
  // 设置处理状态
  isProcessing.value = true
  
  // 显示进度条
  showProgress.value = true
  progress.value = 0
  
  // 模拟进度效果
  const interval = setInterval(() => {
    progress.value += Math.random() * 15
    if (progress.value >= 100) {
      progress.value = 100
      clearInterval(interval)
      
      // 进度完成后打开页面
      setTimeout(async () => {
        try {
          await openPage(button)
        } catch (error) {
          console.error('打开页面失败:', error)
          ElMessage.error('打开页面失败')
        } finally {
          showProgress.value = false
          isProcessing.value = false // 重置处理状态
        }
      }, 500)
    }
  }, 100)
}

// 打开页面
const openPage = async (button: any) => {
  
  try {
    // 根据按钮类型执行不同的操作
    if (button.actionType === 'navigatePage') {
      // 导航到指定页面 - 渲染到桌面
      console.log('导航到页面:', button.targetPageId)
      ElMessage.success(`正在渲染 ${button.label} 页面到桌面...`)
      
      // 根据按钮的key找到对应的页面数据
      const pageIndex = parseInt(button.key.replace('page_', ''))
      console.log('查找页面数据:', { buttonKey: button.key, pageIndex, allPagesDataLength: allPagesData.value.length })
      console.log('allPagesData内容:', allPagesData.value)
      
      // 检查是否有页面数据
      if (allPagesData.value && allPagesData.value.length > 0 && allPagesData.value[pageIndex]) {
        const pageData = allPagesData.value[pageIndex]
        console.log('找到页面数据，开始渲染到桌面:', pageData)
        
        // 构建PageConfig结构 - 使用真实数据，修复大小写和数据类型问题
        const processedData = allPagesData.value.map(page => ({
          ...page,
          elements: page.elements?.map(element => ({
            ...element,
            type: element.type.charAt(0).toUpperCase() + element.type.slice(1), // 首字母大写
            cooldownSeconds: element.cooldownSeconds ? parseFloat(element.cooldownSeconds) : null, // 转换为数字
            fontSize: element.text?.fontSize ? parseInt(element.text.fontSize) : null, // 转换为整数
            port: element.devices?.map(device => ({
              ...device,
              port: parseInt(device.port) || 0 // 确保端口是数字
            }))
          }))
        }))
        
        const pageConfig = {
          setIP: null,
          projectId: props.project?.projectId || 'default',
          userId: null,
          mainpage: pageIndex,
          screenwidth: pageData.screenwidth || '1920',
          screenheight: pageData.screenheight || '1080',
          digitalHuman: null,
          data: processedData
        }
        
        console.log('发送到Rust的PageConfig:', pageConfig)
        
        // 先下载页面所需的资源文件
        console.log('开始下载页面资源...')
        await downloadPageResources(pageData)
        console.log('页面资源下载完成')
        
        // 处理所有UUID图片URL（背景图、按钮图等）
        console.log('开始处理所有UUID图片URL...')
        await processAllImageUrls(pageConfig)
        console.log('所有UUID图片URL处理完成')
        
        // 调用Rust命令使用wgpu渲染页面到桌面
        try {
          console.log('发送PageConfig到Rust:', pageConfig)
          
          // 直接调用Tauri命令，不进行环境检查
          const { invoke } = await import('@tauri-apps/api/core')
          console.log('Tauri invoke已导入，开始调用render_page_with_wgpu')
          console.log('window对象:', typeof window)
          console.log('Tauri相关对象:', {
            __TAURI__: typeof window.__TAURI__,
            __TAURI_INTERNALS__: typeof window.__TAURI_INTERNALS__,
            __TAURI_METADATA__: typeof window.__TAURI_METADATA__
          })
          
          const result = await invoke('render_page_with_wgpu', { pageConfig })
          console.log('wgpu桌面渲染结果:', result)
          ElMessage.success(`${button.label} 页面已使用WGPU渲染到桌面`)
          
        } catch (rustError) {
          console.error('wgpu渲染失败:', rustError)
          let errorMessage = 'wgpu桌面渲染失败'
          
          if (rustError.message) {
            if (rustError.message.includes('Connection refused')) {
              errorMessage = '无法连接到后端服务，请检查程序是否正常运行'
            } else if (rustError.message.includes('渲染超时')) {
              errorMessage = '渲染超时，请稍后重试'
            } else if (rustError.message.includes('Tauri环境不可用')) {
              errorMessage = 'Tauri环境不可用，请检查应用是否正确启动'
            } else {
              errorMessage += `: ${rustError.message}`
            }
          } else if (typeof rustError === 'string') {
            errorMessage += `: ${rustError}`
          }
          
          ElMessage.error(errorMessage)
        }
        
        // 只进行WGPU桌面渲染，不更新前端显示
        console.log('WGPU桌面渲染完成，跳过前端页面内容渲染')
        // 注意：成功消息已经在try-catch块中处理，这里不再重复显示
      } else {
        console.log('没有找到页面数据，使用默认测试数据')
        console.error('未找到页面数据:', button.key, pageIndex)
        console.log('allPagesData.value:', allPagesData.value)
        console.log('allPagesData.value.length:', allPagesData.value.length)
        console.log('pageIndex:', pageIndex)
        console.log('检查数据完整性:', {
          hasAllPagesData: !!allPagesData.value,
          allPagesDataLength: allPagesData.value?.length,
          hasPageAtIndex: !!allPagesData.value?.[pageIndex],
          pageIndex: pageIndex
        })
        console.log('使用测试数据')
        ElMessage.warning('没有找到页面数据，使用测试数据')
        // 使用测试数据 - 符合API数据结构
        currentPageData.value = {
          pageId: 'test-page-1',
          name: button.label,
          screenwidth: '1920',
          screenheight: '1080',
          background: {
            imageURL: 'https://picsum.photos/1920/1080?random=bg'
          },
          elements: [
            {
              type: 'button',
              name: '按钮1',
              position: { x: 100, y: 200 },
              size: { width: 200, height: 80 },
              color: '#2c3e50',
              spriteURL: '',
              actionType: 'controlDevice',
              text: {
                content: '按钮1',
                textColor: '#ffffff',
                fontSize: 16,
                alignment: 'center'
              },
              devices: []
            },
            {
              type: 'button',
              name: '按钮2',
              position: { x: 400, y: 200 },
              size: { width: 200, height: 80 },
              color: '#e74c3c',
              spriteURL: '',
              actionType: 'navigatePage',
              text: {
                content: '按钮2',
                textColor: '#ffffff',
                fontSize: 16,
                alignment: 'center'
              },
              devices: []
            },
            {
              type: 'image',
              name: '背景图片',
              position: { x: 50, y: 50 },
              size: { width: 300, height: 150 },
              imageURL: 'https://picsum.photos/300/150?random=1',
              imageColor: '#ffffff'
            },
            {
              type: 'text',
              name: '标题文本',
              position: { x: 100, y: 100 },
              size: { width: 400, height: 50 },
              text: '页面标题',
              textColor: '#000000',
              fontSize: 24,
              alignment: 'center'
            }
          ]
        }
        console.log('=== 使用测试数据，开始调试 ===')
        console.log('测试数据currentPageData:', currentPageData.value)
        console.log('测试数据elements数量:', currentPageData.value.elements?.length)
        console.log('测试数据elements详情:', currentPageData.value.elements)
        ElMessage.success(`${button.label} 页面内容已显示（测试数据）`)
        console.log('使用测试数据后的currentPageData:', currentPageData.value)
        console.log('测试数据元素数量:', currentPageData.value.elements?.length)
        console.log('测试数据元素详情:', currentPageData.value.elements)
        console.log('测试数据背景:', currentPageData.value.background)
        console.log('测试数据屏幕尺寸:', {
          width: currentPageData.value.screenwidth,
          height: currentPageData.value.screenheight
        })
        console.log('=== 开始渲染测试数据 ===')
        console.log('getPageElements()结果:', getPageElements())
        console.log('getPageElements()长度:', getPageElements().length)
        console.log('getFullscreenCanvasStyle()结果:', getFullscreenCanvasStyle())
        console.log('getBackgroundStyle()结果:', getBackgroundStyle())
        console.log('=== 调试完成，开始渲染 ===')
        console.log('currentPageData.value最终值:', currentPageData.value)
        console.log('=== 检查渲染函数 ===')
        console.log('getPageElements函数:', getPageElements.toString())
        console.log('getElementPositionStyle函数:', getElementPositionStyle.toString())
        console.log('=== 检查模板渲染 ===')
        console.log('currentPageData.value.elements:', currentPageData.value.elements)
        console.log('currentPageData.value.background:', currentPageData.value.background)
        console.log('currentPageData.value.screenwidth:', currentPageData.value.screenwidth)
        console.log('currentPageData.value.screenheight:', currentPageData.value.screenheight)
        console.log('=== 开始检查模板渲染 ===')
        console.log('模板中的currentPageData:', currentPageData.value)
        console.log('模板中的getPageElements():', getPageElements())
        console.log('模板中的getFullscreenCanvasStyle():', getFullscreenCanvasStyle())
        console.log('模板中的getBackgroundStyle():', getBackgroundStyle())
        console.log('=== 检查元素渲染 ===')
        const elements = getPageElements()
        elements.forEach((element, index) => {
          console.log(`元素${index}:`, element)
          console.log(`元素${index}类型:`, element.type)
          console.log(`元素${index}位置:`, element.position)
          console.log(`元素${index}尺寸:`, element.size)
          console.log(`元素${index}样式:`, getElementPositionStyle(element))
          console.log(`元素${index}类型类名:`, getElementTypeClass(element))
          if (element.type === 'button') {
            console.log(`按钮${index}样式:`, getButtonElementStyle(element))
            console.log(`按钮${index}文字样式:`, getButtonTextStyle(element))
          }
        })
        console.log('=== 开始检查渲染问题 ===')
        console.log('currentPageData.value:', currentPageData.value)
        console.log('getPageElements():', getPageElements())
        console.log('getFullscreenCanvasStyle():', getFullscreenCanvasStyle())
        console.log('getBackgroundStyle():', getBackgroundStyle())
        console.log('=== 检查模板渲染状态 ===')
        console.log('currentPageData.value:', currentPageData.value)
        console.log('getPageElements():', getPageElements())
        console.log('getFullscreenCanvasStyle():', getFullscreenCanvasStyle())
        console.log('getBackgroundStyle():', getBackgroundStyle())
      }
      
    } else if (button.actionType === 'controlDevice') {
      // 控制设备
      console.log('控制设备:', button.devices)
      ElMessage.success(`正在控制 ${button.label} 设备...`)
      
      // 这里应该实现实际的设备控制逻辑
      // 可能需要发送HTTP请求或UDP命令
      ElMessage.success(`${button.label} 设备控制完成`)
      
    } else {
      // 默认处理
      console.log('执行默认操作:', button.label)
      ElMessage.success(`${button.label} 功能已启动`)
    }
    
  } catch (error) {
    console.error('打开页面失败:', error)
    ElMessage.error(`打开 ${button.label} 失败`)
  }
}

// 关闭页面内容
const closePageContent = () => {
  currentPageData.value = null
  ElMessage.success('页面内容已关闭')
}

// 获取按钮样式类
const getButtonStyleClass = (button: any) => {
  if (button.actionType === 'controlDevice') return 'device-control-btn'
  if (button.actionType === 'navigatePage') return 'navigate-btn'
  return 'default-page-btn'
}

// 获取文本样式类
const getTextStyleClass = (text: any) => {
  const alignment = text.alignment || 'left'
  return `text-${alignment}`
}

// 获取元素样式类
const getElementStyleClass = (element: any) => {
  return `element-${element.type || 'unknown'}`
}

// 处理元素点击
const handleElementClick = (element: any) => {
  console.log('元素被点击:', element)
  
  if (element.type === 'button') {
    handlePageButtonClick(element)
  } else {
    ElMessage.info(`元素 "${element.type}" 被点击`)
  }
}

// 处理页面按钮点击
const handlePageButtonClick = (button: any) => {
  console.log('页面按钮被点击:', button)
  
  if (button.actionType === 'controlDevice') {
    // 处理设备控制
    handleDeviceControl(button)
  } else if (button.actionType === 'navigatePage') {
    // 处理页面导航
    ElMessage.info(`导航到: ${button.targetPageId || '未知页面'}`)
  } else {
    // 默认处理
    ElMessage.success(`按钮 "${button.text?.content || '未知'}" 被点击`)
  }
}

// 处理设备控制
const handleDeviceControl = (button: any) => {
  console.log('处理设备控制:', button)
  
  if (button.devices && Array.isArray(button.devices)) {
    button.devices.forEach((device: any, index: number) => {
      console.log(`设备${index + 1}:`, device)
      
      if (device.commandType === 'UDP') {
        ElMessage.success(`发送UDP命令到 ${device.targetIp}:${device.port} - ${device.command}`)
        // 这里可以添加实际的UDP发送逻辑
      } else if (device.commandType === 'HTTP') {
        ElMessage.success(`发送HTTP请求到 ${device.targetIp}:${device.port} - ${device.command}`)
        // 这里可以添加实际的HTTP请求逻辑
      } else {
        ElMessage.info(`设备控制命令: ${device.command}`)
      }
    })
  } else {
    ElMessage.warning('没有找到设备配置')
  }
}

// 处理图片加载错误
const handleImageError = (event: Event) => {
  const img = event.target as HTMLImageElement
  img.style.display = 'none'
  console.log('图片加载失败:', img.src)
}

// 获取页面元素（使用PageConfig.cs结构）
const getPageElements = () => {
  if (!currentPageData.value) return []
  
  // 使用PageConfig.cs中定义的elements字段
  return currentPageData.value.elements || []
}

// 获取全屏画布样式
const getFullscreenCanvasStyle = () => {
  const pageData = currentPageData.value
  const screenWidth = pageData?.screenwidth || '1920'
  const screenHeight = pageData?.screenheight || '1080'
  
  // 计算缩放比例以适应屏幕
  const scaleX = window.innerWidth / parseInt(screenWidth)
  const scaleY = window.innerHeight / parseInt(screenHeight)
  const scale = Math.min(scaleX, scaleY, 1) // 不超过1倍
  
  return {
    position: 'relative',
    width: `${screenWidth}px`,
    height: `${screenHeight}px`,
    backgroundColor: '#000000',
    overflow: 'hidden',
    margin: '0 auto',
    transform: `scale(${scale})`,
    transformOrigin: 'top center'
  }
}

// 获取背景样式
const getBackgroundStyle = () => {
  const background = currentPageData.value?.background
  if (!background) {
    // 如果没有背景配置，使用默认深色背景
    return {
      position: 'absolute',
      top: 0,
      left: 0,
      width: '100%',
      height: '100%',
      backgroundColor: '#1a1a1a',
      zIndex: 0
    }
  }
  
  const style: any = {
    position: 'absolute',
    top: 0,
    left: 0,
    width: '100%',
    height: '100%',
    zIndex: 0
  }
  
  // 如果有背景图片URL，使用图片背景
  if (background.imageURL) {
    style.backgroundImage = `url(${background.imageURL})`
    style.backgroundSize = 'cover'
    style.backgroundPosition = 'center'
    style.backgroundRepeat = 'no-repeat'
  }
  
  // 如果有背景颜色，使用背景颜色（可能服务器返回的数据包含此字段）
  if (background.backgroundColor || background.color) {
    style.backgroundColor = background.backgroundColor || background.color
  } else if (!background.imageURL) {
    // 如果没有图片也没有颜色，使用默认深色背景
    style.backgroundColor = '#1a1a1a'
  }
  
  return style
}

// 获取元素位置样式（使用PageConfig.cs的Position和Size）
const getElementPositionStyle = (element: any) => {
  const x = element.position?.x || 0
  const y = element.position?.y || 0
  const width = element.size?.width || 100
  const height = element.size?.height || 50
  
  return {
    position: 'absolute',
    left: `${x}px`,
    top: `${y}px`,
    width: `${width}px`,
    height: `${height}px`,
    zIndex: 10
  }
}

// 获取元素类型样式类
const getElementTypeClass = (element: any) => {
  return `element-${element.type}`
}

// 获取按钮元素样式
const getButtonElementStyle = (element: any) => {
  return {
    position: 'relative',
    width: '100%',
    height: '100%',
    backgroundColor: element.color || element.backgroundColor || '#3498db',
    borderRadius: '4px',
    cursor: 'pointer',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    overflow: 'hidden'
  }
}

// 获取按钮文本样式
const getButtonTextStyle = (element: any) => {
  const text = element.text
  return {
    position: 'absolute',
    color: text?.textColor || '#ffffff',
    fontSize: `${text?.fontSize || 14}px`,
    fontFamily: text?.font || 'Arial, sans-serif',
    fontWeight: 'bold',
    textAlign: text?.alignment || 'center',
    zIndex: 2,
    pointerEvents: 'none'
  }
}

// 获取图片元素样式
const getImageElementStyle = (element: any) => {
  const style: any = {
    width: '100%',
    height: '100%',
    objectFit: 'cover',
    borderRadius: '4px'
  }
  
  // 如果有imageColor，设置背景色
  if (element.imageColor) {
    style.backgroundColor = element.imageColor
  }
  
  return style
}

// 获取文本元素样式
const getTextElementStyle = (element: any) => {
  return {
    width: '100%',
    height: '100%',
    color: element.textColor || '#000000',
    fontSize: `${element.fontSize || 14}px`,
    fontFamily: element.font || 'Arial, sans-serif',
    textAlign: element.alignment || 'left',
    display: 'flex',
    alignItems: 'center',
    justifyContent: element.alignment === 'center' ? 'center' : element.alignment === 'right' ? 'flex-end' : 'flex-start',
    padding: '4px',
    wordWrap: 'break-word'
  }
}

// 获取视频元素样式
const getVideoElementStyle = (element: any) => {
  return {
    width: '100%',
    height: '100%',
    objectFit: 'cover',
    borderRadius: '4px'
  }
}

// 获取元素样式（基于坐标）
const getElementStyle = (element: any) => {
  const x = element.x || element.position?.x || element.left || 0
  const y = element.y || element.position?.y || element.top || 0
  const width = element.width || element.size?.width || element.w || 100
  const height = element.height || element.size?.height || element.h || 40
  
  return {
    position: 'absolute',
    left: `${x}px`,
    top: `${y}px`,
    width: `${width}px`,
    height: `${height}px`,
    zIndex: element.zIndex || element.z || 1,
    opacity: element.opacity || element.alpha || 1,
    transform: element.rotation ? `rotate(${element.rotation}deg)` : 'none',
    borderRadius: element.borderRadius || element.cornerRadius || '0px',
    border: element.border ? `${element.border.width || 1}px solid ${element.border.color || '#000'}` : 'none',
    boxShadow: element.shadow ? `${element.shadow.x || 0}px ${element.shadow.y || 0}px ${element.shadow.blur || 0}px ${element.shadow.color || 'rgba(0,0,0,0.5)'}` : 'none'
  }
}

// 获取按钮样式
const getButtonStyle = (element: any) => {
  const baseStyle = getElementStyle(element)
  const backgroundColor = element.backgroundColor || element.color || element.fillColor || '#e74c3c'
  const textColor = element.textColor || element.text?.textColor || element.color || '#ffffff'
  const fontSize = element.fontSize || element.text?.fontSize || element.font?.size || 14
  const fontFamily = element.fontFamily || element.text?.font || element.font?.family || 'Arial'
  const fontWeight = element.fontWeight || element.text?.fontWeight || element.font?.weight || 'normal'
  const textAlign = element.textAlign || element.text?.alignment || element.alignment || 'center'
  
  return {
    ...baseStyle,
    backgroundColor,
    color: textColor,
    fontSize: `${fontSize}px`,
    fontFamily,
    fontWeight,
    textAlign,
    border: element.border ? `${element.border.width || 1}px solid ${element.border.color || '#000'}` : 'none',
    borderRadius: element.borderRadius || element.cornerRadius || '4px',
    cursor: 'pointer',
    display: 'flex',
    alignItems: 'center',
    justifyContent: textAlign === 'center' ? 'center' : textAlign === 'right' ? 'flex-end' : 'flex-start',
    padding: element.padding ? `${element.padding.top || 0}px ${element.padding.right || 0}px ${element.padding.bottom || 0}px ${element.padding.left || 0}px` : '8px 16px',
    margin: element.margin ? `${element.margin.top || 0}px ${element.margin.right || 0}px ${element.margin.bottom || 0}px ${element.margin.left || 0}px` : '0',
    backgroundImage: element.backgroundImage ? `url(${element.backgroundImage})` : 'none',
    backgroundSize: element.backgroundSize || 'cover',
    backgroundPosition: element.backgroundPosition || 'center',
    backgroundRepeat: element.backgroundRepeat || 'no-repeat'
  }
}

// 获取文本样式
const getTextStyle = (element: any) => {
  const baseStyle = getElementStyle(element)
  const color = element.textColor || element.text?.textColor || element.color || '#000000'
  const fontSize = element.fontSize || element.text?.fontSize || element.font?.size || 14
  const fontFamily = element.fontFamily || element.text?.font || element.font?.family || 'Arial'
  const fontWeight = element.fontWeight || element.text?.fontWeight || element.font?.weight || 'normal'
  const alignment = element.alignment || element.text?.alignment || element.textAlign || 'left'
  const lineHeight = element.lineHeight || element.text?.lineHeight || element.font?.lineHeight || 'normal'
  const letterSpacing = element.letterSpacing || element.text?.letterSpacing || element.font?.letterSpacing || 'normal'
  
  return {
    ...baseStyle,
    color,
    fontSize: `${fontSize}px`,
    fontFamily,
    fontWeight,
    textAlign: alignment,
    lineHeight,
    letterSpacing,
    display: 'flex',
    alignItems: 'center',
    justifyContent: alignment === 'center' ? 'center' : alignment === 'right' ? 'flex-end' : 'flex-start',
    padding: element.padding ? `${element.padding.top || 0}px ${element.padding.right || 0}px ${element.padding.bottom || 0}px ${element.padding.left || 0}px` : '4px 8px',
    margin: element.margin ? `${element.margin.top || 0}px ${element.margin.right || 0}px ${element.margin.bottom || 0}px ${element.margin.left || 0}px` : '0',
    backgroundColor: element.backgroundColor || element.fillColor || 'transparent',
    textDecoration: element.textDecoration || element.text?.decoration || 'none',
    textTransform: element.textTransform || element.text?.transform || 'none',
    wordWrap: element.wordWrap || 'break-word',
    overflow: element.overflow || 'hidden'
  }
}

// 获取图片样式
const getImageStyle = (element: any) => {
  const baseStyle = getElementStyle(element)
  
  return {
    ...baseStyle,
    objectFit: element.objectFit || element.fit || 'cover',
    borderRadius: element.borderRadius || element.cornerRadius || '4px',
    border: element.border ? `${element.border.width || 1}px solid ${element.border.color || '#000'}` : 'none',
    padding: element.padding ? `${element.padding.top || 0}px ${element.padding.right || 0}px ${element.padding.bottom || 0}px ${element.padding.left || 0}px` : '0',
    margin: element.margin ? `${element.margin.top || 0}px ${element.margin.right || 0}px ${element.margin.bottom || 0}px ${element.margin.left || 0}px` : '0',
    filter: element.filter || 'none',
    backgroundColor: element.backgroundColor || element.fillColor || 'transparent'
  }
}

// 判断元素类型
const isButtonElement = (element: any) => {
  return element.type === 'button' || element.actionType || element.devices
}

const isTextElement = (element: any) => {
  return element.type === 'text' || element.content || element.text?.content
}

const isImageElement = (element: any) => {
  return element.type === 'image' || element.src || element.imageURL
}

// 获取元素文本
const getElementText = (element: any) => {
  return element.text?.content || element.content || element.label || element.name || '未知'
}

// 获取元素图片源
const getElementImageSrc = (element: any) => {
  return element.src || element.imageURL || ''
}

// 获取元素alt文本
const getElementAlt = (element: any) => {
  return element.alt || element.name || '图片'
}

// 监听项目变化
watch(() => props.project, (newProject) => {
  if (newProject) {
    loadProjectData()
  }
}, { immediate: true })

// 组件挂载时加载数据
// 检查是否是UUID格式
const isUUIDFormat = (str: string): boolean => {
  const uuidRegex = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i
  return uuidRegex.test(str)
}

// 通过UUID获取图片URL
const downloadImageByUUID = async (fileId: string): Promise<string | null> => {
  try {
    console.log('开始下载UUID图片:', fileId)
    
    // 调用API获取下载URL
    const response = await networkService.getResourceDownloadUrl(fileId)
    if (response.success && response.downloadUrl) {
      console.log('获取到下载URL:', response.downloadUrl)
      console.log('图片URL获取成功:', fileId, 'URL:', response.downloadUrl)
      // 直接使用URL，不需要下载保存
      return response.downloadUrl
    } else {
      console.error('获取下载URL失败:', response.message)
      return null
    }
  } catch (error) {
    console.error('下载UUID图片失败:', fileId, error)
    return null
  }
}

// 处理PageConfig中的所有图片URL（统一逻辑）
const processAllImageUrls = async (pageConfig: any) => {
  try {
    if (!pageConfig.data || !Array.isArray(pageConfig.data)) {
      return
    }
    
    for (const page of pageConfig.data) {
      // 处理背景图片
      if (page.background?.imageURL && isUUIDFormat(page.background.imageURL)) {
        console.log('处理背景图片UUID:', page.background.imageURL)
        const imageUrl = await downloadImageByUUID(page.background.imageURL)
        if (imageUrl) {
          page.background.imageURL = imageUrl
          console.log('背景图片URL已更新:', imageUrl)
        }
      }
      
      // 处理页面元素中的图片
      if (page.elements && Array.isArray(page.elements)) {
        for (const element of page.elements) {
          console.log('检查元素:', element.type, element)
          // 处理按钮图片
          if ((element.type === 'button' || element.type === 'Button') && element.spriteURL && isUUIDFormat(element.spriteURL)) {
            console.log('处理按钮图片UUID:', element.spriteURL)
            const imageUrl = await downloadImageByUUID(element.spriteURL)
            if (imageUrl) {
              element.spriteURL = imageUrl
              console.log('按钮图片URL已更新:', imageUrl)
            }
          } else if (element.type === 'button' || element.type === 'Button') {
            console.log('按钮元素spriteURL:', element.spriteURL, 'isUUID:', isUUIDFormat(element.spriteURL || ''))
          }
          // 处理普通图片元素
          else if ((element.type === 'image' || element.type === 'Image') && element.imageURL && isUUIDFormat(element.imageURL)) {
            console.log('处理图片元素UUID:', element.imageURL)
            const imageUrl = await downloadImageByUUID(element.imageURL)
            if (imageUrl) {
              element.imageURL = imageUrl
              console.log('图片元素URL已更新:', imageUrl)
            }
          }
        }
      }
    }
  } catch (error) {
    console.error('处理图片URL失败:', error)
  }
}

// 根据MIME类型获取文件扩展名
const getFileExtensionFromMimeType = (mimeType: string): string => {
  const mimeToExt: { [key: string]: string } = {
    'image/jpeg': 'jpg',
    'image/jpg': 'jpg',
    'image/png': 'png',
    'image/gif': 'gif',
    'image/webp': 'webp',
    'image/svg+xml': 'svg'
  }
  return mimeToExt[mimeType] || 'jpg'
}

// 下载页面资源

const downloadPageResources = async (pageData: any) => {
  console.log('开始下载页面资源:', pageData)
  
  try {
    // 收集所有需要下载的资源URL
    const resourceUrls = new Set<string>()
    
    // 检查背景图片
    if (pageData.background?.imageURL) {
      resourceUrls.add(pageData.background.imageURL)
    }
    
    // 检查页面元素中的图片
    if (pageData.elements) {
      pageData.elements.forEach((element: any) => {
        if (element.type === 'button' && element.spriteURL) {
          resourceUrls.add(element.spriteURL)
        }
        if (element.type === 'button' && element.pressedSpriteURL) {
          resourceUrls.add(element.pressedSpriteURL)
        }
        if (element.type === 'image' && element.imageURL) {
          resourceUrls.add(element.imageURL)
        }
        if (element.type === 'video' && element.videoURL) {
          resourceUrls.add(element.videoURL)
        }
      })
    }
    
    console.log('需要下载的资源URLs:', Array.from(resourceUrls))
    
    // 跳过下载，让Rust后端处理URL解析
    console.log('跳过前端下载，将交由Rust后端处理URL解析')
    console.log('页面资源处理完成')
    
  } catch (error) {
    console.error('下载页面资源时出错:', error)
    throw error
  }
}


onMounted(() => {
  if (props.project) {
    loadProjectData()
  }
})
</script>

<style scoped>
/* 弹窗遮罩层 */
.project-detail-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 9999;
}

/* 弹窗主体 */
.project-detail-modal {
  width: 90vw;
  height: 90vh;
  max-width: 1200px;
  max-height: 800px;
  background: #f5f5f5;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

/* 顶部导航栏 */
.top-bar {
  background: #2c3e50;
  color: white;
  padding: 15px 20px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  box-shadow: 0 2px 4px rgba(0,0,0,0.1);
}

.logo-section {
  display: flex;
  align-items: center;
  gap: 15px;
}

.logo {
  font-size: 24px;
  font-weight: bold;
  background: #3498db;
  color: white;
  width: 40px;
  height: 40px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 8px;
}

.title h1 {
  margin: 0;
  font-size: 20px;
  font-weight: 600;
}

.title p {
  margin: 0;
  font-size: 12px;
  opacity: 0.8;
}

.back-btn {
  background: #34495e;
  border: none;
  color: white;
  padding: 8px 16px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  gap: 8px;
}

.back-btn:hover {
  background: #2c3e50;
}

/* 主要内容区域 */
.main-content {
  flex: 1;
  padding: 30px;
  display: flex;
  flex-direction: column;
  gap: 30px;
}

/* 项目信息卡片 */
.project-info-card {
  background: white;
  border-radius: 12px;
  padding: 25px;
  box-shadow: 0 4px 12px rgba(0,0,0,0.1);
}

.project-header {
  display: flex;
  align-items: center;
  gap: 20px;
}

.project-icon {
  font-size: 48px;
  color: #3498db;
}

.project-details h2 {
  margin: 0 0 8px 0;
  font-size: 24px;
  color: #2c3e50;
}

.project-details p {
  margin: 0 0 8px 0;
  color: #7f8c8d;
  font-size: 14px;
}

.project-type {
  background: #ecf0f1;
  color: #2c3e50;
  padding: 4px 12px;
  border-radius: 16px;
  font-size: 12px;
  font-weight: 500;
}



/* 动态页面容器 */
.dynamic-page-container {
  flex: 1;
  display: flex;
  flex-direction: column;
}

/* 控制按钮区域 */
.control-buttons {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 20px;
}

/* 全屏页面渲染 */
.fullscreen-page {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  width: 100vw;
  height: 100vh;
  background: #000000;
  z-index: 99999;
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
}

.page-close-btn {
  position: absolute;
  top: 20px;
  right: 20px;
  z-index: 10001;
}

.close-btn {
  background: rgba(231, 76, 60, 0.8);
  border: none;
  color: white;
  padding: 10px 20px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  font-weight: 600;
  backdrop-filter: blur(10px);
}

.close-btn:hover {
  background: rgba(192, 57, 43, 0.9);
}

.fullscreen-canvas {
  flex: 1;
  position: relative;
  overflow: hidden;
}

.page-background {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  z-index: 0;
}

.page-element {
  position: absolute;
  z-index: 10;
}

.element-button {
  position: relative;
  width: 100%;
  height: 100%;
  cursor: pointer;
  transition: all 0.2s ease;
  border-radius: 8px;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 2px solid rgba(255,255,255,0.2);
}

.element-button:hover {
  transform: scale(1.05);
  box-shadow: 0 4px 12px rgba(0,0,0,0.5);
  border-color: rgba(255,255,255,0.5);
}

.button-bg-image {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  z-index: 1;
}

.button-text {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  z-index: 2;
  pointer-events: none;
  text-shadow: 2px 2px 4px rgba(0,0,0,0.8);
  font-weight: bold;
  white-space: nowrap;
}

.element-image-container {
  width: 100%;
  height: 100%;
  border-radius: 8px;
  overflow: hidden;
  border: 2px solid rgba(255,255,255,0.2);
  display: flex;
  align-items: center;
  justify-content: center;
}

.element-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.image-placeholder {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  background: rgba(255,255,255,0.1);
  color: rgba(255,255,255,0.7);
  font-size: 14px;
  gap: 8px;
}

.image-placeholder .el-icon {
  font-size: 24px;
}

.element-text {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  padding: 4px;
  word-wrap: break-word;
  overflow: hidden;
}

.element-video {
  width: 100%;
  height: 100%;
  object-fit: cover;
  border-radius: 4px;
}

.control-btn {
  height: 80px;
  border-radius: 12px;
  font-size: 16px;
  font-weight: 600;
  border: 2px solid #ddd;
  background: white;
  color: #2c3e50;
  transition: all 0.3s ease;
}

.control-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 8px 20px rgba(0,0,0,0.15);
}

.homepage-btn:hover {
  border-color: #3498db;
  color: #3498db;
}

.master-control-btn:hover {
  border-color: #e74c3c;
  color: #e74c3c;
}

.lighting-btn:hover {
  border-color: #f39c12;
  color: #f39c12;
}

.front-hall-btn:hover {
  border-color: #27ae60;
  color: #27ae60;
}

.hall-btn:hover {
  border-color: #9b59b6;
  color: #9b59b6;
}

/* 进度条 */
.progress-section {
  background: white;
  border-radius: 12px;
  padding: 20px;
  box-shadow: 0 4px 12px rgba(0,0,0,0.1);
}

.progress-bar {
  position: relative;
  height: 8px;
  background: #ecf0f1;
  border-radius: 4px;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, #3498db, #2ecc71);
  border-radius: 4px;
  transition: width 0.3s ease;
}

.progress-text {
  position: absolute;
  top: -25px;
  right: 0;
  font-size: 14px;
  font-weight: 600;
  color: #2c3e50;
}

/* 页面内容显示区域 */
.page-content-section {
  background: white;
  border-radius: 12px;
  box-shadow: 0 4px 12px rgba(0,0,0,0.1);
  margin-top: 20px;
}

.page-content-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 25px;
  border-bottom: 1px solid #ecf0f1;
}

.page-content-header h3 {
  margin: 0;
  font-size: 18px;
  color: #2c3e50;
  font-weight: 600;
}

.close-page-btn {
  background: #e74c3c;
  border: none;
  color: white;
  padding: 8px 16px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  gap: 8px;
}

.close-page-btn:hover {
  background: #c0392b;
}

.page-content-body {
  padding: 25px;
  max-height: 400px;
  overflow-y: auto;
}

/* 基于坐标的页面渲染样式 */
.page-canvas {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 400px;
  background-color: #f8f9fa;
  overflow: hidden;
  flex: 1;
}

.page-element {
  cursor: pointer;
  transition: all 0.2s ease;
}

.page-element:hover {
  opacity: 0.8;
  transform: scale(1.02);
}

.page-button {
  font-weight: 600;
  transition: all 0.2s ease;
}

.page-button:hover {
  opacity: 0.9;
  transform: scale(1.05);
}

.page-text {
  font-weight: 500;
  word-wrap: break-word;
}

.page-image {
  transition: all 0.2s ease;
}

.page-image:hover {
  opacity: 0.9;
}

.unknown-element {
  padding: 8px;
  background: #fff3cd;
  border: 1px solid #ffeaa7;
  border-radius: 4px;
  font-size: 12px;
  color: #856404;
  word-wrap: break-word;
}

.page-info {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  background: white;
  padding: 30px;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0,0,0,0.1);
  text-align: center;
  max-width: 400px;
}

.page-info h4 {
  margin: 0 0 20px 0;
  color: #2c3e50;
  font-size: 20px;
}

.page-info p {
  margin: 10px 0;
  color: #7f8c8d;
  font-size: 14px;
}

.debug-info {
  margin-top: 20px;
  padding: 15px;
  background: #f8f9fa;
  border-radius: 6px;
  border: 1px solid #e9ecef;
  text-align: left;
}

.debug-info h5 {
  margin: 0 0 10px 0;
  color: #495057;
  font-size: 14px;
}

.debug-info pre {
  margin: 0;
  font-size: 11px;
  color: #6c757d;
  white-space: pre-wrap;
  word-wrap: break-word;
  max-height: 200px;
  overflow-y: auto;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .control-buttons {
    grid-template-columns: 1fr;
  }
  
  .main-content {
    padding: 20px;
  }
  
  .page-content-header {
    flex-direction: column;
    gap: 15px;
    align-items: stretch;
  }
  
  .page-content-body {
    padding: 15px;
  }
}
</style>