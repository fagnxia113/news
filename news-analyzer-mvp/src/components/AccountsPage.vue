<template>
  <div class="accounts-page">
    <div class="accounts-header">
      <div class="accounts-count">共 {{ accounts.length }} 个账号</div>
      <div v-if="statusMessage" class="status-message">{{ statusMessage }}</div>
    </div>
    
    <div class="accounts-table">
      <table>
        <thead>
          <tr>
            <th>ID</th>
            <th>用户名</th>
            <th>状态</th>
            <th>更新时间</th>
            <th>操作</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="account in accounts" :key="account.id">
            <td class="account-id">{{ account.vid }}</td>
            <td class="account-name">{{ account.name }}</td>
            <td>
              <span class="status-chip" :class="statusClass(account.status)">
                {{ statusText(account.status) }}
              </span>
              <span v-if="account.is_banned" class="status-chip status-banned" title="账号被封禁">
                小黑屋
              </span>
            </td>
            <td class="update-time">{{ formatTime(account.updated_at) }}</td>
            <td class="actions">
              <select 
                class="status-dropdown" 
                :value="account.status"
                @change="updateAccountStatus(account.id, $event)"
              >
                <option value="1">启用</option>
                <option value="2">禁用</option>
                <option value="0">失效</option>
              </select>
              <button 
                v-if="account.status === 0" 
                class="btn btn-primary btn-small" 
                @click="unbanAccount(account.id)"
                title="解封账号"
              >
                解封
              </button>
              <button class="btn btn-danger btn-small" @click="deleteAccount(account.id)">删除</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <!-- 登录对话框 -->
    <div v-if="localShowLoginModal" class="modal-overlay" @click="localShowLoginModal = false">
      <div class="modal" @click.stop>
        <div class="modal-header">
          <div class="modal-title">添加微信账号</div>
          <button class="modal-close" @click="localShowLoginModal = false">×</button>
        </div>
        <div class="modal-body">
          <div v-if="loginQRCode" class="qr-code">
            <div class="qr-image-container">
              <img 
                :src="`https://api.qrserver.com/v1/create-qr-code/?size=200x200&data=${encodeURIComponent(loginQRCode.scan_url)}`" 
                alt="登录二维码"
                @load="onImageLoad"
                @error="onImageError"
              />
              <div v-if="imageLoading" class="image-loading">加载中...</div>
              <div v-if="imageError" class="image-error">图片加载失败</div>
            </div>
            <div class="login-status">{{ loginStatusText }}</div>
            <div v-if="countdown > 0" class="countdown">
              二维码将在 {{ countdown }} 秒后过期
            </div>
          </div>
          <div v-else class="loading">加载二维码中...</div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { WeChatAccount, LoginQRCode } from '../types'

const props = defineProps<{
  showLoginModal: boolean
}>()

const emit = defineEmits<{
  'close-login-modal': []
}>()

const accounts = ref<WeChatAccount[]>([])
const localShowLoginModal = ref(false)
const loginQRCode = ref<LoginQRCode | null>(null)
const loginStatusText = ref('请使用微信扫描二维码')
const countdown = ref(120)
const imageLoading = ref(true)
const imageError = ref(false)
const statusMessage = ref('')

let pollingTimer: number | null = null
let countdownTimer: number | null = null

onMounted(() => {
  loadAccounts()
})

onUnmounted(() => {
  stopPolling()
})

// 监听props变化
watch(() => props.showLoginModal, (newValue) => {
  localShowLoginModal.value = newValue
  if (newValue) {
    startLogin()
  }
})

// 监听本地modal状态变化
watch(localShowLoginModal, (newValue) => {
  if (!newValue) {
    emit('close-login-modal')
  }
})

const loadAccounts = async () => {
  try {
    accounts.value = await invoke<WeChatAccount[]>('get_all_accounts')
  } catch (error) {
    console.error('加载账号失败:', error)
  }
}

const startLogin = async () => {
  try {
    console.log('开始获取登录二维码...')
    const result = await invoke<LoginQRCode>('get_login_qrcode')
    console.log('获取到的二维码数据:', result)
    loginQRCode.value = result
    startPolling()
    startCountdown()
  } catch (error) {
    console.error('获取二维码失败:', error)
    loginStatusText.value = `获取二维码失败: ${error}`
    // 不要让错误导致应用崩溃
  }
}

const startPolling = () => {
  if (!loginQRCode.value) return
  
  pollingTimer = setInterval(async () => {
    // 检查轮询是否已经被停止
    if (!pollingTimer) return
    
    try {
      const result = await invoke('check_login_status', { uuid: loginQRCode.value!.uuid })
      
      if (result) {
        loginStatusText.value = '登录成功！正在保存账号...'
        stopPolling()
        
        try {
          // 保存账号到数据库
          const savedAccount = await invoke('save_wechat_account', { loginResult: result })
          console.log('账号保存成功:', savedAccount)
          
          loginStatusText.value = '账号保存成功！'
          
          // 重新加载账号列表
          await loadAccounts()
          
          setTimeout(() => {
            localShowLoginModal.value = false
            loginQRCode.value = null
          }, 1000)
        } catch (saveError) {
          console.error('保存账号失败:', saveError)
          loginStatusText.value = `保存账号失败: ${saveError}`
        }
      }
    } catch (error) {
      // 检查轮询是否已经被停止
      if (!pollingTimer) return
      console.error('检查登录状态失败:', error)
    }
  }, 2000)
}

const stopPolling = () => {
  if (pollingTimer) {
    clearInterval(pollingTimer)
    pollingTimer = null
  }
  if (countdownTimer) {
    clearInterval(countdownTimer)
    countdownTimer = null
  }
}

const startCountdown = () => {
  countdown.value = 120
  
  countdownTimer = setInterval(() => {
    countdown.value--
    
    if (countdown.value <= 0) {
      loginStatusText.value = '二维码已过期，请重新获取'
      stopPolling()
    }
  }, 1000)
}

const statusClass = (status: number) => {
  const classes = {
    1: 'status-enabled',
    2: 'status-disabled',
    0: 'status-invalid'
  }
  return classes[status as keyof typeof classes] || 'status-invalid'
}

const statusText = (status: number) => {
  const texts = {
    1: '启用',
    2: '禁用',
    0: '失效'
  }
  return texts[status as keyof typeof texts] || '未知'
}

const formatTime = (time: string) => {
  return new Date(time).toLocaleString('zh-CN')
}

const updateAccountStatus = async (accountId: string, event: Event) => {
  const target = event.target as HTMLSelectElement
  const newStatus = parseInt(target.value)
  const oldStatus = accounts.value.find(a => a.id === accountId)?.status
  
  try {
    await invoke('update_account_status', { accountId, status: newStatus })
    await loadAccounts()
    console.log(`账号状态已从 ${oldStatus} 更新为 ${newStatus}`)
    
    // 显示成功消息
    const statusTextMap = { 1: '启用', 2: '禁用', 0: '失效' }
    statusMessage.value = `账号状态已更新为${statusTextMap[newStatus as keyof typeof statusTextMap]}`
    setTimeout(() => {
      statusMessage.value = ''
    }, 3000)
  } catch (error) {
    console.error('更新账号状态失败:', error)
    // 恢复原状态
    target.value = String(oldStatus)
    
    // 显示错误消息
    statusMessage.value = '状态更新失败'
    setTimeout(() => {
      statusMessage.value = ''
    }, 3000)
  }
}

const deleteAccount = async (accountId: string) => {
  if (confirm('确定要删除此账号吗？')) {
    try {
      await invoke('delete_account', { accountId })
      await loadAccounts()
      
      // 显示成功消息
      statusMessage.value = '账号删除成功'
      setTimeout(() => {
        statusMessage.value = ''
      }, 3000)
    } catch (error) {
      console.error('删除账号失败:', error)
      
      // 显示错误消息
      statusMessage.value = '账号删除失败'
      setTimeout(() => {
        statusMessage.value = ''
      }, 3000)
    }
  }
}

// 监听登录对话框
const openLoginModal = () => {
  localShowLoginModal.value = true
  startLogin()
}

const closeLoginModal = () => {
  localShowLoginModal.value = false
  stopPolling()
}

const onImageLoad = () => {
  console.log('二维码图片加载成功')
  imageLoading.value = false
  imageError.value = false
}

const onImageError = () => {
  console.error('二维码图片加载失败')
  imageLoading.value = false
  imageError.value = true
}

const unbanAccount = async (accountId: string) => {
  if (confirm('确定要解封此账号吗？这将移除黑名单记录并启用账号。')) {
    try {
      const result = await invoke<string>('unban_account', { accountId })
      await loadAccounts()
      
      // 显示成功消息
      statusMessage.value = result
      setTimeout(() => {
        statusMessage.value = ''
      }, 3000)
    } catch (error) {
      console.error('解封账号失败:', error)
      
      // 显示错误消息
      statusMessage.value = '解封账号失败'
      setTimeout(() => {
        statusMessage.value = ''
      }, 3000)
    }
  }
}
</script>

<style scoped>
.accounts-page {
  background: white;
  border-radius: 12px;
  padding: 20px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
  border: 1px solid #f0f0f0;
  min-height: calc(100vh - 140px);
}

.accounts-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
  background: #f8f9fa;
  padding: 16px 20px;
  border-radius: 8px;
  border: 1px solid #e9ecef;
}

.accounts-count {
  font-size: 14px;
  font-weight: 600;
  color: #2c3e50;
  display: flex;
  align-items: center;
  gap: 6px;
}

.accounts-count::before {
  content: '👥';
  font-size: 16px;
}

.status-message {
  font-size: 12px;
  color: #28a745;
  background: #d4edda;
  padding: 8px 12px;
  border-radius: 6px;
  border: 1px solid #c3e6cb;
  font-weight: 500;
}

@keyframes slideIn {
  from {
    opacity: 0;
    transform: translateY(-10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.btn {
  padding: 6px 12px;
  border: none;
  border-radius: 6px;
  cursor: pointer;
  font-size: 11px;
  font-weight: 500;
  transition: all 0.2s ease;
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.btn-primary {
  background: #667eea;
  color: white;
}

.btn-primary:hover {
  background: #5a6fd8;
}

.btn-small {
  padding: 4px 8px;
  font-size: 10px;
}

.btn-danger {
  background: #dc3545;
  color: white;
}

.btn-danger:hover {
  background: #c82333;
}

.accounts-table {
  background: white;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid #e9ecef;
}

.accounts-table table {
  width: 100%;
  border-collapse: collapse;
}

.accounts-table th {
  background: #f8f9fa;
  padding: 12px 16px;
  text-align: left;
  font-weight: 600;
  color: #2c3e50;
  border-bottom: 1px solid #e9ecef;
  font-size: 12px;
}

.accounts-table td {
  padding: 12px 16px;
  border-bottom: 1px solid #f0f0f0;
  vertical-align: middle;
}

.accounts-table tr {
  transition: all 0.2s ease;
}

.accounts-table tr:hover {
  background: #f8f9fa;
}

.account-id {
  font-family: 'SF Mono', Monaco, 'Cascadia Code', 'Roboto Mono', Consolas, monospace;
  font-size: 11px;
  color: #6c757d;
  background: #f8f9fa;
  padding: 2px 6px;
  border-radius: 4px;
  display: inline-block;
}

.account-name {
  font-weight: 600;
  color: #2c3e50;
  font-size: 13px;
}

.status-chip {
  display: inline-block;
  padding: 4px 8px;
  border-radius: 12px;
  font-size: 10px;
  font-weight: 600;
  text-transform: uppercase;
  margin-right: 4px;
}

.status-enabled {
  background: #28a745;
  color: white;
}

.status-disabled {
  background: #ffc107;
  color: #212529;
}

.status-invalid {
  background: #dc3545;
  color: white;
}

.status-banned {
  background: #6f42c1;
  color: white;
  margin-left: 4px;
}

.update-time {
  color: #6c757d;
  font-size: 11px;
  font-family: 'SF Mono', Monaco, 'Cascadia Code', 'Roboto Mono', Consolas, monospace;
}

.actions {
  display: flex;
  gap: 6px;
  align-items: center;
  flex-wrap: wrap;
}

.status-dropdown {
  padding: 4px 8px;
  border: 1px solid #e9ecef;
  border-radius: 4px;
  font-size: 11px;
  background: white;
  cursor: pointer;
  transition: all 0.2s ease;
}

.status-dropdown:hover {
  border-color: #667eea;
}

.status-dropdown:focus {
  outline: none;
  border-color: #667eea;
  box-shadow: 0 0 0 2px rgba(102, 126, 234, 0.1);
}

/* 登录对话框 */
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.modal {
  background: white;
  border-radius: 12px;
  width: 90%;
  max-width: 400px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
  overflow: hidden;
}

.modal-header {
  padding: 20px 24px;
  border-bottom: 1px solid #e9ecef;
  background: #f8f9fa;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.modal-title {
  font-size: 16px;
  font-weight: 600;
  color: #2c3e50;
  margin: 0;
}

.modal-close {
  background: none;
  border: none;
  font-size: 20px;
  cursor: pointer;
  color: #6c757d;
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  transition: all 0.2s ease;
}

.modal-close:hover {
  background: #f8f9fa;
  color: #dc3545;
}

.modal-body {
  padding: 24px;
  text-align: center;
}

.qr-code {
  display: flex;
  flex-direction: column;
  align-items: center;
}

.qr-image-container {
  position: relative;
  width: 180px;
  height: 180px;
  margin: 0 auto 16px;
  border-radius: 8px;
  overflow: hidden;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  background: white;
  border: 1px solid #e9ecef;
}

.qr-code img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.image-loading,
.image-error {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: white;
  font-size: 12px;
  font-weight: 500;
}

.image-loading {
  color: #667eea;
}

.image-error {
  color: #dc3545;
}

.login-status {
  font-size: 14px;
  color: #495057;
  margin-bottom: 8px;
  font-weight: 500;
  line-height: 1.4;
}

.countdown {
  font-size: 12px;
  color: #6c757d;
  font-weight: 500;
  padding: 6px 12px;
  background: #fff3cd;
  border-radius: 12px;
  display: inline-block;
  border: 1px solid #ffeaa7;
}

.loading {
  padding: 40px 20px;
  color: #6c757d;
  font-size: 14px;
  font-weight: 500;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
}

.loading::before {
  content: '';
  width: 16px;
  height: 16px;
  border: 2px solid #e9ecef;
  border-top: 2px solid #667eea;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

/* 响应式设计 */
@media (max-width: 768px) {
  .accounts-page {
    padding: 16px;
    border-radius: 12px;
  }
  
  .accounts-header {
    flex-direction: column;
    gap: 16px;
    align-items: stretch;
  }
  
  .accounts-table {
    overflow-x: auto;
  }
  
  .accounts-table th,
  .accounts-table td {
    padding: 12px 16px;
    font-size: 13px;
  }
  
  .actions {
    flex-direction: column;
    gap: 6px;
    align-items: stretch;
  }
  
  .modal {
    width: 95%;
    margin: 20px;
  }
  
  .modal-header,
  .modal-body {
    padding: 20px;
  }
  
  .qr-image-container {
    width: 180px;
    height: 180px;
  }
}
</style>
