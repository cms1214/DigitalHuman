<template>
  <div class="page-designer">
    <div class="designer-header">
      <h3>页面设计器</h3>
      <div class="header-actions">
        <el-button @click="addElement" type="primary" size="small">
          <el-icon><Plus /></el-icon>
          添加元素
        </el-button>
        <el-button @click="saveConfig" type="success" size="small">
          <el-icon><Check /></el-icon>
          保存配置
        </el-button>
      </div>
    </div>

    <div class="designer-content">
      <!-- 页面列表 -->
      <div class="page-list">
        <h4>页面列表</h4>
        <div class="page-items">
          <div
            v-for="(page, index) in pages"
            :key="index"
            class="page-item"
            :class="{ active: currentPageIndex === index }"
            @click="selectPage(index)"
          >
            <span>{{ page.name || `页面 ${index + 1}` }}</span>
            <el-button @click.stop="deletePage(index)" type="danger" size="small" text>
              <el-icon><Delete /></el-icon>
            </el-button>
          </div>
          <el-button @click="addPage" type="dashed" size="small" class="add-page-btn">
            <el-icon><Plus /></el-icon>
            添加页面
          </el-button>
        </div>
      </div>

      <!-- 设计画布 -->
      <div class="design-canvas">
        <div class="canvas-container">
          <div
            class="canvas"
            :style="{
              width: config.screenwidth + 'px',
              height: config.screenheight + 'px',
              backgroundImage: currentPage?.background?.imageURL ? `url(${currentPage.background.imageURL})` : 'none',
              backgroundColor: currentPage?.background?.imageURL ? 'transparent' : '#f5f5f5'
            }"
            @click="selectElement(null)"
          >
            <!-- 渲染页面元素 -->
            <div
              v-for="(element, elementIndex) in currentPage?.elements || []"
              :key="elementIndex"
              class="element"
              :class="{
                'element-selected': selectedElementIndex === elementIndex,
                'element-button': element.type === 'button',
                'element-image': element.type === 'image',
                'element-text': element.type === 'text',
                'element-video': element.type === 'video',
                'element-chatpanel': element.type === 'chatpanel'
              }"
              :style="{
                position: 'absolute',
                left: element.position?.x + 'px',
                top: element.position?.y + 'px',
                width: element.size?.width + 'px',
                height: element.size?.height + 'px',
                backgroundColor: element.type === 'button' ? (element as any).color || '#409eff' : 'transparent',
                border: selectedElementIndex === elementIndex ? '2px solid #409eff' : '1px solid #ddd',
                cursor: 'pointer'
              }"
              @click.stop="selectElement(elementIndex)"
            >
              <!-- 按钮元素 -->
              <div v-if="element.type === 'button'" class="button-content">
                <img
                  v-if="(element as any).spriteURL"
                  :src="(element as any).spriteURL"
                  :alt="element.name"
                  style="width: 100%; height: 100%; object-fit: cover;"
                />
                <div v-else class="button-text">
                  {{ (element as any).text?.content || element.name || '按钮' }}
                </div>
              </div>

              <!-- 图片元素 -->
              <div v-else-if="element.type === 'image'" class="image-content">
                <img
                  v-if="(element as any).imageURL"
                  :src="(element as any).imageURL"
                  :alt="element.name"
                  style="width: 100%; height: 100%; object-fit: cover;"
                />
                <div v-else class="image-placeholder">
                  <el-icon><Picture /></el-icon>
                  <span>图片</span>
                </div>
              </div>

              <!-- 文本元素 -->
              <div v-else-if="element.type === 'text'" class="text-content">
                <div
                  :style="{
                    fontSize: (element as any).fontSize + 'px' || '14px',
                    color: (element as any).textColor || '#333',
                    fontWeight: (element as any).bold ? 'bold' : 'normal',
                    textAlign: (element as any).alignment || 'left'
                  }"
                >
                  {{ (element as any).text || element.name || '文本' }}
                </div>
              </div>

              <!-- 视频元素 -->
              <div v-else-if="element.type === 'video'" class="video-content">
                <video
                  v-if="(element as any).videoURL"
                  :src="(element as any).videoURL"
                  controls
                  style="width: 100%; height: 100%; object-fit: cover;"
                />
                <div v-else class="video-placeholder">
                  <el-icon><VideoPlay /></el-icon>
                  <span>视频</span>
                </div>
              </div>

              <!-- 聊天面板元素 -->
              <div v-else-if="element.type === 'chatpanel'" class="chatpanel-content">
                <div class="chatpanel-header">聊天面板</div>
                <div class="chatpanel-messages">
                  <div class="message">欢迎使用数字人聊天</div>
                </div>
              </div>

              <!-- 默认元素 -->
              <div v-else class="default-content">
                {{ element.name || element.type }}
              </div>
            </div>

            <!-- 数字人 -->
            <div
              v-if="config && config.digitalHuman"
              class="digital-human"
              :style="{
                position: 'absolute',
                left: (config.digitalHuman.position?.x || 100) + 'px',
                top: (config.digitalHuman.position?.y || 100) + 'px',
                width: (config.digitalHuman.size?.width || 300) + 'px',
                height: (config.digitalHuman.size?.height || 400) + 'px',
                border: '2px solid #ff6b6b',
                backgroundColor: 'rgba(255, 107, 107, 0.1)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                cursor: 'pointer'
              }"
              @click.stop="selectDigitalHuman"
            >
              <div class="digital-human-content">
                <el-icon><Avatar /></el-icon>
                <span>{{ config.digitalHuman.name || '数字人' }}</span>
              </div>
            </div>

            <!-- 调试信息 -->
            <div v-if="!config" class="debug-info">
              <p>配置未加载</p>
            </div>
            <div v-else-if="!config.digitalHuman" class="debug-info">
              <p>数字人配置未找到</p>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { Plus, Check, Delete, Picture, VideoPlay, Avatar } from '@element-plus/icons-vue'
import type { PageConfig } from '@/types/page-config'

interface Props {
  config: PageConfig
  projectId: string
}

const props = defineProps<Props>()
const emit = defineEmits<{
  configUpdated: [config: PageConfig]
}>()

// 状态管理
const currentPageIndex = ref(0)
const selectedElementIndex = ref<number | null>(null)

// 计算属性
const pages = computed(() => {
  console.log('计算页面列表，config:', props.config)
  return props.config?.data || []
})

const currentPage = computed(() => {
  const page = pages.value[currentPageIndex.value]
  console.log('当前页面:', page)
  return page
})

// 选择页面
const selectPage = (index: number) => {
  currentPageIndex.value = index
  selectedElementIndex.value = null
}

// 添加页面
const addPage = () => {
  const newPage = {
    name: `页面 ${pages.value.length + 1}`,
    background: {
      imageURL: ''
    },
    elements: []
  }
  
  const newConfig = { ...props.config }
  newConfig.data = [...newConfig.data, newPage]
  emit('configUpdated', newConfig)
  
  // 选择新页面
  currentPageIndex.value = pages.value.length - 1
}

// 删除页面
const deletePage = (index: number) => {
  if (pages.value.length <= 1) {
    ElMessage.warning('至少需要保留一个页面')
    return
  }
  
  const newConfig = { ...props.config }
  newConfig.data = newConfig.data.filter((_, i) => i !== index)
  emit('configUpdated', newConfig)
  
  // 调整当前页面索引
  if (currentPageIndex.value >= index) {
    currentPageIndex.value = Math.max(0, currentPageIndex.value - 1)
  }
}

// 选择元素
const selectElement = (index: number | null) => {
  selectedElementIndex.value = index
}

// 选择数字人
const selectDigitalHuman = () => {
  selectedElementIndex.value = -1 // 特殊值表示选择了数字人
}

// 添加元素
const addElement = () => {
  const newElement = {
    type: 'button',
    name: '新元素',
    position: { x: 100, y: 100 },
    size: { width: 100, height: 40 },
    color: '#409eff'
  }
  
  const newConfig = { ...props.config }
  if (!newConfig.data[currentPageIndex.value].elements) {
    newConfig.data[currentPageIndex.value].elements = []
  }
  newConfig.data[currentPageIndex.value].elements.push(newElement)
  emit('configUpdated', newConfig)
}

// 保存配置
const saveConfig = () => {
  emit('configUpdated', props.config)
  ElMessage.success('配置已保存')
}

// 监听配置变化
watch(() => props.config, (newConfig) => {
  console.log('配置变化:', newConfig)
  if (newConfig && newConfig.data && newConfig.data.length > 0) {
    currentPageIndex.value = Math.min(currentPageIndex.value, newConfig.data.length - 1)
  }
}, { immediate: true })
</script>

<style scoped>
.page-designer {
  height: 100%;
  display: flex;
  flex-direction: column;
  background: #f5f5f5;
}

.designer-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px;
  background: #fff;
  border-bottom: 1px solid #e0e0e0;
}

.designer-header h3 {
  margin: 0;
  color: #333;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.designer-content {
  flex: 1;
  display: flex;
  height: calc(100% - 60px);
}

.page-list {
  width: 200px;
  background: #fff;
  border-right: 1px solid #e0e0e0;
  padding: 16px;
  overflow-y: auto;
}

.page-list h4 {
  margin: 0 0 16px 0;
  color: #333;
}

.page-items {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.page-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  border: 1px solid #e0e0e0;
  border-radius: 4px;
  cursor: pointer;
  transition: all 0.3s;
}

.page-item:hover {
  border-color: #409eff;
  background: #f0f9ff;
}

.page-item.active {
  border-color: #409eff;
  background: #e6f7ff;
}

.add-page-btn {
  width: 100%;
  margin-top: 8px;
}

.design-canvas {
  flex: 1;
  padding: 16px;
  overflow: auto;
  background: #f0f0f0;
}

.canvas-container {
  display: flex;
  justify-content: center;
  align-items: flex-start;
  min-height: 100%;
}

.canvas {
  position: relative;
  border: 2px solid #ddd;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  background: #fff;
}

.element {
  position: absolute;
  border: 1px solid #ddd;
  cursor: pointer;
  transition: all 0.3s;
  user-select: none;
}

.element:hover {
  border-color: #409eff;
  box-shadow: 0 2px 8px rgba(64, 158, 255, 0.3);
}

.element-selected {
  border-color: #409eff !important;
  box-shadow: 0 0 0 2px rgba(64, 158, 255, 0.3) !important;
}

.element-button {
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.button-content {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.button-text {
  color: #fff;
  font-size: 14px;
  font-weight: 500;
}

.image-content, .video-content {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.image-placeholder, .video-placeholder {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: #999;
  font-size: 12px;
}

.text-content {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  padding: 4px;
  word-wrap: break-word;
  overflow: hidden;
}

.chatpanel-content {
  width: 100%;
  height: 100%;
  border: 1px solid #ddd;
  border-radius: 4px;
  background: #fff;
  display: flex;
  flex-direction: column;
}

.chatpanel-header {
  padding: 8px;
  background: #f5f5f5;
  border-bottom: 1px solid #ddd;
  font-size: 12px;
  font-weight: 500;
}

.chatpanel-messages {
  flex: 1;
  padding: 8px;
  font-size: 12px;
  color: #666;
}

.digital-human {
  border: 2px solid #ff6b6b !important;
  background: rgba(255, 107, 107, 0.1) !important;
  border-radius: 8px;
}

.digital-human-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: #ff6b6b;
  font-size: 12px;
  font-weight: 500;
}

.default-content {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #666;
  font-size: 12px;
}

.debug-info {
  position: absolute;
  top: 10px;
  left: 10px;
  background: rgba(255, 0, 0, 0.1);
  padding: 8px;
  border-radius: 4px;
  font-size: 12px;
  color: #ff0000;
}
</style>