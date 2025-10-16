<template>
  <div class="chat-container">
    <div class="chat-header">
      <h3>数字人对话</h3>
      <div class="connection-status">
        <el-tag :type="connectionStatus === 'connected' ? 'success' : 'danger'">
          {{ connectionStatusText }}
        </el-tag>
        <el-button @click="reconnect" size="small" :loading="reconnecting">
          重连
        </el-button>
      </div>
    </div>

    <div class="chat-messages" ref="messagesContainer">
      <div
        v-for="(message, index) in messages"
        :key="index"
        class="message"
        :class="{ 'user-message': message.isUser, 'ai-message': !message.isUser }"
      >
        <div class="message-content">
          <div v-if="message.type === 'text'" v-html="message.content"></div>
          <div v-else-if="message.type === 'audio'" class="audio-message">
            <audio controls :src="message.audioUrl"></audio>
          </div>
          <div v-else-if="message.type === 'animation'" class="animation-message">
            <el-tag type="info">动画: {{ message.content }}</el-tag>
          </div>
          <div v-else-if="message.type === 'device_control'" class="device-message">
            <el-tag type="warning">设备控制: {{ message.content }}</el-tag>
          </div>
          <div v-else-if="message.type === 'html_stream'" class="html-stream">
            <div v-html="message.content"></div>
          </div>
        </div>
        <div class="message-time">{{ formatTime(message.timestamp) }}</div>
      </div>
    </div>

    <div class="chat-input">
      <div class="input-row">
        <el-input
          v-model="inputText"
          placeholder="输入消息..."
          @keyup.enter="sendTextMessage"
          :disabled="connectionStatus !== 'connected'"
        />
        <el-button @click="sendTextMessage" type="primary" :disabled="!inputText.trim()">
          发送
        </el-button>
      </div>
      
      <div class="audio-controls">
        <el-button 
          @click="toggleRecording" 
          :type="isRecording ? 'danger' : 'success'"
          :loading="isRecording"
        >
          {{ isRecording ? '停止录音' : '开始录音' }}
        </el-button>
        <el-button @click="clearMemory" type="warning" size="small">
          清除记忆
        </el-button>
        <el-button @click="interruptConversation" type="danger" size="small">
          打断对话
        </el-button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick, computed } from 'vue'
import { ElMessage } from 'element-plus'
import { networkService } from '@/utils/network-service'

interface ChatMessage {
  id: string
  type: 'text' | 'audio' | 'animation' | 'device_control' | 'html_stream'
  content: string
  audioUrl?: string
  isUser: boolean
  timestamp: number
}

const props = defineProps<{
  projectId?: string
  userId?: string
  digitalHumanConfig?: {
    role_id?: string
    llm_id?: string
    rag_id?: string
    speakerId?: string
    engineeringId?: string
    digital_human_id?: string
    projectId?: string
  }
}>()

// 从全局配置获取数据（用于数字人窗口中的聊天组件）
const getGlobalConfig = () => {
  const chatPanelConfig = (window as any).chatPanelConfig || {}
  const digitalHumanConfig = (window as any).digitalHumanConfig || {}
  
  return {
    projectId: props.projectId || digitalHumanConfig.projectId || 'default',
    userId: props.userId || digitalHumanConfig.userId || 'default',
    digitalHumanConfig: {
      role_id: props.digitalHumanConfig?.role_id || digitalHumanConfig.role_id || '',
      llm_id: props.digitalHumanConfig?.llm_id || digitalHumanConfig.llm_id || '',
      rag_id: props.digitalHumanConfig?.rag_id || digitalHumanConfig.rag_id || '',
      speakerId: props.digitalHumanConfig?.speakerId || digitalHumanConfig.speakerId || '',
      engineeringId: props.digitalHumanConfig?.engineeringId || digitalHumanConfig.engineeringId || '',
      digital_human_id: props.digitalHumanConfig?.digital_human_id || digitalHumanConfig.digital_human_id || '',
      projectId: props.projectId || digitalHumanConfig.projectId || 'default'
    }
  }
}

const messages = ref<ChatMessage[]>([])
const inputText = ref('')
const connectionStatus = ref('disconnected')
const reconnecting = ref(false)
const isRecording = ref(false)
const messagesContainer = ref<HTMLElement>()
const currentRequestId = ref<string | null>(null)

const connectionStatusText = computed(() => {
  switch (connectionStatus.value) {
    case 'connected': return '已连接'
    case 'connecting': return '连接中'
    case 'disconnected': return '已断开'
    case 'closing': return '关闭中'
    default: return '未知状态'
  }
})

const formatTime = (timestamp: number) => {
  return new Date(timestamp).toLocaleTimeString('zh-CN')
}

const scrollToBottom = () => {
  nextTick(() => {
    if (messagesContainer.value) {
      messagesContainer.value.scrollTop = messagesContainer.value.scrollHeight
    }
  })
}

const addMessage = (message: Omit<ChatMessage, 'id' | 'timestamp'>) => {
  messages.value.push({
    ...message,
    id: `msg_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
    timestamp: Date.now()
  })
  scrollToBottom()
}

const sendTextMessage = async () => {
  if (!inputText.value.trim() || connectionStatus.value !== 'connected') return

  const text = inputText.value.trim()
  inputText.value = ''

  // 添加用户消息
  addMessage({
    type: 'text',
    content: text,
    isUser: true
  })

  // 获取配置数据
  const config = getGlobalConfig()

  // 发送到服务器
  try {
    const requestId = networkService.sendTextMessage(text, config.projectId, config.userId, {
      ...config.digitalHumanConfig,
      request_id: currentRequestId.value
    })
    currentRequestId.value = requestId
  } catch (error) {
    ElMessage.error(`发送消息失败: ${error}`)
  }
}

let mediaRecorder: MediaRecorder | null = null
let audioChunks: Blob[] = []

const toggleRecording = async () => {
  if (isRecording.value) {
    // 停止录音
    if (mediaRecorder && mediaRecorder.state === 'recording') {
      mediaRecorder.stop()
    }
    isRecording.value = false
    ElMessage.info('录音已停止')
  } else {
    // 开始录音
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ 
        audio: {
          echoCancellation: true,
          noiseSuppression: true,
          sampleRate: 16000
        } 
      })
      
      mediaRecorder = new MediaRecorder(stream, {
        mimeType: 'audio/webm;codecs=opus'
      })
      
      audioChunks = []
      
      mediaRecorder.ondataavailable = (event) => {
        if (event.data.size > 0) {
          audioChunks.push(event.data)
        }
      }
      
      mediaRecorder.onstop = async () => {
        const audioBlob = new Blob(audioChunks, { type: 'audio/webm' })
        const audioArrayBuffer = await audioBlob.arrayBuffer()
        
        try {
          // 获取配置数据
          const config = getGlobalConfig()
          
          const requestId = networkService.sendAudioMessage(
            audioArrayBuffer, 
            config.projectId, 
            config.userId, 
            {
              ...config.digitalHumanConfig,
              request_id: currentRequestId.value
            }
          )
          currentRequestId.value = requestId
          
          // 添加用户音频消息
          const audioUrl = URL.createObjectURL(audioBlob)
          addMessage({
            type: 'audio',
            content: '语音消息',
            audioUrl,
            isUser: true
          })
          
          ElMessage.success('音频已发送')
        } catch (error) {
          ElMessage.error(`发送音频失败: ${error}`)
        }
        
        // 停止所有音频轨道
        stream.getTracks().forEach(track => track.stop())
      }
      
      mediaRecorder.start()
      isRecording.value = true
      ElMessage.success('开始录音，请说话...')
      
    } catch (error) {
      ElMessage.error(`无法访问麦克风: ${error}`)
      isRecording.value = false
    }
  }
}

const clearMemory = async () => {
  try {
    // 获取配置数据
    const config = getGlobalConfig()
    
    await networkService.cleanShortMemory({
      uuid: 'key',
      user: '用户',
      assistant: '数字人',
      chat_id: config.projectId
    })
    ElMessage.success('对话记忆已清除')
  } catch (error) {
    ElMessage.error(`清除记忆失败: ${error}`)
  }
}

const interruptConversation = () => {
  if (currentRequestId.value) {
    networkService.interruptConversation(currentRequestId.value)
    ElMessage.info('已发送打断指令')
    currentRequestId.value = null
  } else {
    ElMessage.warning('没有正在进行的对话')
  }
}

// 执行设备控制指令
const executeDeviceControl = async (deviceCmd: any) => {
  try {
    if (deviceCmd.commandType === 'HTTP_GET') {
      const url = `http://${deviceCmd.targetIp}:${deviceCmd.port}${deviceCmd.command}`
      const response = await fetch(url, { method: 'GET' })
      if (response.ok) {
        console.log(`设备控制成功: ${url}`)
        ElMessage.success(`设备控制成功: ${deviceCmd.targetIp}`)
      } else {
        console.error(`设备控制失败: ${response.status}`)
        ElMessage.error(`设备控制失败: ${deviceCmd.targetIp}`)
      }
    } else if (deviceCmd.commandType === 'TCP' || deviceCmd.commandType === 'UDP') {
      // TCP/UDP 控制需要通过后端API
      await networkService.sendDeviceControlCommand({
        command: deviceCmd.command,
        protocol: deviceCmd.commandType,
        host: deviceCmd.targetIp,
        port: deviceCmd.port,
        data: deviceCmd.payload
      })
      ElMessage.success(`设备控制已发送: ${deviceCmd.targetIp}`)
    } else {
      console.warn('未知的设备控制类型:', deviceCmd.commandType)
      ElMessage.warning(`未知的设备控制类型: ${deviceCmd.commandType}`)
    }
  } catch (error) {
    console.error('设备控制执行失败:', error)
    ElMessage.error(`设备控制执行失败: ${error}`)
  }
}

const reconnect = async () => {
  reconnecting.value = true
  try {
    await networkService.reconnectWebSocket()
    ElMessage.success('重连成功')
  } catch (error) {
    ElMessage.error(`重连失败: ${error}`)
  } finally {
    reconnecting.value = false
  }
}

const setupWebSocketHandlers = () => {
  networkService.on('text_message', (content: string) => {
    addMessage({
      type: 'text',
      content,
      isUser: false
    })
  })

  networkService.on('audio_data', (audioData: any) => {
    // 处理音频数据
    let audioUrl: string
    
    if (audioData instanceof ArrayBuffer) {
      // 如果是ArrayBuffer，转换为Blob URL
      const blob = new Blob([audioData], { type: 'audio/wav' })
      audioUrl = URL.createObjectURL(blob)
    } else if (typeof audioData === 'string') {
      // 如果是base64字符串
      audioUrl = `data:audio/wav;base64,${audioData}`
    } else {
      console.warn('未知的音频数据格式:', audioData)
      return
    }
    
    addMessage({
      type: 'audio',
      content: '收到音频回复',
      audioUrl,
      isUser: false
    })
  })

  networkService.on('animation_action', (action: string) => {
    addMessage({
      type: 'animation',
      content: action,
      isUser: false
    })
  })

  networkService.on('device_control', (control: any) => {
    console.log('收到设备控制指令:', control)
    
    // 如果control是数组，执行每个设备控制指令
    if (Array.isArray(control)) {
      control.forEach((deviceCmd, index) => {
        addMessage({
          type: 'device_control',
          content: `设备控制 ${index + 1}: ${deviceCmd.targetIp}:${deviceCmd.port} - ${deviceCmd.command}`,
          isUser: false
        })
        
        // 执行设备控制指令
        executeDeviceControl(deviceCmd)
      })
    } else {
      addMessage({
        type: 'device_control',
        content: `设备控制: ${control.targetIp}:${control.port} - ${control.command}`,
        isUser: false
      })
      
      // 执行设备控制指令
      executeDeviceControl(control)
    }
  })

  networkService.on('html_stream', (data: any) => {
    addMessage({
      type: 'html_stream',
      content: data.content,
      isUser: false
    })
  })

  networkService.on('conversation_interrupted', (data: any) => {
    ElMessage.info('对话已被打断')
    currentRequestId.value = null
  })
}

onMounted(async () => {
  setupWebSocketHandlers()
  
  // 检查WebSocket连接状态
  const status = networkService.getWebSocketStatus()
  connectionStatus.value = status
  
  if (status !== 'connected') {
    try {
      await networkService.connectWebSocket()
      connectionStatus.value = 'connected'
    } catch (error) {
      ElMessage.warning('WebSocket连接失败，部分功能可能不可用')
    }
  }
})

onUnmounted(() => {
  // 清理事件监听器
  networkService.off('text_message')
  networkService.off('audio_data')
  networkService.off('animation_action')
  networkService.off('device_control')
  networkService.off('html_stream')
  networkService.off('conversation_interrupted')
  
  // 清理音频录制资源
  if (mediaRecorder && mediaRecorder.state === 'recording') {
    mediaRecorder.stop()
  }
  mediaRecorder = null
  audioChunks = []
  
  // 清理当前请求ID
  currentRequestId.value = null
})
</script>

<style scoped>
.chat-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: white;
  border-radius: 8px;
  overflow: hidden;
}

.chat-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px;
  border-bottom: 1px solid #e4e7ed;
  background: #f5f7fa;
}

.chat-header h3 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}

.connection-status {
  display: flex;
  align-items: center;
  gap: 8px;
}

.chat-messages {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.message {
  display: flex;
  flex-direction: column;
  max-width: 80%;
}

.user-message {
  align-self: flex-end;
}

.ai-message {
  align-self: flex-start;
}

.message-content {
  padding: 12px 16px;
  border-radius: 12px;
  word-wrap: break-word;
}

.user-message .message-content {
  background: #409eff;
  color: white;
}

.ai-message .message-content {
  background: #f0f0f0;
  color: #333;
}

.message-time {
  font-size: 11px;
  color: #999;
  margin-top: 4px;
  text-align: right;
}

.ai-message .message-time {
  text-align: left;
}

.audio-message audio {
  width: 100%;
  max-width: 300px;
}

.animation-message,
.device-message {
  margin: 4px 0;
}

.html-stream {
  max-width: 100%;
  overflow-x: auto;
}

.chat-input {
  padding: 16px;
  border-top: 1px solid #e4e7ed;
  background: #f5f7fa;
}

.input-row {
  display: flex;
  gap: 8px;
  margin-bottom: 8px;
}

.audio-controls {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}
</style>