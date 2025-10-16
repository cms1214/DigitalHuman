            // 聊天面板功能实现
            let messages = [];
            let isRecording = false;
            let mediaRecorder = null;
            let audioChunks = [];
            let currentRequestId = null;
            let ws = null;
            
            // 初始化WebSocket连接
            function initWebSocket() {
                const wsUrl = 'ws://111.9.5.222:8084/v1/ws/chat';
                ws = new WebSocket(wsUrl);
                
                ws.onopen = function() {
                    updateConnectionStatus('connected', '已连接');
                    console.log('WebSocket连接已建立');
                };
                
                ws.onmessage = function(event) {
                    try {
                        const data = JSON.parse(event.data);
                        handleWebSocketMessage(data);
                    } catch (e) {
                        console.error('消息解析失败:', e);
                    }
                };
                
                ws.onclose = function() {
                    updateConnectionStatus('disconnected', '已断开');
                    console.log('WebSocket连接已关闭');
                };
                
                ws.onerror = function(error) {
                    updateConnectionStatus('disconnected', '连接错误');
                    console.error('WebSocket错误:', error);
                };
            }
            
            // 更新连接状态
            function updateConnectionStatus(status, text) {
                const statusElement = document.getElementById('connection-status');
                if (statusElement) {
                    statusElement.textContent = text;
                    statusElement.style.color = status === 'connected' ? '#67c23a' : '#f56c6c';
                }
            }
            
            // 处理WebSocket消息
            function handleWebSocketMessage(data) {
                switch(data.type) {
                    case 'text':
                        addMessage(data.content, false, 'text');
                        break;
                    case 'audio_data':
                        addMessage('收到音频回复', false, 'audio', data.audio_data);
                        break;
                    case 'action':
                        addMessage('动画: ' + data.content, false, 'animation');
                        break;
                    case 'device_control':
                        addMessage('设备控制: ' + JSON.stringify(data.content), false, 'device_control');
                        break;
                    case 'html_stream':
                        addMessage(data.content, false, 'html_stream');
                        break;
                    case 'conversation_interrupted':
                        addMessage('对话已被打断', false, 'text');
                        currentRequestId = null;
                        break;
                }
            }
            
            // 添加消息到聊天区域
            function addMessage(content, isUser, type, audioData) {
                const messagesContainer = document.getElementById('chat-messages');
                if (!messagesContainer) return;
                
                const messageDiv = document.createElement('div');
                messageDiv.className = 'message ' + (isUser ? 'user-message' : 'ai-message');
                messageDiv.style.cssText = `
                    display: flex;
                    flex-direction: column;
                    max-width: 80%;
                    margin-bottom: 12px;
                `;
                
                if (isUser) {
                    messageDiv.style.alignSelf = 'flex-end';
                } else {
                    messageDiv.style.alignSelf = 'flex-start';
                }
                
                let contentHtml = '';
                if (type === 'audio' && audioData) {
                    const audioUrl = typeof audioData === 'string' ? 
                        'data:audio/wav;base64,' + audioData : 
                        URL.createObjectURL(new Blob([audioData], { type: 'audio/wav' }));
                    contentHtml = `<audio controls src="${audioUrl}" style="max-width: 300px;"></audio>`;
                } else {
                    contentHtml = content;
                }
                
                messageDiv.innerHTML = `
                    <div class="message-content" style="
                        padding: 12px 16px;
                        border-radius: 12px;
                        word-wrap: break-word;
                        background: ${isUser ? '#409eff' : '#f0f0f0'};
                        color: ${isUser ? 'white' : '#333'};
                    ">${contentHtml}</div>
                    <div class="message-time" style="
                        font-size: 11px;
                        color: #999;
                        margin-top: 4px;
                        text-align: ${isUser ? 'right' : 'left'};
                    ">${new Date().toLocaleTimeString('zh-CN')}</div>
                `;
                
                messagesContainer.appendChild(messageDiv);
                messagesContainer.scrollTop = messagesContainer.scrollHeight;
            }
            
            // 发送文本消息
            function sendTextMessage() {
                const input = document.getElementById('chat-input');
                const text = input.value.trim();
                if (!text || !ws || ws.readyState !== WebSocket.OPEN) return;
                
                input.value = '';
                addMessage(text, true, 'text');
                
                const messageData = {
                    user_input: {
                        text: text,
                        projectId: window.digitalHumanConfig.projectId || 'default',
                        user_id: window.digitalHumanConfig.userId || 'default',
                        role_id: window.digitalHumanConfig.role_id || '',
                        llm_id: window.digitalHumanConfig.llm_id || '',
                        rag_id: window.digitalHumanConfig.rag_id || '',
                        speakerId: window.digitalHumanConfig.speakerId || '',
                        engineeringId: window.digitalHumanConfig.engineeringId || '',
                        request_id: currentRequestId || 'req_' + Date.now() + '_' + Math.random().toString(36).substr(2, 9),
                        timestamp: Date.now(),
                        digital_human_id: window.digitalHumanConfig.digital_human_id || '',
                        device_control_info: window.digitalHumanConfig.device_control_info || {}
                    }
                };
                
                ws.send(JSON.stringify(messageData));
                currentRequestId = messageData.user_input.request_id;
            }
            
            // 切换录音状态
            function toggleRecording() {
                const recordBtn = document.getElementById('record-btn');
                if (isRecording) {
                    if (mediaRecorder && mediaRecorder.state === 'recording') {
                        mediaRecorder.stop();
                    }
                    isRecording = false;
                    recordBtn.textContent = '开始录音';
                    recordBtn.style.background = '#67c23a';
                } else {
                    startRecording();
                }
            }
            
            // 开始录音
            async function startRecording() {
                try {
                    const stream = await navigator.mediaDevices.getUserMedia({ 
                        audio: {
                            echoCancellation: true,
                            noiseSuppression: true,
                            sampleRate: 16000
                        } 
                    });
                    
                    mediaRecorder = new MediaRecorder(stream, {
                        mimeType: 'audio/webm;codecs=opus'
                    });
                    
                    audioChunks = [];
                    
                    mediaRecorder.ondataavailable = (event) => {
                        if (event.data.size > 0) {
                            audioChunks.push(event.data);
                        }
                    };
                    
                    mediaRecorder.onstop = async () => {
                        const audioBlob = new Blob(audioChunks, { type: 'audio/webm' });
                        const audioArrayBuffer = await audioBlob.arrayBuffer();
                        const base64Audio = btoa(String.fromCharCode(...new Uint8Array(audioArrayBuffer)));
                        
                        if (ws && ws.readyState === WebSocket.OPEN) {
                            const messageData = {
                                user_input: {
                                    type: 'bytes',
                                    bytes: base64Audio,
                                    projectId: window.digitalHumanConfig.projectId || 'default',
                                    user_id: window.digitalHumanConfig.userId || 'default',
                                    role_id: window.digitalHumanConfig.role_id || '',
                                    llm_id: window.digitalHumanConfig.llm_id || '',
                                    rag_id: window.digitalHumanConfig.rag_id || '',
                                    speakerId: window.digitalHumanConfig.speakerId || '',
                                    engineeringId: window.digitalHumanConfig.engineeringId || '',
                                    request_id: currentRequestId || 'req_' + Date.now() + '_' + Math.random().toString(36).substr(2, 9),
                                    timestamp: Date.now(),
                                    digital_human_id: window.digitalHumanConfig.digital_human_id || '',
                                    device_control_info: window.digitalHumanConfig.device_control_info || {}
                                }
                            };
                            
                            ws.send(JSON.stringify(messageData));
                            currentRequestId = messageData.user_input.request_id;
                            
                            const audioUrl = URL.createObjectURL(audioBlob);
                            addMessage('语音消息', true, 'audio', audioUrl);
                        }
                        
                        stream.getTracks().forEach(track => track.stop());
                    };
                    
                    mediaRecorder.start();
                    isRecording = true;
                    const recordBtn = document.getElementById('record-btn');
                    recordBtn.textContent = '停止录音';
                    recordBtn.style.background = '#f56c6c';
                    
                } catch (error) {
                    console.error('无法访问麦克风:', error);
                    alert('无法访问麦克风: ' + error.message);
                }
            }
            
            // 清除记忆
            async function clearMemory() {
                try {
                    const response = await fetch('http://10.11.100.187:8092/chat/clean_short_memory', {
                        method: 'POST',
                        headers: {
                            'Content-Type': 'application/json'
                        },
                        body: JSON.stringify({
                            uuid: 'key',
                            user: '用户',
                            assistant: '数字人',
                            chat_id: window.digitalHumanConfig.projectId || 'default'
                        })
                    });
                    
                    if (response.ok) {
                        addMessage('对话记忆已清除', false, 'text');
                    } else {
                        console.error('清除记忆失败:', response.status);
                    }
                } catch (error) {
                    console.error('清除记忆失败:', error);
                }
            }
            
            // 打断对话
            function interruptConversation() {
                if (currentRequestId && ws && ws.readyState === WebSocket.OPEN) {
                    const messageData = {
                        type: 'interrupt',
                        interrupted_request_id: currentRequestId,
                        timestamp: Date.now()
                    };
                    ws.send(JSON.stringify(messageData));
                    addMessage('已发送打断指令', false, 'text');
                    currentRequestId = null;
                }
            }
            
            // 重连WebSocket
            function reconnect() {
                if (ws) {
                    ws.close();
                }
                initWebSocket();
            }
            
            // 初始化聊天面板
            document.addEventListener('DOMContentLoaded', function() {
                console.log('聊天面板容器已创建，位置: (' + '{}' + ', ' + '{}' + ')');
                
                // 绑定事件
                const sendBtn = document.getElementById('send-btn');
                const chatInput = document.getElementById('chat-input');
                const recordBtn = document.getElementById('record-btn');
                const clearMemoryBtn = document.getElementById('clear-memory-btn');
                const interruptBtn = document.getElementById('interrupt-btn');
                const reconnectBtn = document.getElementById('reconnect-btn');
                
                if (sendBtn) sendBtn.addEventListener('click', sendTextMessage);
                if (chatInput) {
                    chatInput.addEventListener('keypress', function(e) {
                        if (e.key === 'Enter') {
                            sendTextMessage();
                        }
                    });
                }
                if (recordBtn) recordBtn.addEventListener('click', toggleRecording);
                if (clearMemoryBtn) clearMemoryBtn.addEventListener('click', clearMemory);
                if (interruptBtn) interruptBtn.addEventListener('click', interruptConversation);
                if (reconnectBtn) reconnectBtn.addEventListener('click', reconnect);
                
                // 初始化WebSocket连接
                initWebSocket();
            });


