<template>
  <div class="app-container">
    <!-- 登录界面 -->
    <LoginForm 
      v-if="!isLoggedIn" 
      @login-success="handleLoginSuccess" 
    />
    
    <!-- 主应用界面 -->
    <div v-else>
      <!-- 标题栏 -->
      <header class="app-header">
        <div class="header-content">
          <h1>🚁 数字人桌面应用</h1>
          <div class="header-actions">
            <el-button @click="refreshProjects" type="primary" size="small" :loading="isLoadingProjects">
              <el-icon><Refresh /></el-icon>
              刷新项目
            </el-button>
            <el-button @click="logout" size="small">
              <el-icon><SwitchButton /></el-icon>
              退出登录
            </el-button>
          </div>
        </div>
      </header>

      <div class="main-content">
          <!-- 左侧项目列表 -->
        <div class="sidebar-left">
          <div class="project-section">
              <h3>项目列表</h3>
          </div>
          
          <!-- 项目列表加载状态 -->
          <div v-if="isLoadingProjects" class="loading-state">
            <el-icon class="is-loading"><Loading /></el-icon>
            <span>加载项目中...</span>
          </div>
          
          <!-- 项目列表为空状态 -->
          <div v-else-if="projects.length === 0" class="empty-state">
            <el-icon><DocumentRemove /></el-icon>
            <p>暂无项目</p>
            <el-button @click="loadProjects" type="primary" size="small">重新加载</el-button>
            </div>
          
          <!-- 项目列表 -->
          <div v-else class="project-list">
            <div
                v-for="engineering in sortedProjects" 
                :key="engineering.id"
                class="project-item"
              :class="{ 
                active: currentProject?.engineeringId === engineering.id
              }"
                @click="handleEngineeringSelected(engineering)"
              >
                <div class="project-info">
                  <h4>{{ engineering.name }}</h4>
                  <p>{{ engineering.description }}</p>
                <span class="project-time">{{ formatTime(engineering.createdAt) }}</span>
                </div>
            </div>
          </div>
        </div>

        <!-- 中间主内容区 -->
        <div class="main-panel">
          <!-- 项目仪表盘 -->
          <div v-if="!isLoadingProjects" class="dashboard-section">
            <ProjectDashboard 
              :projects="currentEngineeringProjects"
              :is-loading="isLoadingProjects"
              :current-project="currentProject"
              @project-selected="handleProjectSelected"
              @project-detail="handleProjectDetail"
            />
          </div>

          <!-- 加载状态 -->
          <div v-else class="loading-section">
            <el-icon class="is-loading"><Loading /></el-icon>
            <h3>正在加载项目列表...</h3>
            <p>调试信息: isLoadingProjects = {{ isLoadingProjects }}</p>
            <p>调试信息: projects.length = {{ projects.length }}</p>
            <p>调试信息: currentEngineeringProjects.length = {{ currentEngineeringProjects.length }}</p>
          </div>
        </div>

        <!-- 项目详情弹窗 -->
        <ProjectDetailPage 
          v-if="showProjectDetail"
          :project="selectedProjectForDetail"
          @back="handleBackToDashboard"
        />

        </div>

      <!-- 底部状态栏 -->
      <footer class="status-bar">
        <span>已连接</span>
        <span>|</span>
        <span>项目: {{ projects.length }}</span>
        <span>|</span>
        <span>用户: {{ currentUserId }}</span>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, nextTick, computed } from 'vue'
import { ElMessage } from 'element-plus'
import { Refresh, SwitchButton, Loading, DocumentRemove, WarningFilled, ArrowLeft } from '@element-plus/icons-vue'
import LoginForm from './components/LoginForm.vue'
import PageDesigner from './components/PageDesigner.vue'
import DigitalHumanConfig from './components/DigitalHumanConfig.vue'
import DeviceControl from './components/DeviceControl.vue'
import ProjectDashboard from './components/ProjectDashboard.vue'
import ProjectDetailPage from './components/ProjectDetailPage.vue'
import { networkService, type ProjectInfo, type PageConfig } from './utils/network-service'

// 状态管理
const isLoggedIn = ref(false)
const currentUserId = ref('')
const projects = ref<ProjectInfo[]>([])
const currentProject = ref<ProjectInfo | null>(null)
const currentConfig = ref<PageConfig | null>(null)
const activeTab = ref('pageDesign')

// 加载状态
const isLoadingProjects = ref(false)
const isLoadingProject = ref(false)

// 项目详情页面状态
const showProjectDetail = ref(false)
const selectedProjectForDetail = ref<ProjectInfo | null>(null)

// 计算当前选中工程的项目
const currentEngineeringProjects = computed(() => {
  console.log('=== 计算 currentEngineeringProjects ===')
  console.log('currentProject.value:', currentProject.value)
  console.log('projects.value长度:', projects.value.length)
  
  if (!currentProject.value) {
    // 如果没有选中项目，返回默认播放器项目
    console.log('没有选中项目，返回默认播放器项目')
    const defaultPlayerProject = {
      id: 'default-player',
      projectId: 'default-player',
      name: '默认视频播放器项目',
      description: '这是一个默认的视频播放器项目，用于演示和测试',
      type: 'player',
      createdAt: new Date().toISOString(),
      engineeringId: 'default',
      engineeringName: '默认工程'
    }
    return [defaultPlayerProject]
  } else {
    // 如果选中了项目，显示该工程下的所有项目
    console.log('已选中项目，显示该工程下的项目')
    const engineeringId = currentProject.value.engineeringId
    console.log('工程ID:', engineeringId)
    const engineering = projects.value.find(e => e.id === engineeringId)
    console.log('找到的工程:', engineering)
    if (engineering && engineering.projects && Array.isArray(engineering.projects)) {
      const result = engineering.projects.map(project => ({
        ...project,
        engineeringId: engineering.id,
        engineeringName: engineering.name
      }))
      console.log('工程下的项目:', result)
      return result
    }
    console.log('工程没有项目，返回默认播放器项目')
    const defaultPlayerProject = {
      id: 'default-player',
      projectId: 'default-player',
      name: '默认视频播放器项目',
      description: '这是一个默认的视频播放器项目，用于演示和测试',
      type: 'player',
      createdAt: new Date().toISOString(),
      engineeringId: engineeringId,
      engineeringName: engineering?.name || '未知工程'
    }
    return [defaultPlayerProject]
  }
})

// 计算所有项目（扁平化处理）
const allProjects = computed(() => {
  return currentEngineeringProjects.value
})

// 计算排序后的工程列表（按创建时间降序，最新的在上面）
const sortedProjects = computed(() => {
  return [...projects.value].sort((a, b) => {
    const timeA = new Date(a.createdAt).getTime()
    const timeB = new Date(b.createdAt).getTime()
    return timeB - timeA // 降序排列，最新的在上面
  })
})

// 登录处理 - 优化版本
const handleLoginSuccess = async (data: { accessToken: string; userId: string }) => {
  try {
    console.log('=== 开始处理登录成功 ===')
    console.log('登录数据:', data)
    
    // 立即设置登录状态
    isLoggedIn.value = true
    currentUserId.value = data.userId
    networkService.setAccessToken(data.accessToken)
    
    // 保存到 localStorage
    localStorage.setItem('accessToken', data.accessToken)
    localStorage.setItem('userId', data.userId)
    
    console.log('登录状态已保存')
    
    // 确保 DOM 更新完成
    await nextTick()
    
    // 延迟一点时间确保界面完全渲染
    setTimeout(async () => {
      try {
        console.log('开始自动加载项目列表')
        await loadProjects()
        ElMessage.success('登录成功，项目列表已加载')
      } catch (error) {
        console.error('自动加载项目失败:', error)
        ElMessage.warning('登录成功，但项目列表加载失败，请手动刷新')
      }
    }, 100)
    
    console.log('=== 登录处理完成 ===')
  } catch (error) {
    console.error('登录处理失败:', error)
    ElMessage.error('登录处理失败')
  }
}

// 加载项目列表 - 优化版本
const loadProjects = async () => {
  if (isLoadingProjects.value) {
    console.log('项目列表正在加载中，跳过重复请求')
    return
  }
  
  try {
    console.log('=== 开始加载项目列表 ===')
    isLoadingProjects.value = true
    
    // 清空当前项目状态
    currentProject.value = null
    currentConfig.value = null
    
    const projectList = await networkService.getCurrentEngineering()
    console.log('项目列表API响应:', projectList)
    console.log('API响应类型:', typeof projectList)
    console.log('API响应是否为数组:', Array.isArray(projectList))
    
    if (Array.isArray(projectList)) {
      projects.value = projectList
      console.log(`成功加载 ${projectList.length} 个工程`)
      console.log('工程数据结构:', projectList[0])
      console.log('allProjects 计算结果:', allProjects.value)
      
      if (projectList.length === 0) {
        ElMessage.info('当前没有项目，请创建新项目')
      } else {
        ElMessage.success(`加载成功，共 ${projectList.length} 个项目`)
        // 自动选择第一个工程
        await autoSelectFirstEngineering()
      }
    } else {
      console.warn('API返回的项目列表格式不正确:', projectList)
      projects.value = []
      ElMessage.warning('项目列表格式异常')
    }
    
    console.log('=== 项目列表加载完成 ===')
    console.log('加载的工程数量:', projects.value.length)
    console.log('工程数据结构:', projects.value)
    
    // 详细检查每个工程的项目数据
    for (const engineering of projects.value) {
      console.log(`工程 "${engineering.name}" 的项目:`, engineering.projects)
      if (engineering.projects) {
        for (const project of engineering.projects) {
          console.log(`项目 "${project.name}" 的type字段:`, project.type, '类型:', typeof project.type)
        }
      }
    }
  } catch (error) {
    console.error('加载项目列表失败:', error)
    projects.value = []
    
    if (error.message.includes('认证失败')) {
      ElMessage.error('登录已过期，请重新登录')
      logout()
    } else {
      ElMessage.error(`加载项目列表失败: ${error.message}`)
      // 即使API失败，也显示空的项目列表
      console.log('API失败，显示空项目列表')
    }
  } finally {
    isLoadingProjects.value = false
    console.log('isLoadingProjects 已设置为 false')
  }
}


// 选择项目 - 优化版本
const selectProject = async (project: ProjectInfo) => {
  if (!project) {
    console.error('项目参数为空')
    return
  }
  
  if (isLoadingProject.value) {
    console.log('项目正在加载中，跳过重复请求')
    return
  }
  
  try {
    console.log('=== 开始选择项目 ===')
    console.log('选择的项目:', project)
    
    isLoadingProject.value = true
    
    // 先清空当前配置
    currentConfig.value = null
    
    // 设置当前项目
    currentProject.value = project
    
    // 确保 DOM 更新
    await nextTick()
    
    console.log('正在从服务器获取项目数据...')
    
    // 尝试获取项目数据
    let projectData = null
    try {
      projectData = await networkService.downloadProjectData(project.id)
      console.log('服务器返回的项目数据:', projectData)
    } catch (error) {
      console.warn('从服务器获取项目数据失败，使用默认配置:', error.message)
    }
    
    // 创建项目配置
    const newConfig: PageConfig = {
      setIP: projectData?.setIP || "127.0.0.1",
      projectId: project.id,
      userId: currentUserId.value,
      mainpage: projectData?.mainpage || 0,
      screenwidth: projectData?.screenwidth || "1920",
      screenheight: projectData?.screenheight || "1080",
      digitalHuman: projectData?.digitalHuman || {
        name: project.name || "数字人",
        position: { x: 100, y: 100 },
        size: { width: 300, height: 400 },
        modelID: "",
        role_id: "",
        llm_id: "",
        rag_id: "",
        speakerId: "",
        projectId: project.id,
        engineeringId: project.id,
        chatPanel: {
          position: { x: 100, y: 500 },
          size: { width: 300, height: 200 },
          backgroundColor: "#ffffff",
          textColor: "#000000",
          fontSize: 14
        }
      },
      data: projectData?.data || [
        {
          name: "主页面",
          background: {
            imageURL: ""
          },
          elements: [
            {
              type: "button",
              name: "开始按钮",
              position: { x: 100, y: 200 },
              size: { width: 120, height: 40 },
              color: "#409eff",
              text: {
                content: "开始",
                fontSize: 16,
                color: "#ffffff"
              }
            },
            {
              type: "text",
              name: "标题文本",
              position: { x: 100, y: 100 },
              size: { width: 200, height: 30 },
              content: `欢迎使用${project.name}`,
              fontSize: 18,
              color: "#333333",
              bold: true
            },
            {
              type: "image",
              name: "背景图片",
              position: { x: 50, y: 50 },
              size: { width: 300, height: 200 },
              imageURL: ""
            }
          ]
        }
      ]
    }
    
    // 等待一个tick再设置配置，确保组件能正确接收
    await nextTick()
    
    currentConfig.value = newConfig
    
    console.log('项目配置已创建:', currentConfig.value)
    console.log('=== 项目选择完成 ===')
    
    ElMessage.success(`项目 "${project.name}" 加载成功`)
    
  } catch (error) {
    console.error('选择项目失败:', error)
    
    // 如果出错，清理状态
    currentProject.value = null
    currentConfig.value = null
    
    ElMessage.error(`加载项目失败: ${error.message}`)
  } finally {
    isLoadingProject.value = false
  }
}


// 获取所有设备配置
const getAllDevices = () => {
  if (!currentConfig.value?.data) return []
  
  const devices = []
  for (const page of currentConfig.value.data) {
    if (page.elements) {
      for (const element of page.elements) {
        if (element.type === 'button' && element.devices) {
          devices.push(...element.devices)
        }
      }
    }
  }
  return devices
}

// 配置更新处理
const handleConfigUpdated = (newConfig: PageConfig) => {
  currentConfig.value = newConfig
  ElMessage.success('配置已更新')
}

const handleDigitalHumanUpdated = (digitalHuman: any) => {
  if (currentConfig.value) {
    currentConfig.value.digitalHuman = digitalHuman
    ElMessage.success('数字人配置已更新')
  }
}

const handleDeviceUpdated = (devices: any[]) => {
  // 更新设备配置
  ElMessage.success('设备配置已更新')
}

// 格式化时间
const formatTime = (timeString: string) => {
  return new Date(timeString).toLocaleString('zh-CN')
}


// 自动选择第一个工程
const autoSelectFirstEngineering = async () => {
  try {
    console.log('=== 开始自动选择第一个工程 ===')
    
    // 获取排序后的第一个工程
    const firstEngineering = sortedProjects.value[0]
    if (firstEngineering) {
      console.log('找到第一个工程:', firstEngineering)
      await handleEngineeringSelected(firstEngineering)
      ElMessage.success(`已自动选择工程: ${firstEngineering.name}`)
    } else {
      console.log('没有找到工程')
    }
    
    console.log('=== 自动选择第一个工程完成 ===')
  } catch (error) {
    console.error('自动选择第一个工程失败:', error)
  }
}

// 处理工程选择（从左侧列表）
const handleEngineeringSelected = async (engineering: any) => {
  try {
    console.log('=== 选择工程 ===')
    console.log('选择的工程:', engineering)
    console.log('工程的projects字段:', engineering.projects)
    console.log('projects是否为数组:', Array.isArray(engineering.projects))
    console.log('projects长度:', engineering.projects?.length)
    
    // 设置当前工程（通过设置该工程下的第一个项目）
    if (engineering.projects && engineering.projects.length > 0) {
      const firstProject = engineering.projects[0]
      console.log('第一个项目:', firstProject)
      currentProject.value = {
        ...firstProject,
        engineeringId: engineering.id,
        engineeringName: engineering.name
      }
      console.log('设置后的currentProject:', currentProject.value)
      ElMessage.success(`已选择工程: ${engineering.name}`)
    } else {
      // 如果工程没有项目，清空当前项目选择
      console.log('工程没有项目，清空选择')
      currentProject.value = null
      ElMessage.warning('该工程下没有项目')
    }
  } catch (error) {
    console.error('处理工程选择失败:', error)
    ElMessage.error('选择工程失败')
  }
}

// 处理项目选择（从仪表盘）
const handleProjectSelected = async (project: ProjectInfo) => {
  try {
    console.log('=== 从仪表盘选择项目 ===')
    console.log('选择的项目:', project.name)
    console.log('项目类型:', project.type)
    console.log('筛选状态应该保持不变')
    
    // 只设置当前项目，不进入配置界面
    currentProject.value = project
    ElMessage.success(`已选择项目: ${project.name}`)
  } catch (error) {
    console.error('处理项目选择失败:', error)
    ElMessage.error('选择项目失败')
  }
}

// 处理项目详情（双击项目卡片）
const handleProjectDetail = (project: ProjectInfo) => {
  console.log('=== 打开项目详情页面 ===')
  selectedProjectForDetail.value = project
  showProjectDetail.value = true
}

// 返回仪表盘
const handleBackToDashboard = () => {
  console.log('=== 返回仪表盘 ===')
  showProjectDetail.value = false
  selectedProjectForDetail.value = null
}


// 刷新项目列表
const refreshProjects = async () => {
  try {
    console.log('=== 开始刷新项目列表 ===')
    // 清空当前项目
    currentProject.value = null
    currentConfig.value = null
    await loadProjects()
    ElMessage.success('项目列表已刷新')
  } catch (error) {
    console.error('刷新项目列表失败:', error)
    ElMessage.error('刷新项目列表失败')
  }
}

// 返回仪表盘
const backToDashboard = () => {
  currentProject.value = null
  currentConfig.value = null
  activeTab.value = 'pageDesign'
  ElMessage.info('已返回项目列表')
}

// 退出登录
const logout = () => {
  isLoggedIn.value = false
  currentUserId.value = ''
  projects.value = []
  currentProject.value = null
  currentConfig.value = null
  networkService.clearTokens()
  
  // 清除 localStorage
  localStorage.removeItem('accessToken')
  localStorage.removeItem('userId')
  
  ElMessage.success('已退出登录')
}

// 组件挂载时检查登录状态
onMounted(async () => {
  console.log('=== 应用启动，检查登录状态 ===')
  
  // 强制设置加载状态为false，确保仪表盘能显示
  isLoadingProjects.value = false
  
  const savedToken = localStorage.getItem('accessToken')
  const savedUserId = localStorage.getItem('userId')
  
  if (savedToken && savedUserId) {
    console.log('发现保存的登录状态，尝试恢复')
    
    isLoggedIn.value = true
    currentUserId.value = savedUserId
    networkService.setAccessToken(savedToken)
    
    // 确保界面完全渲染后再加载项目
    await nextTick()
    
    setTimeout(async () => {
      try {
        await loadProjects()
        console.log('登录状态恢复成功')
      } catch (error) {
        console.error('恢复登录状态时加载项目失败:', error)
        ElMessage.warning('登录状态已恢复，但项目列表加载失败，请手动刷新')
        // 即使失败也要确保仪表盘能显示
        isLoadingProjects.value = false
      }
    }, 200)
  } else {
    console.log('未发现保存的登录状态')
  }
})
</script>

<style scoped>
.app-container {
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: #f5f5f5;
}

.app-header {
  background: #fff;
  border-bottom: 1px solid #e0e0e0;
  padding: 0 20px;
  height: 60px;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.header-content {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
}

.header-content h1 {
  margin: 0;
  color: #333;
  font-size: 20px;
}

.header-actions {
  display: flex;
  gap: 10px;
}

.main-content {
  flex: 1;
  display: flex;
  height: calc(100vh - 120px);
}

.sidebar-left {
  width: 300px;
  background: #fff;
  border-right: 1px solid #e0e0e0;
  padding: 20px;
  overflow-y: auto;
}

.project-section {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.project-section h3 {
  margin: 0;
  color: #333;
}


.project-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.project-item {
  padding: 15px;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s;
}

.project-item:hover {
  border-color: #409eff;
  background: #f0f9ff;
}

.project-item.active {
  border-color: #409eff;
  background: #e6f7ff;
}

.project-info h4 {
  margin: 0 0 5px 0;
  color: #333;
  font-size: 16px;
}

.project-info p {
  margin: 0 0 5px 0;
  color: #666;
  font-size: 14px;
}

.project-time {
  color: #999;
  font-size: 12px;
}

.main-panel {
  flex: 1;
  background: #fff;
  padding: 20px;
  overflow-y: auto;
  margin-right: 0;
}

.welcome-section {
  text-align: center;
  padding: 50px;
  color: #666;
}

.main-tabs {
  height: 100%;
}


.status-bar {
  background: #f8f9fa;
  border-top: 1px solid #e0e0e0;
  padding: 10px 20px;
  display: flex;
  gap: 15px;
  color: #666;
  font-size: 14px;
}

/* 新增样式 */
.loading-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 40px 20px;
  color: #909399;
}

.loading-state .el-icon {
  font-size: 24px;
  margin-bottom: 10px;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 40px 20px;
  color: #909399;
}

.empty-state .el-icon {
  font-size: 48px;
  margin-bottom: 15px;
}

.empty-state p {
  margin: 10px 0 15px 0;
  font-size: 14px;
}

.loading-section {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 400px;
  color: #909399;
}

.loading-section .el-icon {
  font-size: 48px;
  margin-bottom: 20px;
}

.error-section {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 400px;
  color: #909399;
}

.error-section .el-icon {
  font-size: 48px;
  margin-bottom: 20px;
  color: #f56c6c;
}

.project-item {
  position: relative;
}

.project-item.loading {
  opacity: 0.7;
}

.project-loading {
  position: absolute;
  top: 50%;
  right: 10px;
  transform: translateY(-50%);
}

.project-loading .el-icon {
  font-size: 16px;
  color: #409eff;
}

/* 项目配置头部样式 */
.project-header {
  margin-bottom: 20px;
  padding: 20px;
  background: #fff;
  border-radius: 8px;
  border: 1px solid #e4e7ed;
}

.project-info {
  display: flex;
  align-items: center;
  gap: 15px;
}

.back-btn {
  color: #409eff;
  font-size: 14px;
  padding: 8px 12px;
  border-radius: 6px;
  transition: all 0.3s;
}

.back-btn:hover {
  background: #ecf5ff;
  color: #337ecc;
}

.project-info h2 {
  margin: 0;
  font-size: 20px;
  color: #303133;
  font-weight: 600;
}

.project-info p {
  margin: 0;
  color: #606266;
  font-size: 14px;
}

/* 仪表盘区域样式 */
.dashboard-section {
  height: 100%;
  overflow: hidden;
}
</style>