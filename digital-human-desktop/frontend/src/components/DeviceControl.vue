<template>
  <div class="device-control-container">
    <div class="control-header">
      <h3>设备控制</h3>
      <el-button @click="addDevice" type="primary" size="small">
        <el-icon><Plus /></el-icon>
        添加设备
      </el-button>
    </div>

    <div class="device-list">
      <div
        v-for="(device, index) in devices"
        :key="index"
        class="device-item"
      >
        <div class="device-info">
          <h4>{{ device.name }}</h4>
          <p>{{ device.description }}</p>
          <div class="device-details">
            <span>IP: {{ device.config.targetIp }}</span>
            <span>端口: {{ device.config.port }}</span>
            <span>类型: {{ device.config.commandType }}</span>
          </div>
        </div>
        <div class="device-actions">
          <el-button @click="testDevice(device)" type="success" size="small">
            测试
          </el-button>
          <el-button @click="editDevice(device, index)" type="primary" size="small">
            编辑
          </el-button>
          <el-button @click="removeDevice(index)" type="danger" size="small">
            删除
          </el-button>
        </div>
      </div>

      <el-empty
        v-if="devices.length === 0"
        description="暂无设备"
        :image-size="80"
      />
    </div>

    <!-- 设备编辑对话框 -->
    <el-dialog
      v-model="showEditDialog"
      :title="editingDevice ? '编辑设备' : '添加设备'"
      width="500px"
    >
      <el-form :model="deviceForm" label-width="100px">
        <el-form-item label="设备名称" required>
          <el-input v-model="deviceForm.name" placeholder="请输入设备名称" />
        </el-form-item>
        <el-form-item label="设备描述">
          <el-input v-model="deviceForm.description" placeholder="请输入设备描述" />
        </el-form-item>
        <el-form-item label="目标IP" required>
          <el-input v-model="deviceForm.config.targetIp" placeholder="192.168.1.100" />
        </el-form-item>
        <el-form-item label="端口" required>
          <el-input-number v-model="deviceForm.config.port" :min="1" :max="65535" />
        </el-form-item>
        <el-form-item label="命令类型" required>
          <el-select v-model="deviceForm.config.commandType" placeholder="选择命令类型">
            <el-option label="HTTP GET" value="HTTP_GET" />
            <el-option label="TCP" value="TCP" />
            <el-option label="UDP" value="UDP" />
          </el-select>
        </el-form-item>
        <el-form-item label="命令" required>
          <el-input v-model="deviceForm.config.command" placeholder="/api/control" />
        </el-form-item>
        <el-form-item label="载荷">
          <el-input v-model="deviceForm.config.payload" placeholder="命令载荷" />
        </el-form-item>
        <el-form-item label="十六进制">
          <el-switch v-model="deviceForm.config.isHex" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showEditDialog = false">取消</el-button>
        <el-button @click="saveDevice" type="primary">保存</el-button>
      </template>
    </el-dialog>

    <!-- 批量控制面板 -->
    <div class="batch-control">
      <h4>批量控制</h4>
      <div class="batch-actions">
        <el-button @click="sendBatchControl" type="warning" :disabled="devices.length === 0">
          发送所有设备控制
        </el-button>
        <el-button @click="clearAllDevices" type="danger" :disabled="devices.length === 0">
          清空所有设备
        </el-button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { networkService, type DeviceControlConfig } from '@/utils/network-service'

interface Device {
  name: string
  description: string
  config: DeviceControlConfig
}

const devices = ref<Device[]>([])
const showEditDialog = ref(false)
const editingDevice = ref<Device | null>(null)
const editingIndex = ref(-1)

const deviceForm = reactive({
  name: '',
  description: '',
  config: {
    targetIp: '',
    port: 80,
    command: '',
    commandType: 'HTTP_GET',
    payload: '',
    isHex: false
  }
})

const addDevice = () => {
  editingDevice.value = null
  editingIndex.value = -1
  resetForm()
  showEditDialog.value = true
}

const editDevice = (device: Device, index: number) => {
  editingDevice.value = device
  editingIndex.value = index
  deviceForm.name = device.name
  deviceForm.description = device.description
  deviceForm.config = { ...device.config }
  showEditDialog.value = true
}

const removeDevice = async (index: number) => {
  try {
    await ElMessageBox.confirm('确定要删除这个设备吗？', '确认删除', {
      type: 'warning'
    })
    devices.value.splice(index, 1)
    ElMessage.success('设备删除成功')
  } catch {
    // 用户取消删除
  }
}

const saveDevice = () => {
  if (!deviceForm.name.trim()) {
    ElMessage.error('请输入设备名称')
    return
  }
  if (!deviceForm.config.targetIp.trim()) {
    ElMessage.error('请输入目标IP')
    return
  }
  if (!deviceForm.config.command.trim()) {
    ElMessage.error('请输入命令')
    return
  }

  const device: Device = {
    name: deviceForm.name,
    description: deviceForm.description,
    config: { ...deviceForm.config }
  }

  if (editingIndex.value >= 0) {
    devices.value[editingIndex.value] = device
    ElMessage.success('设备更新成功')
  } else {
    devices.value.push(device)
    ElMessage.success('设备添加成功')
  }

  showEditDialog.value = false
  resetForm()
}

const resetForm = () => {
  deviceForm.name = ''
  deviceForm.description = ''
  deviceForm.config = {
    targetIp: '',
    port: 80,
    command: '',
    commandType: 'HTTP_GET',
    payload: '',
    isHex: false
  }
}

const testDevice = async (device: Device) => {
  try {
    await networkService.sendDeviceControl(device.config)
    ElMessage.success(`设备 ${device.name} 测试成功`)
  } catch (error) {
    ElMessage.error(`设备测试失败: ${error}`)
  }
}

const sendBatchControl = async () => {
  try {
    const controls: { [buttonName: string]: DeviceControlConfig[] } = {}
    
    devices.value.forEach((device, index) => {
      controls[`device_${index}`] = [device.config]
    })

    networkService.sendBatchDeviceControl(controls)
    ElMessage.success('批量控制指令已发送')
  } catch (error) {
    ElMessage.error(`批量控制失败: ${error}`)
  }
}

const clearAllDevices = async () => {
  try {
    await ElMessageBox.confirm('确定要清空所有设备吗？', '确认清空', {
      type: 'warning'
    })
    devices.value = []
    ElMessage.success('所有设备已清空')
  } catch {
    // 用户取消清空
  }
}
</script>

<style scoped>
.device-control-container {
  padding: 16px;
  height: 100%;
  display: flex;
  flex-direction: column;
}

.control-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
  padding-bottom: 12px;
  border-bottom: 1px solid #e4e7ed;
}

.control-header h3 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}

.device-list {
  flex: 1;
  overflow-y: auto;
  margin-bottom: 16px;
}

.device-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px;
  border: 1px solid #e4e7ed;
  border-radius: 8px;
  margin-bottom: 8px;
  background: white;
}

.device-info {
  flex: 1;
}

.device-info h4 {
  margin: 0 0 4px 0;
  font-size: 14px;
  font-weight: 600;
  color: #303133;
}

.device-info p {
  margin: 0 0 8px 0;
  font-size: 12px;
  color: #606266;
}

.device-details {
  display: flex;
  gap: 16px;
  font-size: 11px;
  color: #909399;
}

.device-actions {
  display: flex;
  gap: 8px;
}

.batch-control {
  padding-top: 16px;
  border-top: 1px solid #e4e7ed;
}

.batch-control h4 {
  margin: 0 0 12px 0;
  font-size: 14px;
  font-weight: 600;
}

.batch-actions {
  display: flex;
  gap: 8px;
}
</style>