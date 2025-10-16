<template>
  <div class="project-dashboard">
    <!-- 当前选中项目信息 -->
    <div v-if="currentProject" class="current-project-header">
      <div class="current-project-info">
        <el-icon :size="24">
          <component :is="getProjectIcon(currentProject.type)"></component>
        </el-icon>
        <div class="project-details">
          <h3>{{ currentProject.name }}</h3>
          <p>{{ currentProject.description }}</p>
          <span class="project-type">{{ getProjectTypeName(currentProject.type) }}</span>
        </div>
      </div>
    </div>

    <!-- 搜索栏 -->
    <div class="search-section">
      <el-input
        v-model="searchQuery"
        placeholder="请输入工程名..."
        prefix-icon="Search"
        clearable
        @input="handleSearch"
        class="search-input"
      ></el-input>
    </div>

    <!-- 分类筛选 -->
    <div class="filter-section">
      <el-button
        v-for="category in categories"
        :key="category.value"
        :type="selectedCategory === category.value ? 'primary' : 'default'"
        :class="{ 'category-active': selectedCategory === category.value }"
        @click="selectCategory(category.value)"
        class="category-btn"
      >
        {{ category.label }}
      </el-button>
    </div>

    <!-- 项目卡片展示 -->
    <div class="projects-grid">
      <div
        v-for="project in filteredProjects"
        :key="project.id"
        class="project-card"
        :data-type="project.type"
        @click="openProjectDetail(project)"
        @dblclick="openProjectDetail(project)"
      >
        <div class="card-header">
          <el-icon class="project-icon" :class="getProjectIconClass(project.type)">
            <component :is="getProjectIcon(project.type)"></component>
          </el-icon>
          <div class="project-title">
            {{ project.type === 'player' ? project.description : project.name }}
          </div>
        </div>
        
        <div class="card-body">
          <div class="project-type">{{ getProjectTypeLabel(project.type) }}</div>
          <div v-if="project.type !== 'player'" class="project-description">{{ project.description }}</div>
        </div>
        
        <div class="card-footer">
          <span class="project-time">{{ formatTime(project.createdAt) }}</span>
        </div>
      </div>
    </div>

    <!-- 进度条 -->
    <div v-if="showProgress" class="progress-overlay">
      <div class="progress-container">
        <div class="progress-bar">
          <div class="progress-fill" :style="{ width: progress + '%' }"></div>
          <span class="progress-text">{{ progress }}%</span>
        </div>
        <p class="progress-message">正在打开项目...</p>
      </div>
    </div>
    
    <!-- 数字人渲染层已移除，现在使用桌面WebView窗口 -->
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { 
  Search, 
  DocumentRemove, 
  VideoPlay, 
  Setting, 
  Avatar, 
  Monitor, 
  MoreFilled,
  Document
} from '@element-plus/icons-vue'
import type { ProjectInfo } from '@/utils/network-service'
import { networkService } from '@/utils/network-service'
import { resolveModelUrl } from '@/utils/model-resolver'

interface Props {
  projects: ProjectInfo[]
  isLoading: boolean
  currentProject?: ProjectInfo | null
}

interface Emits {
  (e: 'project-selected', project: ProjectInfo): void
  (e: 'project-detail', project: ProjectInfo): void
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

// 搜索和筛选状态
const searchQuery = ref('')
const selectedCategory = ref('all')

// 进度相关状态
const showProgress = ref(false)
const progress = ref(0)

    // 数字人渲染（已移除，现在只使用桌面WebView窗口）


// 项目分类定义 - 基于实际API返回的类型
const categories = [
  { label: '全部', value: 'all' },
  { label: '播放器', value: 'player' },
  { label: '中控', value: 'smart-control' },
  { label: '数字人', value: 'digitalHuman' },
  { label: '一体机', value: 'touch-program' },
  { label: '其他', value: 'other' }
]

// 项目类型映射 - 基于实际API返回的类型
const projectTypeMap = {
  // 英文类型
  'player': '播放器',
  'digital_human': '数字人',
  'digitalHuman': '数字人',
  'digital-human': '数字人',
  'touch-program': '一体机', // 触摸程序对应一体机
  'smart-control': '中控', // 智能控制对应中控
  'other': '其他',
  
  // 中文类型
  '播放器': '播放器',
  '中控': '中控',
  '数字人': '数字人',
  '一体机': '一体机',
  '其他': '其他',
  
  // 数字类型（如果API返回数字）
  '1': '播放器',
  '2': '中控',
  '3': '数字人',
  '4': '一体机',
  '5': '其他',
  
  // 默认值
  'default': '其他'
}

// 项目图标映射 - 基于实际API返回的类型
const projectIconMap = {
  // 英文类型
  'player': VideoPlay,
  'digital_human': Avatar,
  'digitalHuman': Avatar,
  'digital-human': Avatar,
  'touch-program': Monitor, // 一体机使用显示器图标
  'smart-control': Setting, // 中控使用设置图标
  'other': MoreFilled,
  
  // 中文类型
  '播放器': VideoPlay,
  '中控': Setting,
  '数字人': Avatar,
  '一体机': Monitor,
  '其他': MoreFilled,
  
  // 数字类型
  '1': VideoPlay,
  '2': Setting,
  '3': Avatar,
  '4': Monitor,
  '5': MoreFilled,
  
  // 默认值
  'default': Document
}

// 计算过滤后的项目列表
const filteredProjects = computed(() => {
  let projects = props.projects
  console.log('筛选前项目数量:', projects.length)
  console.log('当前筛选条件:', { searchQuery: searchQuery.value, selectedCategory: selectedCategory.value })

  // 按搜索关键词过滤
  if (searchQuery.value.trim()) {
    const query = searchQuery.value.toLowerCase()
    projects = projects.filter(project => 
      project.name.toLowerCase().includes(query) ||
      project.description.toLowerCase().includes(query)
    )
    console.log('搜索过滤后项目数量:', projects.length)
  }

  // 按分类过滤
  if (selectedCategory.value !== 'all') {
    console.log('按分类过滤，筛选类型:', selectedCategory.value)
    projects = projects.filter(project => {
      console.log(`项目 "${project.name}" 的type: ${project.type}, 是否匹配: ${project.type === selectedCategory.value}`)
      return project.type === selectedCategory.value
    })
    console.log('分类过滤后项目数量:', projects.length)
  }

  console.log('最终筛选结果:', projects)
  return projects
})

// 搜索处理
const handleSearch = () => {
  // 搜索逻辑已在 computed 中处理
}

// 选择分类
const selectCategory = (category: string) => {
  console.log('=== 选择分类 ===')
  console.log('选择的分类:', category)
  console.log('当前项目数量:', props.projects.length)
  console.log('当前选中的工程:', props.currentProject)
  
  // 打印所有项目的类型信息
  console.log('所有项目的类型信息:')
  props.projects.forEach((project, index) => {
    console.log(`项目${index}: ${project.name}, type: ${project.type}`)
  })
  
  selectedCategory.value = category
  console.log('分类选择完成')
}

// 选择项目
const selectProject = (project: ProjectInfo) => {
  console.log('=== 选择项目 ===')
  console.log('选择的项目:', project.name)
  console.log('当前筛选状态:', selectedCategory.value)
  console.log('筛选状态保持不变')
  emit('project-selected', project)
}

// 打开项目详情（点击/双击）
const openProjectDetail = async (project: ProjectInfo) => {
  console.log('点击项目:', project.name, '类型:', project.type)
  
  // 检查是否是数字人工程
  if (['digitalHuman','digital_human','digital-human','数字人'].includes(project.type as any)) {
    console.log('=== 检测到数字人工程，启动专用流程（组件渲染）===')
    await handleDigitalHumanFlow(project)
    return
  }

  // 检查是否是播放器工程
  if (['player','播放器'].includes(project.type as any)) {
    console.log('=== 检测到播放器工程，启动专用流程（视频播放）===')
    await handlePlayerFlow(project)
    return
  }
  
  // 其他工程类型显示进度条并打开详情页面
  console.log('双击打开项目详情:', project)
  
  // 显示进度条
  showProgress.value = true
  progress.value = 0
  
  // 模拟进度效果
  const interval = setInterval(() => {
    progress.value += Math.random() * 15
    if (progress.value >= 100) {
      progress.value = 100
      clearInterval(interval)
      
      // 进度完成后触发事件
      setTimeout(() => {
        emit('project-detail', project)
        showProgress.value = false
        progress.value = 0
      }, 500)
    }
  }, 100)
}

// 获取项目类型标签
const getProjectTypeLabel = (type: string) => {
  console.log('项目类型映射 - 输入type:', type, '映射结果:', projectTypeMap[type] || projectTypeMap.default)
  return projectTypeMap[type] || projectTypeMap.default
}

// 获取项目类型名称（用于当前项目显示）
const getProjectTypeName = (type: string) => {
  console.log('项目类型名称 - 输入type:', type, '映射结果:', projectTypeMap[type] || projectTypeMap.default)
  return projectTypeMap[type] || projectTypeMap.default
}

// 获取项目图标
const getProjectIcon = (type: string) => {
  return projectIconMap[type] || projectIconMap.default
}

// 获取项目图标样式类
const getProjectIconClass = (type: string) => {
  return `icon-${type}`
}

// 获取分类标签
const getCategoryLabel = (category: string) => {
  const cat = categories.find(c => c.value === category)
  return cat ? cat.label : '未知'
}

// 格式化时间
const formatTime = (timeString: string) => {
  try {
    return new Date(timeString).toLocaleString('zh-CN')
  } catch {
    return timeString
  }
}


// 监听项目变化，只重置搜索状态，保持筛选状态
watch(() => props.projects, () => {
  searchQuery.value = ''
  // 不重置 selectedCategory，保持用户的筛选选择
})

// 数字人工程专用流程处理
const handleDigitalHumanFlow = async (project: ProjectInfo) => {
  console.log('=== 开始数字人工程流程（组件渲染）===')
  console.log('项目信息:', project)
  
  try {
    // 0. 显示进度条
    showProgress.value = true
    progress.value = 0

    // 1. 后台获取项目数据（PageConfig格式）
    console.log('步骤1: 正在后台获取项目数据...')
    console.log('请求项目ID:', project.id)
    console.log('请求项目名称:', project.name)
    console.log('请求项目类型:', project.type)
    
    let projectData = null
    try {
      console.log('调用networkService.downloadProjectData...')
      console.log('项目信息:', {
        id: project.id,
        projectId: project.projectId,
        name: project.name,
        type: project.type
      })
      
      // 尝试使用projectId而不是id
      const projectIdToUse = project.projectId || project.id
      console.log('使用的项目ID:', projectIdToUse)
      
      const fetchPromise = networkService.downloadProjectData(projectIdToUse)
      const timeoutPromise = new Promise((_, reject) => setTimeout(() => reject(new Error('获取PageConfig超时')), 8000))
      projectData = await Promise.race([fetchPromise, timeoutPromise])
      console.log('✅ 成功获取项目数据:', projectData)
      console.log('项目数据类型:', typeof projectData)
      // 避免输出超大JSON导致卡顿
      
      // 检查数字人配置
      if (projectData && projectData.digitalHuman) {
        console.log('✅ 找到数字人配置:', projectData.digitalHuman)
      } else {
        console.log('⚠️ 项目数据中没有数字人配置')
      }
      
      // 检查页面数据
      if (projectData && projectData.data) {
        console.log('✅ 找到页面数据，页面数量:', projectData.data.length)
      } else {
        console.log('⚠️ 项目数据中没有页面数据')
      }
      
    } catch (error) {
      console.error('❌ 从服务器获取项目数据失败:', (error as any)?.message || error)
      console.error('错误详情:', error)
      
      // 已使用默认配置渲染，这里保持现状
      console.log('保持默认配置渲染')
    }
    
    // 2. 准备页面配置数据
    console.log('步骤2: 准备页面配置数据')
    
    // 导入Tauri API
    const { invoke } = await import('@tauri-apps/api/core')
    
    // 准备页面配置数据
    const pageConfigData = projectData || getDefaultPageConfig(project)

    // 数字人模型现在使用本地Unity WebGL包，不需要API调用
    console.log('数字人模型将使用本地Unity WebGL包加载')

    // 预处理所有图片URL（新增）
    try {
      console.log('开始预处理图片URL...')
      await preprocessImageUrls(pageConfigData)
      console.log('图片URL预处理完成')
    } catch (e) {
      console.warn('图片URL预处理失败，继续使用原始URL:', e)
    }

    console.log('发送PageConfig到Rust:', pageConfigData)
    
    // 调用Rust函数创建WebView窗口
    const result = await invoke('render_page_with_wgpu', { pageConfig: pageConfigData })
    console.log('桌面WebView窗口创建结果:', result)
    ElMessage.success(`${project.name} 数字人桌面窗口已创建`)
    
    console.log('=== 数字人工程流程完成（桌面窗口）===')
    
  } catch (error) {
    console.error('数字人工程流程失败:', error)
    ElMessage.error(`数字人工程启动失败: ${(error as any)?.message || error}`)
  } finally {
    // 确保进度关闭
    showProgress.value = false
    progress.value = 0
  }
}

// 处理播放器工程流程
const handlePlayerFlow = async (project: ProjectInfo) => {
  console.log('=== 开始播放器工程流程（视频播放）===')
  console.log('项目信息:', project)
  
  try {
    // 0. 显示进度条
    showProgress.value = true
    progress.value = 0

    // 1. 后台获取项目数据（PageConfig格式）
    console.log('步骤1: 正在后台获取项目数据...')
    console.log('请求项目ID:', project.id)
    console.log('请求项目名称:', project.name)
    console.log('请求项目类型:', project.type)
    
    let projectData = null
    try {
      console.log('调用networkService.downloadProjectData...')
      console.log('项目信息:', {
        id: project.id,
        projectId: project.projectId,
        name: project.name,
        type: project.type
      })
      
      // 尝试使用projectId而不是id
      const projectIdToUse = project.projectId || project.id
      console.log('使用的项目ID:', projectIdToUse)
      
      const fetchPromise = networkService.downloadProjectData(projectIdToUse)
      const timeoutPromise = new Promise((_, reject) => setTimeout(() => reject(new Error('获取PageConfig超时')), 8000))
      projectData = await Promise.race([fetchPromise, timeoutPromise])
      console.log('✅ 成功获取项目数据:', projectData)
      console.log('项目数据类型:', typeof projectData)
      
      // 检查播放器配置
      if (projectData && projectData.player) {
        console.log('✅ 找到播放器配置:', projectData.player)
      } else {
        console.log('⚠️ 项目数据中没有播放器配置')
      }
      
      // 检查页面数据
      if (projectData && projectData.data) {
        console.log('✅ 找到页面数据，页面数量:', projectData.data.length)
      } else {
        console.log('⚠️ 项目数据中没有页面数据')
      }
      
    } catch (error) {
      console.error('❌ 从服务器获取项目数据失败:', (error as any)?.message || error)
      console.error('错误详情:', error)
      
      // 已使用默认配置渲染，这里保持现状
      console.log('保持默认配置渲染')
    }
    
    // 2. 创建桌面WebView窗口
    console.log('步骤2: 创建桌面WebView窗口')
    try {
      // 导入Tauri API
      const { invoke } = await import('@tauri-apps/api/core')
      
      // 准备页面配置数据
      const pageConfigData = projectData || getDefaultPlayerPageConfig(project)

      // 解析播放器视频URL（如果有的话）
      try {
        const videoId = pageConfigData?.player?.videoID as string | undefined
        if (videoId) {
          const isHttpUrl = /^https?:\/\//i.test(videoId)
          const looksLikeUuid = /[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}/i.test(videoId)
          const looksLikeFileId = looksLikeUuid || /^[A-Za-z0-9_\-]{16,}$/.test(videoId)

          if (isHttpUrl) {
            pageConfigData.player.videoURL = videoId
            console.log('播放器视频URL为直接URL:', videoId)
          } else if (looksLikeFileId) {
            try {
              const videoURL = await networkService.getDownloadUrl(videoId)
              if (videoURL) {
                pageConfigData.player.videoURL = videoURL
                console.log('播放器视频URL已解析:', videoURL)
              }
            } catch (err) {
              console.warn('以文件ID解析视频URL失败，跳过并使用默认视频:', err)
            }
          } else {
            console.log('视频ID看起来是业务标识，跳过下载URL解析，使用默认视频:', videoId)
          }
        }
      } catch (e) {
        console.warn('解析播放器视频URL时出错，使用默认视频:', e)
      }
      
      console.log('发送PageConfig到Rust:', pageConfigData)
      
      // 调用Rust函数创建WebView窗口
      const result = await invoke('render_page_with_wgpu', { pageConfig: pageConfigData })
      console.log('桌面WebView窗口创建结果:', result)
      ElMessage.success(`${project.name} 播放器桌面窗口已创建`)
      
    } catch (webviewError) {
      console.error('创建桌面WebView窗口失败:', webviewError)
      ElMessage.error(`播放器桌面窗口创建失败: ${webviewError.message || webviewError}`)
    }
    
    console.log('=== 播放器工程流程完成（桌面窗口）===')
    
  } catch (error) {
    console.error('播放器工程流程失败:', error)
    ElMessage.error(`播放器工程启动失败: ${(error as any)?.message || error}`)
  } finally {
    // 确保进度关闭
    showProgress.value = false
    progress.value = 0
  }
}

// 获取默认播放器PageConfig数据
const getDefaultPlayerPageConfig = (project: any) => {
  console.log('生成默认播放器PageConfig数据，项目名称:', project.name)
  
  return {
    setIP: null,
    projectId: project.id,
    userId: null,
    mainpage: 0,
    screenwidth: '1920',
    screenheight: '1080',
    player: {
      name: project.name || "播放器",
      position: { x: 100, y: 100 },
      size: { width: 1280, height: 720 },
      videoID: "default_video_001",
      videoURL: "https://commondatastorage.googleapis.com/gtv-videos-bucket/sample/BigBuckBunny.mp4",
      autoplay: true,
      loop: false,
      muted: false,
      controls: true,
      projectId: project.id,
      engineeringId: project.id
    },
    data: [
      {
        id: "player_page_001",
        name: "播放器页面",
        type: "player",
        components: [
          {
            id: "video_player_001",
            type: "video",
            position: { x: 0, y: 0 },
            size: { width: 1280, height: 720 },
            props: {
              src: "https://commondatastorage.googleapis.com/gtv-videos-bucket/sample/BigBuckBunny.mp4",
              autoplay: true,
              loop: false,
              muted: false,
              controls: true
            }
          }
        ]
      }
    ],
    theme: {
      primaryColor: "#1890ff",
      backgroundColor: "#000000",
      textColor: "#ffffff"
    }
  }
}

// 获取默认PageConfig数据
const getDefaultPageConfig = (project: any) => {
  console.log('生成默认PageConfig数据，项目名称:', project.name)
  
  return {
    setIP: null,
    projectId: project.id,
    userId: null,
    mainpage: 0,
    screenwidth: '1920',
    screenheight: '1080',
    digitalHuman: {
      name: project.name || "数字人",
      position: { x: 200, y: 100 },
      size: { width: 600, height: 800 },
      modelID: "digital_human_model_001",
      role_id: "role_assistant_001",
      llm_id: "llm_gpt4_001",
      rag_id: "rag_knowledge_001",
      speakerId: "speaker_female_001",
      projectId: project.id,
      engineeringId: project.id,
      chatPanel: {
        position: { x: 50, y: 600 },
        size: { width: 400, height: 150 },
        backgroundImageID: {
          imageURL: "chat_bg_001",
          imageColor: "#FFFFFF"
        },
        sendButtonImageID: {
          imageURL: "send_btn_001", 
          imageColor: "#4CAF50"
        },
        countdownButtonImageID: {
          imageURL: "countdown_btn_001",
          imageColor: "#FF9800"
        }
      }
    },
    data: [
      {
        name: "主页面",
        background: {
          imageURL: null,
          imageColor: "#F5F5F5"
        },
        elements: [
          {
            type: "Image",
            name: "数字人角色",
            position: { x: 400, y: 200 },
            size: { width: 400, height: 600 },
            imageURL: "digital_human_avatar.jpg",
            imageColor: "#FFFFFF"
          },
          {
            type: "Image",
            name: "交互面板",
            position: { x: 900, y: 200 },
            size: { width: 400, height: 400 },
            imageURL: "interaction_panel.png",
            imageColor: "#E8E8F0"
          },
          {
            type: "Text",
            name: "语音提示",
            position: { x: 920, y: 220 },
            size: { width: 360, height: 60 },
            text: "请说，我在听...",
            textColor: "#666666",
            fontSize: 18
          },
          {
            type: "Button",
            name: "科技书籍按钮",
            position: { x: 920, y: 500 },
            size: { width: 170, height: 60 },
            color: "#8B7CF6",
            spriteURL: null,
            pressedSpriteURL: null,
            actionType: "navigatePage",
            devices: [],
            targetPageId: "科技书籍",
            text: {
              content: "帮我找到科技类的书籍",
              textColor: "#ffffff",
              fontSize: 14,
              alignment: "center",
              font: null
            },
            cooldownSeconds: 0.5
          },
          {
            type: "Button", 
            name: "图书活动按钮",
            position: { x: 1110, y: 500 },
            size: { width: 170, height: 60 },
            color: "#8B7CF6",
            spriteURL: null,
            pressedSpriteURL: null,
            actionType: "navigatePage",
            devices: [],
            targetPageId: "图书活动",
            text: {
              content: "最近有什么图书活动",
              textColor: "#ffffff", 
              fontSize: 14,
              alignment: "center",
              font: null
            },
            cooldownSeconds: 0.5
          },
          {
            type: "Button", 
            name: "儿童书按钮",
            position: { x: 920, y: 580 },
            size: { width: 170, height: 60 },
            color: "#8B7CF6",
            spriteURL: null,
            pressedSpriteURL: null,
            actionType: "navigatePage",
            devices: [],
            targetPageId: "儿童书",
            text: {
              content: "儿童书在几楼",
              textColor: "#ffffff", 
              fontSize: 14,
              alignment: "center",
              font: null
            },
            cooldownSeconds: 0.5
          },
          {
            type: "Button", 
            name: "科普书按钮",
            position: { x: 1110, y: 580 },
            size: { width: 170, height: 60 },
            color: "#8B7CF6",
            spriteURL: null,
            pressedSpriteURL: null,
            actionType: "navigatePage",
            devices: [],
            targetPageId: "科普书",
            text: {
              content: "适合儿童阅读的科普书在哪里",
              textColor: "#ffffff", 
              fontSize: 14,
              alignment: "center",
              font: null
            },
            cooldownSeconds: 0.5
          }
        ]
      }
    ]
  }
}

// 将PageConfig转换为HTML内容（已弃用）
/* const convertPageConfigToHTML = (pageConfig: any, project: any): string => {
  console.log('开始将PageConfig转换为HTML内容...')
  console.log('PageConfig:', pageConfig)
  
  // 获取主页面数据
  const mainPageIndex = pageConfig.mainpage || 0
  const mainPage = pageConfig.data?.[mainPageIndex]
  
  if (!mainPage) {
    console.error('未找到主页面数据')
    return getDefaultHTMLContent(project.name)
  }
  
  // 获取背景配置
  const backgroundColor = mainPage.background?.imageColor || "#F5F5F5"
  
  // 生成元素HTML
  let elementsHTML = ''
  if (mainPage.elements) {
    mainPage.elements.forEach((element: any, index: number) => {
      elementsHTML += generateElementHTML(element, index)
    })
  }
  
  // 生成完整HTML
  const html = `
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>数字人界面 - ${project.name}</title>
    <style>
        body { 
            margin: 0; 
            padding: 0; 
            background: ${backgroundColor};
            font-family: 'Microsoft YaHei', sans-serif;
            width: 100vw;
            height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
        }
        .container {
            width: 100%;
            height: 100%;
            display: flex;
            align-items: center;
            justify-content: center;
            position: relative;
        }
        .digital-human {
            width: 400px;
            height: 600px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            border-radius: 20px;
            box-shadow: 0 20px 40px rgba(0, 0, 0, 0.1);
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 60px;
            color: white;
            position: absolute;
            left: 400px;
            top: 200px;
        }
        .interaction-panel {
            width: 400px;
            height: 400px;
            background: rgba(139, 124, 246, 0.1);
            border-radius: 20px;
            padding: 30px;
            backdrop-filter: blur(10px);
            border: 1px solid rgba(139, 124, 246, 0.2);
            position: absolute;
            left: 900px;
            top: 200px;
        }
        .voice-input {
            background: rgba(139, 124, 246, 0.15);
            border-radius: 15px;
            padding: 20px;
            text-align: center;
            margin-bottom: 20px;
        }
        .suggestions {
            display: grid;
            grid-template-columns: 1fr 1fr;
            gap: 15px;
        }
        .suggestion-btn {
            background: rgba(139, 124, 246, 0.2);
            border: 1px solid rgba(139, 124, 246, 0.4);
            border-radius: 12px;
            padding: 15px;
            color: #8B7CF6;
            font-size: 13px;
            cursor: pointer;
            transition: all 0.3s ease;
            text-align: center;
        }
        .suggestion-btn:hover {
            background: rgba(139, 124, 246, 0.3);
            transform: translateY(-2px);
        }
    <\/style>
<\/head>
<body>
    <div class="container">
        <div class="digital-human">👩‍💼<\/div>
        <div class="interaction-panel">
            <div class="voice-input">
                <div style="font-size: 24px; margin-bottom: 10px;">🎤<\/div>
                <div style="color: #666; margin-bottom: 10px;">请说，我在听...<\/div>
                <div style="color: #333; font-weight: 500;">您可以这样对我说<\/div>
            <\/div>
            <div class="suggestions">
                <div class="suggestion-btn">帮我找到科技类的书籍<\/div>
                <div class="suggestion-btn">最近有什么图书活动<\/div>
                <div class="suggestion-btn">儿童书在几楼<\/div>
                <div class="suggestion-btn">适合儿童阅读的科普书在哪里<\/div>
            <\/div>
        <\/div>
        ${elementsHTML}
    <\/div>
    <script>
        console.log('数字人HTML页面已加载，项目: ${project.name}');
        document.querySelectorAll('.suggestion-btn').forEach(btn => {
            btn.addEventListener('click', function() {
                console.log('点击建议:', this.textContent);
                this.style.background = 'rgba(139, 124, 246, 0.4)';
                setTimeout(() => {
                    this.style.background = 'rgba(139, 124, 246, 0.2)';
                }, 200);
            });
        });
    <\/script>
<\/body>
<\/html>`
  
  console.log('PageConfig转HTML完成，HTML长度:', html.length)
  return html
} */

/* const generateElementHTML = (element: any, index: number): string => {
  const { type, name, position, size, color, text } = element
  
  switch (type) {
    case 'Button':
      return `
        <div class="element-button" style="
          position: absolute;
          left: ${position?.x || 0}px;
          top: ${position?.y || 0}px;
          width: ${size?.width || 100}px;
          height: ${size?.height || 50}px;
          background: ${color || '#8B7CF6'};
          border-radius: 8px;
          display: flex;
          align-items: center;
          justify-content: center;
          color: white;
          font-size: 14px;
          cursor: pointer;
          box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        ">${text?.content || name || '按钮'}</div>`
    
    case 'Text':
      return `
        <div class="element-text" style="
          position: absolute;
          left: ${position?.x || 0}px;
          top: ${position?.y || 0}px;
          width: ${size?.width || 200}px;
          height: ${size?.height || 30}px;
          color: ${color || '#333'};
          font-size: ${text?.fontSize || 16}px;
          display: flex;
          align-items: center;
          justify-content: center;
        ">${text?.content || name || '文本'}</div>`
    
    case 'Image':
      return `
        <div class="element-image" style="
          position: absolute;
          left: ${position?.x || 0}px;
          top: ${position?.y || 0}px;
          width: ${size?.width || 100}px;
          height: ${size?.height || 100}px;
          background: ${color || '#f0f0f0'};
          border-radius: 8px;
          display: flex;
          align-items: center;
          justify-content: center;
          font-size: 24px;
        ">🖼️</div>`
    
    default:
      return ''
  }
} */

/* const downloadProjectHTML = async (projectId: string): Promise<string> => {
  console.log('下载项目HTML内容，项目ID:', projectId)
  
  try {
    // 这里应该调用实际的API来下载HTML内容
    // 暂时返回一个模拟的HTML内容用于测试
    console.log('模拟下载HTML内容...')
    
    // 实际实现中，这里应该调用类似这样的API：
    // const response = await fetch(`/api/project/${projectId}/html`, {
    //   method: 'GET',
    //   headers: {
    //     'Authorization': `Bearer ${networkService.accessToken}`,
    //   }
    // })
    // return await response.text()
    
    // 模拟返回HTML内容
    return `
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>数字人界面 - ${projectId}</title>
    <style>
        body { 
            margin: 0; 
            padding: 0; 
            background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);
            font-family: 'Microsoft YaHei', sans-serif;
            width: 100vw;
            height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
        }
        .container {
            width: 100%;
            height: 100%;
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 40px;
        }
        .digital-human {
            width: 400px;
            height: 600px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            border-radius: 20px;
            box-shadow: 0 20px 40px rgba(0, 0, 0, 0.1);
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 60px;
            color: white;
        }
        .interaction-panel {
            width: 400px;
            height: 400px;
            background: rgba(139, 124, 246, 0.1);
            border-radius: 20px;
            padding: 30px;
            backdrop-filter: blur(10px);
            border: 1px solid rgba(139, 124, 246, 0.2);
        }
        .voice-input {
            background: rgba(139, 124, 246, 0.15);
            border-radius: 15px;
            padding: 20px;
            text-align: center;
            margin-bottom: 20px;
        }
        .suggestions {
            display: grid;
            grid-template-columns: 1fr 1fr;
            gap: 15px;
        }
        .suggestion-btn {
            background: rgba(139, 124, 246, 0.2);
            border: 1px solid rgba(139, 124, 246, 0.4);
            border-radius: 12px;
            padding: 15px;
            color: #8B7CF6;
            font-size: 13px;
            cursor: pointer;
            transition: all 0.3s ease;
            text-align: center;
        }
        .suggestion-btn:hover {
            background: rgba(139, 124, 246, 0.3);
            transform: translateY(-2px);
        }
    <\/style>
<\/head>
<body>
    <div class="container">
        <div class="digital-human">👩‍💼<\/div>
        <div class="interaction-panel">
            <div class="voice-input">
                <div style="font-size: 24px; margin-bottom: 10px;">🎤<\/div>
                <div style="color: #666; margin-bottom: 10px;">请说，我在听...<\/div>
                <div style="color: #333; font-weight: 500;">您可以这样对我说<\/div>
            <\/div>
            <div class="suggestions">
                <div class="suggestion-btn">帮我找到科技类的书籍<\/div>
                <div class="suggestion-btn">最近有什么图书活动<\/div>
                <div class="suggestion-btn">儿童书在几楼<\/div>
                <div class="suggestion-btn">适合儿童阅读的科普书在哪里<\/div>
            <\/div>
        <\/div>
    <\/div>
    <script>
        console.log('数字人HTML页面已加载，项目ID: ${projectId}');
        document.querySelectorAll('.suggestion-btn').forEach(btn => {
            btn.addEventListener('click', function() {
                console.log('点击建议:', this.textContent);
                this.style.background = 'rgba(139, 124, 246, 0.4)';
                setTimeout(() => {
                    this.style.background = 'rgba(139, 124, 246, 0.2)';
                }, 200);
            });
        });
    <\/script>
<\/body>
<\/html>`
  } catch (error) {
    console.error('下载HTML内容失败:', error)
    throw error
  }
} */

/* const getDefaultHTMLContent = (projectName: string): string => {
  console.log('使用默认HTML内容，项目名称:', projectName)
  
  return `
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>数字人界面 - ${projectName}</title>
    <style>
        body { 
            margin: 0; 
            padding: 0; 
            background: linear-gradient(135deg, #f5f5f5 0%, #e8e8f0 100%);
            font-family: 'Microsoft YaHei', sans-serif;
            width: 100vw;
            height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
        }
        .container {
            width: 100%;
            height: 100%;
            display: flex;
            align-items: center;
            justify-content: center;
            flex-direction: column;
            gap: 30px;
        }
        .digital-human {
            width: 300px;
            height: 400px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            border-radius: 20px;
            box-shadow: 0 20px 40px rgba(0, 0, 0, 0.1);
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 80px;
            color: white;
        }
        .info {
            text-align: center;
            color: #666;
            font-size: 18px;
        }
        .project-name {
            font-size: 24px;
            font-weight: bold;
            color: #333;
            margin-bottom: 10px;
        }
    <\/style>
<\/head>
<body>
    <div class="container">
        <div class="digital-human">👩‍💼<\/div>
        <div class="info">
            <div class="project-name">${projectName}<\/div>
            <div>数字人界面正在加载中...<\/div>
        <\/div>
    <\/div>
    <script>
        console.log('默认数字人HTML页面已加载，项目: ${projectName}');
    <\/script>
<\/body>
<\/html>`
} */

// 下载项目资源（用于数字人工程）
const downloadProjectResources = async (pageConfig: any) => {
  console.log('开始下载项目资源:', pageConfig)
  
  try {
    // 收集所有需要下载的资源URL
    const resourceUrls = new Set<string>()
    
    // 检查数字人模型资源
    if (pageConfig.digitalHuman?.modelURL) {
      resourceUrls.add(pageConfig.digitalHuman.modelURL)
    }
    
    // 检查所有页面的资源
    if (pageConfig.data && Array.isArray(pageConfig.data)) {
      for (const page of pageConfig.data) {
        // 检查背景图片
        if (page.background?.imageURL) {
          resourceUrls.add(page.background.imageURL)
        }
        
        // 检查页面元素中的图片
        if (page.elements && Array.isArray(page.elements)) {
          page.elements.forEach((element: any) => {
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
      }
    }
    
    console.log('需要下载的资源URLs:', Array.from(resourceUrls))
    
    // 下载每个资源
    for (const url of resourceUrls) {
      try {
        console.log('下载资源:', url)
        // 这里可以添加实际的下载逻辑
        // 暂时跳过网络资源的下载
        if (url.startsWith('http')) {
          console.log('跳过网络资源下载:', url)
          continue
        }
        
        // 对于本地资源，检查文件是否存在
        console.log('检查本地资源:', url)
        
      } catch (error) {
        console.warn('下载资源失败:', url, error)
      }
    }
    
    console.log('项目资源下载完成')
    
  } catch (error) {
    console.error('下载项目资源时出错:', error)
    throw error
  }
}
// 预处理所有图片URL与字体URL
const preprocessImageUrls = async (pageConfig: any) => {
  console.log('开始预处理图片URL，PageConfig:', pageConfig)
  if (!pageConfig?.data) {
    console.log('PageConfig没有data字段，跳过预处理')
    return
  }
  
  for (const page of pageConfig.data) {
    console.log('处理页面:', page.name)
    // 处理页面背景图片
    if (page.background?.imageURL) {
      const imageUrl = await resolveImageUrl(page.background.imageURL)
      if (imageUrl) {
        page.background.imageURL = imageUrl
        console.log('背景图片URL已解析:', imageUrl)
      }
    }
    
    // 处理页面元素中的图片/按钮/文本字体
    if (page.elements) {
      for (const element of page.elements) {
        if (element.type === 'Image' && element.imageURL) {
          const imageUrl = await resolveImageUrl(element.imageURL)
          if (imageUrl) {
            element.imageURL = imageUrl
            console.log('元素图片URL已解析:', imageUrl)
          }
        }
        // Button 按钮的贴图
        if ((element.type === 'Button' || element.type === 'button')) {
          if (element.spriteURL) {
            const sprite = await resolveImageUrl(element.spriteURL)
            if (sprite) {
              element.spriteURL = sprite
              console.log('按钮spriteURL已解析:', sprite)
            }
          }
          if (element.pressedSpriteURL) {
            const pressed = await resolveImageUrl(element.pressedSpriteURL)
            if (pressed) {
              element.pressedSpriteURL = pressed
              console.log('按钮pressedSpriteURL已解析:', pressed)
            }
          }
          // 按钮文字字体
          if (element.text?.font) {
            const fontUrl = await resolveFontUrl(element.text.font)
            if (fontUrl) {
              element.text.font = fontUrl
              console.log('按钮文本字体URL已解析:', fontUrl)
            }
          }
        }
        // 普通文本的字体
        if ((element.type === 'Text' || element.type === 'text') && element.font) {
          const fontUrl = await resolveFontUrl(element.font)
          if (fontUrl) {
            element.font = fontUrl
            console.log('文本字体URL已解析:', fontUrl)
          }
        }
      }
    }
  }
}

// 解析单个图片URL
const resolveImageUrl = async (imageUrl: string): Promise<string | null> => {
  console.log('解析图片URL:', imageUrl)

  // 统一去掉像 "<uuid>:1" 这类后缀，避免被浏览器当成自定义协议
  const clean = imageUrl.includes(':') && !/^https?:\/\//i.test(imageUrl) && !/^data:/i.test(imageUrl)
    ? imageUrl.split(':')[0]
    : imageUrl
  if (clean !== imageUrl) {
    console.log('清理图片ID后:', clean)
  }
  
  // 如果已经是完整URL，直接返回
  if (clean.startsWith('http://') || clean.startsWith('https://') || clean.startsWith('data:')) {
    console.log('图片URL已是完整URL，直接返回:', clean)
    return clean
  }
  
  // 如果是UUID格式，尝试通过接口获取下载URL
  const isUuid = /[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}/i.test(clean)
  console.log('检测UUID格式:', clean, 'isUuid:', isUuid)
  if (isUuid) {
    try {
      console.log('尝试通过接口获取下载URL:', clean)
      const downloadUrl = await networkService.getDownloadUrl(clean)
      if (downloadUrl) {
        console.log('图片URL解析成功:', clean, '->', downloadUrl)
        return downloadUrl
      }
    } catch (err) {
      console.warn('图片URL解析失败:', clean, err)
    }
  }
  
  // 如果解析失败，返回原始URL（让后端处理）
  return clean
}

// 解析字体URL（与图片类似，UUID通过接口换直链）
const resolveFontUrl = async (font: string): Promise<string | null> => {
  if (!font) return null
  const clean = font.includes(':') && !/^https?:\/\//i.test(font) && !/^data:/i.test(font)
    ? font.split(':')[0]
    : font
  if (clean.startsWith('http://') || clean.startsWith('https://') || clean.startsWith('data:')) return clean
  const isUuid = /[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}/i.test(clean)
  if (isUuid) {
    try {
      const url = await networkService.getDownloadUrl(clean)
      if (url) return url
    } catch (e) {
      console.warn('字体URL解析失败:', clean, e)
    }
  }
  return clean
}

// 下载文件到assets目录
const downloadFileToAssets = async (url: string, fileName: string): Promise<void> => {
  try {
    console.log('下载文件:', url, '到:', fileName)
    
    // 使用fetch下载文件
    const response = await fetch(url)
    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`)
    }
    
    const blob = await response.blob()
    
    // 调用Rust后端API保存文件
    const { invoke } = await import('@tauri-apps/api/core')
    await invoke('save_downloaded_file', {
      fileName: fileName,
      fileData: Array.from(new Uint8Array(await blob.arrayBuffer()))
    })
    
    console.log('文件保存成功:', fileName)
  } catch (error) {
    console.error('下载文件失败:', error)
    throw error
  }
}

</script>

<style scoped>
.project-dashboard {
  padding: 15px; /* 减少内边距 */
  height: auto; /* 改为自动高度 */
  max-height: calc(100vh - 150px); /* 增加整体高度 */
  display: flex;
  flex-direction: column;
  overflow: hidden; /* 防止整体溢出 */
}

.current-project-header {
  background: #fff;
  border-radius: 6px; /* 减少圆角 */
  padding: 10px; /* 进一步减少内边距 */
  margin-bottom: 10px; /* 进一步减少下边距 */
  border: 1px solid #e4e7ed;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1); /* 减少阴影 */
  flex-shrink: 0; /* 防止被压缩 */
}

.current-project-info {
  display: flex;
  align-items: center;
  gap: 15px;
}

.project-details h3 {
  margin: 0 0 8px 0;
  font-size: 20px;
  color: #303133;
  font-weight: 600;
}

.project-details p {
  margin: 0 0 8px 0;
  color: #606266;
  font-size: 14px;
}

.project-type {
  background-color: #ecf5ff;
  color: #409eff;
  padding: 4px 8px;
  border-radius: 4px;
  font-size: 12px;
}

.search-section {
  margin-bottom: 10px; /* 进一步减少下边距 */
  flex-shrink: 0; /* 防止被压缩 */
}

.search-input {
  width: 100%;
  max-width: 350px; /* 减少最大宽度 */
}

.filter-section {
  margin-bottom: 15px; /* 进一步减少下边距 */
  display: flex;
  gap: 6px; /* 进一步减少按钮间距 */
  flex-wrap: wrap;
  flex-shrink: 0; /* 防止被压缩 */
}

.category-btn {
  border-radius: 16px; /* 减少圆角 */
  padding: 6px 12px; /* 减少内边距 */
  font-size: 13px; /* 减少字体大小 */
  transition: all 0.3s;
}

.category-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

.category-active {
  background: linear-gradient(135deg, #409eff 0%, #67c23a 100%);
  border-color: transparent;
  color: white;
}

.projects-grid {
  flex: 1;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 12px; /* 进一步减少间距 */
  overflow-y: auto;
  padding: 8px 0; /* 减少内边距 */
  max-height: calc(100vh - 450px); /* 增加高度，减少顶部空间预留 */
  min-height: 200px; /* 增加最小高度 */
  max-width: 100%;
}

/* 自定义滚动条样式 */
.projects-grid::-webkit-scrollbar {
  width: 8px;
}

.projects-grid::-webkit-scrollbar-track {
  background: #f1f1f1;
  border-radius: 4px;
}

.projects-grid::-webkit-scrollbar-thumb {
  background: #c1c1c1;
  border-radius: 4px;
}

.projects-grid::-webkit-scrollbar-thumb:hover {
  background: #a8a8a8;
}

.project-card {
  background: #fff;
  border: 2px solid #e4e7ed;
  border-radius: 12px;
  padding: 20px;
  cursor: pointer;
  transition: all 0.3s ease;
  position: relative;
  overflow: hidden;
}

.project-card:hover {
  border-color: #409eff;
  transform: translateY(-4px);
  box-shadow: 0 8px 25px rgba(64, 158, 255, 0.15);
}

.project-card::before {
  content: '';
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 4px;
  background: linear-gradient(90deg, #409eff, #67c23a);
  opacity: 0;
  transition: opacity 0.3s;
}

.project-card:hover::before {
  opacity: 1;
}

.card-header {
  display: flex;
  align-items: center;
  margin-bottom: 15px;
}

.project-icon {
  font-size: 24px;
  margin-right: 12px;
  color: #409eff;
}

.icon-player {
  color: #e6a23c;
}

.icon-control {
  color: #f56c6c;
}

.icon-digital_human {
  color: #67c23a;
}

.icon-all_in_one {
  color: #909399;
}

.icon-other {
  color: #409eff;
}

.project-title {
  font-size: 16px;
  font-weight: 600;
  color: #303133;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.card-body {
  margin-bottom: 15px;
}

.project-type {
  font-size: 20px;
  font-weight: bold;
  color: #409eff;
  margin-bottom: 8px;
}

.project-description {
  font-size: 14px;
  color: #606266;
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.card-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-top: 15px;
  border-top: 1px solid #f0f0f0;
}

.project-time {
  font-size: 12px;
  color: #909399;
}

.empty-state {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: #909399;
  padding: 40px 20px;
}

/* 默认播放器项目 */
.default-player-project {
  margin-bottom: 30px;
}

.default-project-card {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 16px;
  padding: 24px;
  color: white;
  box-shadow: 0 8px 32px rgba(102, 126, 234, 0.3);
  max-width: 400px;
  margin: 0 auto;
}

.default-project-card .card-header {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
}

.default-project-card .player-icon {
  font-size: 24px;
  color: white;
}

.default-project-card .project-title {
  font-size: 18px;
  font-weight: 600;
  color: white;
}

.default-project-card .card-body {
  margin-bottom: 16px;
}

.default-project-card .project-type {
  font-size: 14px;
  color: rgba(255, 255, 255, 0.8);
  margin-bottom: 8px;
}

.default-project-card .project-description {
  font-size: 14px;
  color: rgba(255, 255, 255, 0.9);
  line-height: 1.4;
}

.default-project-card .card-footer {
  border-top: 1px solid rgba(255, 255, 255, 0.2);
  padding-top: 12px;
}

.default-project-card .project-time {
  font-size: 12px;
  color: rgba(255, 255, 255, 0.7);
}


/* 播放器项目布局样式 */
.project-card[data-type="player"] .project-description {
  font-size: 16px !important;
  margin-bottom: 15px;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .projects-grid {
    grid-template-columns: 1fr;
  }
  
  .filter-section {
    justify-content: center;
  }
  
  .category-btn {
    font-size: 12px;
    padding: 6px 12px;
  }
}

@media (max-width: 480px) {
  .project-dashboard {
    padding: 15px;
  }
  
  .project-card {
    padding: 15px;
  }
  
  .project-type {
    font-size: 18px;
  }
}

/* 进度条样式 */
.progress-overlay {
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

.progress-container {
  background: white;
  padding: 30px;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
  min-width: 300px;
  text-align: center;
}

.progress-bar {
  position: relative;
  height: 8px;
  background: #ecf0f1;
  border-radius: 4px;
  overflow: hidden;
  margin-bottom: 15px;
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

.progress-message {
  margin: 0;
  font-size: 16px;
  color: #2c3e50;
  font-weight: 500;
}
</style>
