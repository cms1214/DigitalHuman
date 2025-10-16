<template>
  <div class="digital-human-config">
    <el-alert
      title="数字人配置"
      description="这里将实现数字人的各项配置功能"
      type="success"
      show-icon
      :closable="false"
    />
    
    <el-form :model="config" label-width="120px" style="margin-top: 20px;">
      <el-form-item label="角色名称">
        <el-input v-model="config.name" placeholder="请输入角色名称" />
      </el-form-item>
      
      <el-form-item label="模型ID">
        <el-input v-model="config.modelID" placeholder="数字人模型ID" />
      </el-form-item>
      
      <el-form-item label="角色ID">
        <el-input v-model="config.role_id" placeholder="角色ID" />
      </el-form-item>
      
      <el-form-item label="大模型ID">
        <el-input v-model="config.llm_id" placeholder="大模型AgentID" />
      </el-form-item>
      
      <el-form-item label="知识库ID">
        <el-input v-model="config.rag_id" placeholder="知识库ID" />
      </el-form-item>
      
      <el-form-item label="声音ID">
        <el-input v-model="config.speakerId" placeholder="声音ID" />
      </el-form-item>
    </el-form>
  </div>
</template>

<script setup lang="ts">
import type { DigitalHumanConfig } from '@/types/page-config'

interface Props {
  config: DigitalHumanConfig
}

defineProps<Props>()
</script>

<style scoped>
.digital-human-config {
  padding: 16px;
}
</style>
