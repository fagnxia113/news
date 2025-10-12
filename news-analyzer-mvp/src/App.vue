<template>
  <div class="app-container">
    <!-- 侧边栏 -->
    <div class="sidebar">
      <div class="sidebar-header">
        <div class="app-logo">📰 新闻分析器</div>
        <div class="app-version">v1.0.0</div>
      </div>
      <nav class="nav-menu">
        <div 
          class="nav-item" 
          :class="{ active: currentPage === 'accounts' }"
          @click="switchPage('accounts')"
        >
          <div class="nav-icon">👤</div>
          <span>账号管理</span>
        </div>
        <div 
          class="nav-item"
          :class="{ active: currentPage === 'feeds' }"
          @click="switchPage('feeds')"
        >
          <div class="nav-icon">📚</div>
          <span>订阅源</span>
        </div>
        <div 
          class="nav-item"
          :class="{ active: currentPage === 'analysis-results' }"
          @click="switchPage('analysis-results')"
        >
          <div class="nav-icon">📊</div>
          <span>分析结果</span>
        </div>
        <div 
          class="nav-item"
          :class="{ active: currentPage === 'settings' }"
          @click="switchPage('settings')"
        >
          <div class="nav-icon">⚙️</div>
          <span>设置</span>
        </div>
      </nav>
    </div>

    <!-- 主内容区 -->
    <div class="main-content">
      <!-- 顶部栏 -->
      <div class="top-bar">
        <div class="page-title">{{ pageTitle }}</div>
        <div class="top-actions">
          <button v-if="currentPage === 'accounts'" class="btn btn-primary" @click="openLoginModal">
            + 添加读书账号
          </button>
        </div>
      </div>

      <!-- 内容区域 -->
      <div class="content-area">
        <!-- 账号管理页面 -->
        <AccountsPage 
          v-if="currentPage === 'accounts'"
          :show-login-modal="showLoginModal"
          @close-login-modal="closeLoginModal"
        />

        <!-- 订阅源页面 -->
        <FeedsPage v-if="currentPage === 'feeds'" />


        <!-- 分析结果页面 -->
        <AnalysisResultsPage v-if="currentPage === 'analysis-results'" />

        <!-- 设置页面 -->
        <SettingsPage v-if="currentPage === 'settings'" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import AccountsPage from './components/AccountsPage.vue'
import FeedsPage from './components/FeedsPage.vue'
import SettingsPage from './components/SettingsPage.vue'
import AnalysisResultsPage from './components/AnalysisResultsPage.vue'

const currentPage = ref('accounts')
const showLoginModal = ref(false)

const pageTitle = computed(() => {
  const titles: Record<string, string> = {
    accounts: '账号管理',
    feeds: '订阅源管理',
    'analysis-results': '分析结果',
    settings: '设置'
  }
  return titles[currentPage.value] || '新闻分析器'
})

const switchPage = (page: string) => {
  currentPage.value = page
}

const openLoginModal = () => {
  showLoginModal.value = true
}

const closeLoginModal = () => {
  showLoginModal.value = false
}
</script>

<style scoped>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

.app-container {
  display: flex;
  height: 100vh;
  background: white;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'PingFang SC', 'Hiragino Sans GB', 'Microsoft YaHei', sans-serif;
}

/* 侧边栏 */
.sidebar {
  width: 260px;
  background: #2c3e50;
  color: white;
  display: flex;
  flex-direction: column;
}

.sidebar-header {
  padding: 20px;
  border-bottom: 1px solid #34495e;
  text-align: center;
}

.app-logo {
  font-size: 24px;
  font-weight: bold;
  margin-bottom: 5px;
}

.app-version {
  font-size: 12px;
  opacity: 0.7;
}

.nav-menu {
  flex: 1;
  padding: 20px 0;
}

.nav-item {
  padding: 12px 20px;
  cursor: pointer;
  transition: background 0.3s;
  display: flex;
  align-items: center;
  gap: 12px;
}

.nav-item:hover {
  background: #34495e;
}

.nav-item.active {
  background: #3498db;
}

.nav-icon {
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
}

/* 主内容区 */
.main-content {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.top-bar {
  height: 60px;
  background: white;
  border-bottom: 1px solid #e0e0e0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 24px;
}

.page-title {
  font-size: 20px;
  font-weight: 600;
}

.top-actions {
  display: flex;
  gap: 12px;
}

.btn {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  cursor: pointer;
  font-size: 14px;
  transition: all 0.3s;
}

.btn-primary {
  background: #3498db;
  color: white;
}

.btn-primary:hover {
  background: #2980b9;
}

.btn-secondary {
  background: #ecf0f1;
  color: #2c3e50;
}

.btn-secondary:hover {
  background: #bdc3c7;
}

/* 内容区域 */
.content-area {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  background: #f5f5f5;
}

/* 空状态 */
.empty-state {
  text-align: center;
  padding: 60px 20px;
  color: #666;
}

.empty-icon {
  font-size: 48px;
  margin-bottom: 16px;
  opacity: 0.5;
}

.empty-title {
  font-size: 18px;
  margin-bottom: 8px;
}

.empty-description {
  font-size: 14px;
  color: #999;
}
</style>
