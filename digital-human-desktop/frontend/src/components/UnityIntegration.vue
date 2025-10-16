<template>
  <div class="unity-integration">
    <el-alert
      title="Unity3D 集成"
      description="这里将实现Unity3D模块的集成和管理功能"
      type="warning"
      show-icon
      :closable="false"
    />
    
    <div class="integration-content">
      <el-card header="Unity WebGL 构建管理" style="margin-top: 16px;">
        <el-button type="primary">
          <el-icon><Upload /></el-icon>
          上传Unity构建
        </el-button>
        <el-button type="success">
          <el-icon><VideoPlay /></el-icon>
          预览Unity场景
        </el-button>
        <el-button type="info">
          <el-icon><Setting /></el-icon>
          Unity设置
        </el-button>
      </el-card>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Upload, VideoPlay, Setting } from '@element-plus/icons-vue'
</script>

<style scoped>
.unity-integration {
  padding: 16px;
}

.integration-content {
  margin-top: 16px;
}
</style>
