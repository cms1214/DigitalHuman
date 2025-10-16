<template>
  <div class="login-container">
    <el-card class="login-card">
      <template #header>
        <div class="card-header">
          <h2>数字人系统登录</h2>
        </div>
      </template>
      <el-form :model="loginForm" :rules="loginRules" ref="loginFormRef" label-width="100px" @submit.prevent="handleLogin">
        <el-form-item label="用户名" prop="loginIdentifier">
          <el-input v-model="loginForm.loginIdentifier" placeholder="请输入用户名或手机号" prefix-icon="User" />
        </el-form-item>
        <el-form-item label="密码" prop="password">
          <el-input v-model="loginForm.password" type="password" placeholder="请输入密码" prefix-icon="Lock" show-password />
        </el-form-item>
        <el-form-item>
          <el-button type="primary" @click="handleLogin" :loading="loading" style="width: 100%">登录</el-button>
        </el-form-item>
      </el-form>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from "vue"
import { ElMessage } from "element-plus"
import { networkService } from "@/utils/network-service"
import type { LoginRequest } from "@/utils/network-service"

const emit = defineEmits<{ loginSuccess: [data: { accessToken: string; userId: string }] }>()
const loading = ref(false)
const loginFormRef = ref()

const loginForm = reactive<LoginRequest>({ loginIdentifier: "", password: "" })

const loginRules = {
  loginIdentifier: [{ required: true, message: "请输入用户名", trigger: "blur" }],
  password: [
    { required: true, message: "请输入密码", trigger: "blur" },
    { min: 6, message: "密码长度不能少于6位", trigger: "blur" }
  ]
}

const handleLogin = async () => {
  if (!loginFormRef.value) return
  try {
    await loginFormRef.value.validate()
    loading.value = true
    const response = await networkService.login(loginForm)
    ElMessage.success("登录成功")
    // 传递完整的登录数据
    emit("loginSuccess", { accessToken: response.accessToken, userId: response.userId })
  } catch (error) {
    ElMessage.error(`登录失败: ${error}`)
  } finally {
    loading.value = false
  }
}
</script>

<style scoped>
.login-container { 
  display: flex; 
  justify-content: center; 
  align-items: center; 
  min-height: 100vh; 
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); 
}

.login-card { 
  width: 400px; 
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.1); 
}

.card-header { 
  text-align: center; 
}

.card-header h2 { 
  margin: 0; 
  color: #303133; 
  font-weight: 600; 
}
</style>