// 基于 NetworkService_API_Interfaces.md 的网络服务API集成

const API_BASE_URL = "http://111.9.5.222:8083"
const WS_BASE_URL = "ws://111.9.5.222:8084"
const CHAT_API_URL = "http://10.11.100.187:8092"

export interface LoginRequest { loginIdentifier: string; password: string }
export interface LoginResponse { accessToken: string; userId: string }
export interface RefreshResponse { accessToken: string }

export interface Project {
  id: string
  projectId: string
  name: string
  description: string
  type: string
  createdAt: string
  updatedAt: string
}
export interface ProjectInfo {
  id: string
  name: string
  description: string
  userId: string
  createdAt: string
  updatedAt: string
  projects: Project[]
}

export interface CreateProjectRequest {
  name: string
  description: string
}

export interface ResourceMetadata {
  fileId: string
  filename: string
  fileSize: number
  mimeType: string
  uploadTime: string
}

export interface DeviceControlConfig {
  command: string
  protocol: 'HTTP_GET' | 'TCP' | 'UDP'
  host: string
  port: number
  path?: string
  data?: string
}

export interface ChatMessage {
  type: 'text' | 'audio' | 'animation' | 'device_control' | 'html_content'
  content: string
  isUser: boolean
  timestamp: number
  audioData?: ArrayBuffer
  animationData?: any
  deviceControl?: DeviceControlConfig
  htmlContent?: string
}

export interface WebSocketMessage {
  type: string
  data: any
  timestamp: number
}

export interface PageConfig {
  setIP: string
  projectId: string
  userId: string
  mainpage: number
  screenwidth: string
  screenheight: string
  digitalHuman: {
    name: string
    position: { x: number; y: number }
    size: { width: number; height: number }
    modelID: string
    role_id: string
    llm_id: string
    rag_id: string
    speakerId: string
    projectId: string
    engineeringId: string
    chatPanel: {
      position: { x: number; y: number }
      size: { width: number; height: number }
      backgroundColor: string
      textColor: string
      fontSize: number
    }
  }
  data: any[]
}

export class NetworkService {
  private accessToken: string | null = null
  private ws: WebSocket | null = null
  private wsMessageHandlers: Map<string, (data: any) => void> = new Map()

  // 添加 setAccessToken 方法
  setAccessToken(token: string) {
    this.accessToken = token
  }

  // 添加 clearTokens 方法
  clearTokens() {
    this.accessToken = null
    this.disconnect()
  }

  async login(credentials: LoginRequest): Promise<LoginResponse> {
    const res = await this.makeRequest("/api/auth/login", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(credentials)
    })
    const data = await res.json()
    this.accessToken = data.accessToken
    return data
  }

  async refreshAccessToken(): Promise<RefreshResponse> {
    const res = await this.makeRequest("/api/auth/refresh", {
      method: "POST",
      headers: { "Content-Type": "application/json" }
    })
    const data = await res.json()
    this.accessToken = data.accessToken
    return data
  }

  async getCurrentEngineering(): Promise<ProjectInfo[]> {
    const res = await this.makeRequest("/api/engineering/current", {
      method: "GET",
      headers: { "Authorization": `Bearer ${this.accessToken}` }
    })
    return await res.json()
  }

  async createProject(body: CreateProjectRequest): Promise<Project> {
    const res = await this.makeRequest("/api/projects", {
      method: "POST",
      headers: {
        "Authorization": `Bearer ${this.accessToken}`,
        "Content-Type": "application/json"
      },
      body: JSON.stringify(body)
    })
    return await res.json()
  }

  async downloadProjectData(projectId: string): Promise<any> {
    console.log('downloadProjectData 请求参数(初次):', { projectId })

    const headers = {
      "Authorization": `Bearer ${this.accessToken}`,
      "Content-Type": "application/json"
    } as Record<string, string>

    // 允许调用方通过 window.__engineeringId 注入工程ID（如果后端需要）
    const engId: string | undefined = (globalThis as any).__engineeringId

    const candidates: any[] = [
      { projectId },
      { id: projectId },
      { project_id: projectId },
    ]

    if (engId) {
      candidates.unshift({ engineeringId: engId, projectId })
    }

    let lastErr: any
    for (const body of candidates) {
      try {
        console.log('downloadProjectData 尝试参数:', body)
        const res = await this.makeRequest("/api/data/download", {
          method: "POST",
          headers,
          body: JSON.stringify(body)
        })
        if (res.ok) {
          const data = await res.json()
          console.log('downloadProjectData 成功参数:', body)
          return data
        } else {
          lastErr = new Error(`HTTP ${res.status}`)
        }
      } catch (e) {
        lastErr = e
      }
    }

    console.warn('downloadProjectData 多次尝试失败，抛出错误并交由上层回退:', lastErr)
    throw lastErr
  }

  async getResourceMetadata(fileIds: string[]): Promise<ResourceMetadata[]> {
    const res = await this.makeRequest("/api/resource/metadata", {
      method: "POST",
      headers: {
        "Authorization": `Bearer ${this.accessToken}`,
        "Content-Type": "application/json"
      },
      body: JSON.stringify({ fileIds })
    })
    return await res.json()
  }

  async getResourceDownloadUrl(fileId: string): Promise<{ success: boolean; downloadUrl?: string; message?: string }> {
    const res = await this.makeRequest(`/api/resource/download/${fileId}`, {
      method: "GET",
      headers: {
        "Authorization": `Bearer ${this.accessToken}`
      }
    })
    return await res.json()
  }

  async getDownloadUrl(fileId: string): Promise<string> {
    const res = await this.makeRequest(`/api/resource/download/${fileId}`, {
      method: "GET",
      headers: { "Authorization": `Bearer ${this.accessToken}` }
    })
    const data = await res.json()
    return data.downloadUrl
  }

  async downloadFile(fileId: string): Promise<Blob> {
    const downloadUrl = await this.getDownloadUrl(fileId)
    const response = await fetch(downloadUrl)
    if (!response.ok) {
      throw new Error(`下载失败: ${response.status}`)
    }
    return await response.blob()
  }

  // WebSocket 聊天功能
  async connectWebSocket(): Promise<void> {
    return new Promise((resolve, reject) => {
      try {
        this.ws = new WebSocket(`${WS_BASE_URL}/v1/ws/chat`)
        
        this.ws.onopen = () => {
          console.log('WebSocket连接已建立')
          resolve()
        }
        
        this.ws.onmessage = (event) => {
          try {
            // 检查是否是二进制数据（音频）
            if (event.data instanceof ArrayBuffer) {
              const handler = this.wsMessageHandlers.get('audio_data')
              if (handler) {
                handler(event.data)
              }
              return
            }
            
            // 尝试解析JSON消息
            const message = JSON.parse(event.data)
            this.handleWebSocketMessage(message)
          } catch (error) {
            console.error('WebSocket消息解析失败:', error)
            console.error('原始数据:', event.data)
          }
        }
        
        this.ws.onclose = () => {
          console.log('WebSocket连接已关闭')
        }
        
        this.ws.onerror = (error) => {
          console.error('WebSocket连接错误:', error)
          reject(error)
        }
      } catch (error) {
        reject(error)
      }
    })
  }

  disconnect() {
    if (this.ws) {
      this.ws.close()
      this.ws = null
    }
  }

  private handleWebSocketMessage(message: any) {
    console.log('收到WebSocket消息:', message)
    
    // 根据消息类型分发处理
    if (message.type === 'text') {
      const handler = this.wsMessageHandlers.get('text_message')
      if (handler) {
        handler(message.content)
      }
    } else if (message.type === 'audio') {
      const handler = this.wsMessageHandlers.get('audio_data')
      if (handler) {
        handler(message.content)
      }
    } else if (message.type === 'action') {
      const handler = this.wsMessageHandlers.get('animation_action')
      if (handler) {
        handler(message.content)
      }
    } else if (message.type === 'device_control') {
      const handler = this.wsMessageHandlers.get('device_control')
      if (handler) {
        handler(message.content)
      }
    } else if (message.type && message.type.startsWith('html_stream')) {
      const handler = this.wsMessageHandlers.get('html_stream')
      if (handler) {
        handler(message)
      }
    } else if (message.type === 'interrupt') {
      const handler = this.wsMessageHandlers.get('conversation_interrupted')
      if (handler) {
        handler(message)
      }
    } else {
      // 通用处理
      const handler = this.wsMessageHandlers.get(message.type)
      if (handler) {
        handler(message)
      } else {
        console.warn('未处理的消息类型:', message.type)
      }
    }
  }

  onWebSocketMessage(type: string, handler: (data: any) => void) {
    this.wsMessageHandlers.set(type, handler)
  }

  offWebSocketMessage(type: string) {
    this.wsMessageHandlers.delete(type)
  }

  // 发送文本消息
  sendTextMessage(message: string, projectId: string, userId: string, digitalHumanConfig: {
    role_id?: string
    llm_id?: string
    rag_id?: string
    speakerId?: string
    engineeringId?: string
    digital_human_id?: string
    request_id?: string
    device_control_info?: any
  }) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket未连接')
    }
    
    const messageData = {
      user_input: {
        type: "text",
        text: message
      },
      projectId,
      user_id: userId,
      role_id: digitalHumanConfig.role_id || "",
      llm_id: digitalHumanConfig.llm_id || "",
      rag_id: digitalHumanConfig.rag_id || "",
      speakerId: digitalHumanConfig.speakerId || "",
      engineeringId: digitalHumanConfig.engineeringId || "",
      request_id: digitalHumanConfig.request_id || `req_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
      timestamp: Date.now(),
      digital_human_id: digitalHumanConfig.digital_human_id || "",
      device_control_info: digitalHumanConfig.device_control_info || {}
    }
    
    this.ws.send(JSON.stringify(messageData))
    return messageData.request_id
  }

  // 发送音频消息
  sendAudioMessage(audioData: ArrayBuffer, projectId: string, userId: string, digitalHumanConfig: {
    role_id?: string
    llm_id?: string
    rag_id?: string
    speakerId?: string
    engineeringId?: string
    digital_human_id?: string
    request_id?: string
    device_control_info?: any
  }) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket未连接')
    }
    
    // 将音频数据转换为base64
    const audioBytes = new Uint8Array(audioData)
    const base64Audio = btoa(String.fromCharCode(...audioBytes))
    
    const messageData = {
      user_input: {
        type: "bytes",
        bytes: base64Audio
      },
      projectId,
      user_id: userId,
      role_id: digitalHumanConfig.role_id || "",
      llm_id: digitalHumanConfig.llm_id || "",
      rag_id: digitalHumanConfig.rag_id || "",
      speakerId: digitalHumanConfig.speakerId || "",
      engineeringId: digitalHumanConfig.engineeringId || "",
      request_id: digitalHumanConfig.request_id || `req_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
      timestamp: Date.now(),
      digital_human_id: digitalHumanConfig.digital_human_id || "",
      device_control_info: digitalHumanConfig.device_control_info || {}
    }
    
    this.ws.send(JSON.stringify(messageData))
    return messageData.request_id
  }

  // 发送设备控制指令
  sendDeviceControl(deviceControl: DeviceControlConfig) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket未连接')
    }
    
    this.ws.send(JSON.stringify({
      type: 'device_control',
      deviceControl,
      timestamp: Date.now()
    }))
  }

  // 发送动画控制
  sendAnimationControl(animationData: any) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket未连接')
    }
    
    this.ws.send(JSON.stringify({
      type: 'animation',
      animationData,
      timestamp: Date.now()
    }))
  }

  // 发送HTML流式内容
  sendHTMLContent(htmlContent: string) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket未连接')
    }
    
    this.ws.send(JSON.stringify({
      type: 'html_content',
      htmlContent,
      timestamp: Date.now()
    }))
  }

  // 清除对话记忆
  async cleanShortMemory(data: {
    uuid: string
    user: string
    assistant: string
    chat_id: string
  }): Promise<void> {
    const res = await fetch(`${CHAT_API_URL}/chat/clean_short_memory`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json"
      },
      body: JSON.stringify(data)
    })
    
    if (!res.ok) {
      throw new Error(`清除记忆失败: ${res.status}`)
    }
  }

  // 打断对话
  interruptConversation(requestId: string) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error('WebSocket未连接')
    }
    
    this.ws.send(JSON.stringify({
      type: 'interrupt',
      interrupted_request_id: requestId,
      timestamp: Date.now()
    }))
  }

  // 设备控制API
  async sendDeviceControlCommand(deviceControl: DeviceControlConfig): Promise<void> {
    if (deviceControl.protocol === 'HTTP_GET') {
      const url = `http://${deviceControl.host}:${deviceControl.port}${deviceControl.path || ''}`
      const response = await fetch(url, { method: 'GET' })
      if (!response.ok) {
        throw new Error(`设备控制失败: ${response.status}`)
      }
    } else if (deviceControl.protocol === 'TCP' || deviceControl.protocol === 'UDP') {
      // TCP/UDP 控制需要后端支持
      const res = await this.makeRequest("/api/device/control", {
        method: "POST",
        headers: {
          "Authorization": `Bearer ${this.accessToken}`,
          "Content-Type": "application/json"
        },
        body: JSON.stringify(deviceControl)
      })
      
      if (!res.ok) {
        throw new Error(`设备控制失败: ${res.status}`)
      }
    }
  }

  // 批量设备控制
  async sendBatchDeviceControl(deviceControls: DeviceControlConfig[]): Promise<void> {
    const res = await this.makeRequest("/api/device/batch-control", {
      method: "POST",
      headers: {
        "Authorization": `Bearer ${this.accessToken}`,
        "Content-Type": "application/json"
      },
      body: JSON.stringify({ deviceControls })
    })
    
    if (!res.ok) {
      throw new Error(`批量设备控制失败: ${res.status}`)
    }
  }

  // 通用请求方法
  private async makeRequest(url: string, options: RequestInit = {}): Promise<Response> {
    const controller = new AbortController()
    const timeoutId = setTimeout(() => controller.abort(), 10000) // 10秒超时

    try {
      const response = await fetch(`${API_BASE_URL}${url}`, {
        ...options,
        signal: controller.signal,
        headers: {
          ...(options.headers || {}),
          "Authorization": `Bearer ${this.accessToken}`,
        }
      })

      clearTimeout(timeoutId)

      if (response.status === 401) {
        // Token过期，尝试刷新
        try {
          await this.refreshAccessToken()
          // 重新发送请求
          const retryController = new AbortController()
          const retryTimeoutId = setTimeout(() => retryController.abort(), 10000)
          
          const retryResponse = await fetch(`${API_BASE_URL}${url}`, {
            ...options,
            signal: retryController.signal,
            headers: {
              ...(options.headers || {}),
              "Authorization": `Bearer ${this.accessToken}`,
            }
          })
          
          clearTimeout(retryTimeoutId)
          return retryResponse
        } catch (refreshError) {
          console.error('Token刷新失败:', refreshError)
          throw new Error('认证失败，请重新登录')
        }
      }

      if (!response.ok) {
        throw new Error(`HTTP错误: ${response.status}`)
      }

      return response
    } catch (error) {
      clearTimeout(timeoutId)
      if (error.name === 'AbortError') {
        throw new Error('请求超时')
      }
      throw error
    } finally {
      clearTimeout(timeoutId)
    }
  }

  // 重连WebSocket
  async reconnectWebSocket() {
    this.disconnect()
    await this.connectWebSocket()
  }

  // 获取WebSocket连接状态
  getWebSocketStatus(): string {
    if (!this.ws) return 'disconnected'
    
    switch (this.ws.readyState) {
      case WebSocket.CONNECTING:
        return 'connecting'
      case WebSocket.OPEN:
        return 'connected'
      case WebSocket.CLOSING:
        return 'closing'
      case WebSocket.CLOSED:
        return 'disconnected'
      default:
        return 'disconnected'
    }
  }

  // 添加事件监听器
  on(event: string, handler: (data: any) => void) {
    this.wsMessageHandlers.set(event, handler)
  }

  // 移除事件监听器
  off(event: string) {
    this.wsMessageHandlers.delete(event)
  }
}

export const networkService = new NetworkService()