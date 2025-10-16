<template>
  <div class="file-manager-container">
    <div class="file-header">
      <h3>文件管理</h3>
      <div class="header-actions">
        <el-button @click="refreshFiles" type="primary" size="small" :loading="loading">
          <el-icon><Refresh /></el-icon>
          刷新
        </el-button>
        <el-button @click="uploadFile" type="success" size="small">
          <el-icon><Upload /></el-icon>
          上传
        </el-button>
      </div>
    </div>

    <div class="file-list">
      <el-table :data="files" style="width: 100%" v-loading="loading">
        <el-table-column prop="filename" label="文件名" width="200">
          <template #default="{ row }">
            <div class="file-name">
              <el-icon v-if="getFileIcon(row.type)">
                <component :is="getFileIcon(row.type)" />
              </el-icon>
              <span>{{ row.filename }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column prop="type" label="类型" width="100" />
        <el-table-column prop="fileSize" label="大小" width="120">
          <template #default="{ row }">
            {{ formatFileSize(row.fileSize) }}
          </template>
        </el-table-column>
        <el-table-column prop="lastModified" label="修改时间" width="180">
          <template #default="{ row }">
            {{ formatDate(row.lastModified) }}
          </template>
        </el-table-column>
        <el-table-column prop="checksum" label="校验和" width="120">
          <template #default="{ row }">
            <el-tooltip :content="row.checksum" placement="top">
              <span class="checksum">{{ row.checksum.substring(0, 8) }}...</span>
            </el-tooltip>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="200">
          <template #default="{ row }">
            <el-button @click="downloadFile(row)" type="primary" size="small">
              下载
            </el-button>
            <el-button @click="previewFileItem(row)" type="info" size="small">
              预览
            </el-button>
            <el-button @click="deleteFile(row)" type="danger" size="small">
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>

      <el-empty
        v-if="!loading && files.length === 0"
        description="暂无文件"
        :image-size="80"
      />
    </div>

    <!-- 文件上传对话框 -->
    <el-dialog
      v-model="showUploadDialog"
      title="上传文件"
      width="500px"
    >
      <el-upload
        ref="uploadRef"
        :auto-upload="false"
        :on-change="handleFileChange"
        :file-list="fileList"
        drag
        multiple
      >
        <el-icon class="el-icon--upload"><upload-filled /></el-icon>
        <div class="el-upload__text">
          将文件拖到此处，或<em>点击上传</em>
        </div>
        <template #tip>
          <div class="el-upload__tip">
            支持多文件上传，单个文件不超过100MB
          </div>
        </template>
      </el-upload>
      <template #footer>
        <el-button @click="showUploadDialog = false">取消</el-button>
        <el-button @click="confirmUpload" type="primary" :loading="uploading">
          上传
        </el-button>
      </template>
    </el-dialog>

    <!-- 文件预览对话框 -->
    <el-dialog
      v-model="showPreviewDialog"
      :title="previewFile?.filename"
      width="80%"
      top="5vh"
    >
      <div class="file-preview">
        <div v-if="previewFile?.type.startsWith('image/')" class="image-preview">
          <img :src="previewUrl" :alt="previewFile.filename" />
        </div>
        <div v-else-if="previewFile?.type.startsWith('text/')" class="text-preview">
          <pre>{{ previewContent }}</pre>
        </div>
        <div v-else class="unsupported-preview">
          <el-icon><Document /></el-icon>
          <p>不支持预览此文件类型</p>
          <el-button @click="downloadFile(previewFile!)" type="primary">
            下载文件
          </el-button>
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { 
  Refresh, 
  Upload, 
  UploadFilled, 
  Document,
  Picture,
  VideoPlay,
  Folder
} from '@element-plus/icons-vue'
import { networkService, type ResourceMetadata } from '@/utils/network-service'

const props = defineProps<{
  projectId: string
}>()

const files = ref<ResourceMetadata[]>([])
const loading = ref(false)
const showUploadDialog = ref(false)
const showPreviewDialog = ref(false)
const uploading = ref(false)
const fileList = ref<any[]>([])
const uploadRef = ref()
const previewFile = ref<ResourceMetadata | null>(null)
const previewUrl = ref('')
const previewContent = ref('')

const getFileIcon = (fileType: string) => {
  if (fileType.startsWith('image/')) return Picture
  if (fileType.startsWith('video/')) return VideoPlay
  if (fileType.startsWith('audio/')) return Document
  if (fileType.startsWith('text/')) return Document
  return Folder
}

const formatFileSize = (bytes: number) => {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

const formatDate = (dateString: string) => {
  return new Date(dateString).toLocaleString('zh-CN')
}

const refreshFiles = async () => {
  if (!props.projectId) return
  
  loading.value = true
  try {
    files.value = await networkService.getResourceMetadata(props.projectId)
    ElMessage.success('文件列表刷新成功')
  } catch (error) {
    ElMessage.error(`刷新文件列表失败: ${error}`)
  } finally {
    loading.value = false
  }
}

const downloadFile = async (file: ResourceMetadata) => {
  try {
    // 获取下载URL
    const downloadResponse = await networkService.getDownloadUrl(file.fileId)
    if (!downloadResponse.success) {
      throw new Error(downloadResponse.message)
    }

    // 下载文件
    const blob = await networkService.downloadFile(downloadResponse.downloadUrl)
    
    // 创建下载链接
    const url = window.URL.createObjectURL(blob)
    const link = document.createElement('a')
    link.href = url
    link.download = file.filename
    document.body.appendChild(link)
    link.click()
    document.body.removeChild(link)
    window.URL.revokeObjectURL(url)
    
    ElMessage.success('文件下载成功')
  } catch (error) {
    ElMessage.error(`文件下载失败: ${error}`)
  }
}

const previewFileItem = async (file: ResourceMetadata) => {
  previewFile.value = file
  
  try {
    // 获取下载URL
    const downloadResponse = await networkService.getDownloadUrl(file.fileId)
    if (!downloadResponse.success) {
      throw new Error(downloadResponse.message)
    }

    // 下载文件
    const blob = await networkService.downloadFile(downloadResponse.downloadUrl)
    
    if (file.type.startsWith('image/')) {
      // 图片预览
      previewUrl.value = URL.createObjectURL(blob)
    } else if (file.type.startsWith('text/')) {
      // 文本预览
      previewContent.value = await blob.text()
    }
    
    showPreviewDialog.value = true
  } catch (error) {
    ElMessage.error(`文件预览失败: ${error}`)
  }
}

const deleteFile = async (file: ResourceMetadata) => {
  try {
    await ElMessageBox.confirm('确定要删除这个文件吗？', '确认删除', {
      type: 'warning'
    })
    // 这里需要调用删除文件的API，但接口文档中没有提供
    ElMessage.info('删除功能待实现')
  } catch {
    // 用户取消删除
  }
}

const uploadFile = () => {
  showUploadDialog.value = true
}

const handleFileChange = (file: any, fileList: any[]) => {
  // 文件选择处理
}

const confirmUpload = async () => {
  if (fileList.value.length === 0) {
    ElMessage.warning('请选择要上传的文件')
    return
  }

  uploading.value = true
  try {
    // 这里需要实现文件上传逻辑
    // 接口文档中没有提供上传API，所以这里只是模拟
    ElMessage.info('文件上传功能待实现')
    showUploadDialog.value = false
    fileList.value = []
  } catch (error) {
    ElMessage.error(`文件上传失败: ${error}`)
  } finally {
    uploading.value = false
  }
}

// 组件挂载时自动刷新文件列表
import { onMounted } from 'vue'
onMounted(() => {
  if (props.projectId) {
    refreshFiles()
  }
})
</script>

<style scoped>
.file-manager-container {
  padding: 16px;
  height: 100%;
  display: flex;
  flex-direction: column;
}

.file-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
  padding-bottom: 12px;
  border-bottom: 1px solid #e4e7ed;
}

.file-header h3 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.file-list {
  flex: 1;
  overflow: hidden;
}

.file-name {
  display: flex;
  align-items: center;
  gap: 8px;
}

.checksum {
  font-family: monospace;
  font-size: 12px;
  color: #909399;
  cursor: pointer;
}

.file-preview {
  max-height: 70vh;
  overflow: auto;
}

.image-preview {
  text-align: center;
}

.image-preview img {
  max-width: 100%;
  max-height: 60vh;
  object-fit: contain;
}

.text-preview {
  background: #f5f7fa;
  padding: 16px;
  border-radius: 4px;
}

.text-preview pre {
  margin: 0;
  white-space: pre-wrap;
  word-wrap: break-word;
  font-family: 'Courier New', monospace;
  font-size: 12px;
  line-height: 1.5;
}

.unsupported-preview {
  text-align: center;
  padding: 40px;
  color: #909399;
}

.unsupported-preview .el-icon {
  font-size: 48px;
  margin-bottom: 16px;
}

.unsupported-preview p {
  margin: 16px 0;
  font-size: 14px;
}
</style>