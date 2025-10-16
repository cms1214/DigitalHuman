<template>
  <div class="python-scripts">
    <el-alert
      title="Python 脚本集成"
      description="这里将实现Python脚本的编写、执行和管理功能"
      type="info"
      show-icon
      :closable="false"
    />
    
    <div class="scripts-content">
      <el-card header="Python 脚本控制台" style="margin-top: 16px;">
        <div class="console-area">
          <el-input
            v-model="pythonCode"
            type="textarea"
            :rows="8"
            placeholder="在这里输入Python代码..."
            style="font-family: 'Monaco', 'Consolas', monospace;"
          />
          <div style="margin-top: 12px;">
            <el-button type="primary" @click="executePython">
              <el-icon><VideoPlay /></el-icon>
              执行代码
            </el-button>
            <el-button @click="clearConsole">
              <el-icon><Delete /></el-icon>
              清空
            </el-button>
          </div>
        </div>
        
        <div v-if="pythonOutput" class="output-area">
          <h4>执行结果：</h4>
          <pre class="output-content">{{ pythonOutput }}</pre>
        </div>
      </el-card>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage } from 'element-plus'
import { VideoPlay, Delete } from '@element-plus/icons-vue'

const pythonCode = ref('print("Hello, Digital Human!")')
const pythonOutput = ref('')

const executePython = async () => {
  if (!pythonCode.value.trim()) {
    ElMessage.warning('请输入Python代码')
    return
  }
  
  try {
    // TODO: 调用 Tauri API 执行 Python 代码
    // pythonOutput.value = await invoke('execute_python_script', { 
    //   script: pythonCode.value 
    // })
    pythonOutput.value = `模拟执行结果：\n${pythonCode.value}`
    ElMessage.success('代码执行完成')
  } catch (error) {
    ElMessage.error(`执行失败: ${error}`)
    pythonOutput.value = `错误: ${error}`
  }
}

const clearConsole = () => {
  pythonCode.value = ''
  pythonOutput.value = ''
}
</script>

<style scoped>
.python-scripts {
  padding: 16px;
}

.scripts-content {
  margin-top: 16px;
}

.console-area {
  margin-bottom: 16px;
}

.output-area {
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px solid #e4e7ed;
}

.output-area h4 {
  margin: 0 0 8px 0;
  font-size: 14px;
  color: #303133;
}

.output-content {
  background: #f5f7fa;
  padding: 12px;
  border-radius: 4px;
  font-family: 'Monaco', 'Consolas', monospace;
  font-size: 12px;
  line-height: 1.5;
  color: #303133;
  white-space: pre-wrap;
  word-wrap: break-word;
}
</style>
