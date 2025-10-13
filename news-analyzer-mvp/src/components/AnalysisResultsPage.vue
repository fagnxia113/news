<template>
  <div class="analysis-results-page">
    <!-- 页面头部 -->
    <div class="page-header">
      <div class="header-content">
        <div class="header-text">
          <h1 class="page-title">📊 智能分析结果</h1>
          <p class="page-subtitle">查看AI分析的新闻结果和统计数据</p>
        </div>
        <div class="header-stats">
          <div class="stat-card">
            <div class="stat-number">{{ analyzedNews.length }}</div>
            <div class="stat-label">总结果</div>
          </div>
          <div class="stat-card">
            <div class="stat-number">{{ selectedNews.length }}</div>
            <div class="stat-label">已选中</div>
          </div>
        </div>
      </div>
      <div class="header-actions">
        <button class="btn btn-secondary" @click="refreshResults">
          <span class="btn-icon">🔄</span>
          刷新结果
        </button>
        <button class="btn btn-primary" @click="toggleSelectAll" :disabled="analyzedNews.length === 0">
          <span class="btn-icon">{{ allSelected ? '☑️' : '⬜' }}</span>
          {{ allSelected ? '取消全选' : '全选' }}
        </button>
        <button class="btn btn-danger" @click="deleteSelected" :disabled="selectedNews.length === 0">
          <span class="btn-icon">🗑️</span>
          删除选中 ({{ selectedNews.length }})
        </button>
      </div>
    </div>

    <!-- 筛选器 -->
    <div class="filters-section">
      <div class="filters-header">
        <h3 class="filters-title">🔍 筛选条件</h3>
        <div class="filters-actions">
          <button class="btn btn-sm btn-secondary" @click="applyFilters">
            应用筛选
          </button>
          <button class="btn btn-sm btn-outline" @click="clearFilters">
            清除筛选
          </button>
        </div>
      </div>
      <div class="filter-row">
        <div class="filter-group">
          <label class="filter-label">置信度范围</label>
          <div class="confidence-range">
            <input 
              type="number" 
              v-model.number="filters.minConfidence" 
              min="0" 
              max="100" 
              step="5"
              placeholder="最小"
              class="confidence-input"
            />
            <span class="range-separator">-</span>
            <input 
              type="number" 
              v-model.number="filters.maxConfidence" 
              min="0" 
              max="100" 
              step="5"
              placeholder="最大"
              class="confidence-input"
            />
            <span class="confidence-unit">%</span>
          </div>
        </div>
        
        <div class="filter-group">
          <label class="filter-label">行业类型</label>
          <select v-model="filters.industryType" class="filter-select">
            <option value="">全部行业</option>
            <option v-for="type in uniqueIndustryTypes" :key="type" :value="type">
              {{ type }}
            </option>
          </select>
        </div>
        
        <div class="filter-group">
          <label class="filter-label">新闻类型</label>
          <select v-model="filters.newsType" class="filter-select">
            <option value="">全部类型</option>
            <option v-for="type in uniqueNewsTypes" :key="type" :value="type">
              {{ type }}
            </option>
          </select>
        </div>
        
        <div class="filter-group">
          <label class="filter-label">分析日期</label>
          <input 
            type="date" 
            v-model="filters.analyzeDate" 
            class="filter-date"
          />
        </div>
      </div>
    </div>

    <!-- 分析任务状态 -->
    <div v-if="currentTask" class="task-status-card">
      <div class="task-header">
        <div class="task-title">
          <span class="task-icon">🚀</span>
          分析任务进行中
        </div>
        <div class="task-id">#{{ currentTask.id.slice(0, 8) }}...</div>
      </div>
      <div class="task-progress">
        <div class="progress-info">
          <div class="progress-text">
            {{ currentTask.processed_articles }} / {{ currentTask.total_articles }} 篇文章
          </div>
          <div class="progress-stats">
            <span class="success-count">✅ {{ currentTask.success_count }}</span>
            <span class="failed-count">❌ {{ currentTask.failed_count }}</span>
          </div>
        </div>
        <div class="progress-bar">
          <div 
            class="progress-fill" 
            :style="{ width: `${progressPercentage}%` }"
          ></div>
        </div>
      </div>
      <div class="task-status-badge" :class="currentTask.status">
        {{ getStatusText(currentTask.status) }}
      </div>
    </div>

    <!-- 分析结果列表 -->
    <div class="results-content">
      <div v-if="analyzedNews.length === 0" class="empty-state">
        <div class="empty-icon">📊</div>
        <div class="empty-title">暂无分析结果</div>
        <div class="empty-description">
          请先在文章页面选择文章并开始分析，AI将为您提取关键信息
        </div>
        <button class="btn btn-primary" @click="switchToArticles">
          前往文章页面
        </button>
      </div>

      <div v-else class="results-grid">
        <div v-for="news in filteredNews" :key="news.id" class="result-card" :class="{ 'selected': selectedNews.includes(news.id) }">
          <div class="card-header">
            <div class="card-checkbox">
              <input 
                type="checkbox" 
                :checked="selectedNews.includes(news.id)"
                @change="toggleNewsSelection(news.id)"
                class="news-checkbox"
              />
            </div>
            <div class="card-title">
              <h3>
                <a :href="news.original_url" target="_blank" class="title-link">{{ news.title }}</a>
              </h3>
            </div>
            <div class="card-confidence">
              <div class="confidence-value">{{ (news.confidence * 100).toFixed(1) }}%</div>
              <div class="confidence-label">置信度</div>
            </div>
          </div>
          
          <div class="card-tags">
            <div class="tag-group">
              <span class="tag-label">行业:</span>
              <div class="tag-list">
                <span v-for="tag in news.industry_type.split(',')" :key="tag" class="tag industry-tag">
                  {{ tag.trim() }}
                </span>
              </div>
            </div>
            <div class="tag-group">
              <span class="tag-label">类型:</span>
              <div class="tag-list">
                <span v-for="tag in news.news_type.split(',')" :key="tag" class="tag news-tag">
                  {{ tag.trim() }}
                </span>
              </div>
            </div>
          </div>
          
          <div class="card-summary">
            <div class="summary-header">
              <span class="summary-icon">📝</span>
              <span class="summary-title">内容摘要</span>
            </div>
            <p class="summary-text">{{ news.summary }}</p>
          </div>
          
          <div class="card-footer">
            <div class="card-time">
              <span class="time-icon">🕒</span>
              {{ formatTime(news.analyzed_at) }}
            </div>
            <div class="card-actions">
              <a :href="news.original_url" target="_blank" class="action-btn">
                <span class="action-icon">🔗</span>
                查看原文
              </a>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, computed, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { AnalysisTask, AnalyzedNews, IndustryType, NewsType } from '../types'

const currentTask = ref<AnalysisTask | null>(null)
const analyzedNews = ref<AnalyzedNews[]>([])
const filteredNews = ref<AnalyzedNews[]>([])
const selectedNews = ref<string[]>([])

// 筛选器状态
const filters = ref({
  minConfidence: 0,
  maxConfidence: 100,
  industryType: '',
  newsType: '',
  analyzeDate: ''
})

// 获取唯一的行业类型和新闻类型
const uniqueIndustryTypes = computed(() => {
  const types = new Set((analyzedNews.value || []).map(news => news.industry_type))
  return Array.from(types).sort()
})

const uniqueNewsTypes = computed(() => {
  const types = new Set((analyzedNews.value || []).map(news => news.news_type))
  return Array.from(types).sort()
})

const progressPercentage = computed(() => {
  if (!currentTask.value) return 0
  return (currentTask.value.processed_articles / currentTask.value.total_articles) * 100
})

const allSelected = computed(() => {
  return analyzedNews.value.length > 0 && selectedNews.value.length === analyzedNews.value.length
})

// 实时进度更新
let progressUpdateInterval: NodeJS.Timeout | null = null

const startProgressUpdate = () => {
  stopProgressUpdate() // 先停止之前的定时器
  progressUpdateInterval = setInterval(async () => {
    if (currentTask.value && currentTask.value.status === 'running') {
      try {
        const task = await invoke<AnalysisTask>('get_analysis_task', { taskId: currentTask.value.id })
        currentTask.value = task
        // 如果任务完成，停止更新并加载结果
        if (task.status === 'completed' || task.status === 'failed') {
          stopProgressUpdate()
          await loadResults()
        }
      } catch (error) {
        console.error('更新任务状态失败:', error)
        // 如果任务不存在，停止更新
        if ((error as string).toString().includes('分析任务不存在')) {
          stopProgressUpdate()
        }
      }
    }
  }, 3000) // 每3秒更新一次
}

const stopProgressUpdate = () => {
  if (progressUpdateInterval) {
    clearInterval(progressUpdateInterval)
    progressUpdateInterval = null
  }
}

// 监听当前任务变化
watch(currentTask, (newTask) => {
  if (newTask && newTask.status === 'running') {
    startProgressUpdate()
  } else {
    stopProgressUpdate()
  }
})

onMounted(async () => {
  // 直接加载任务和结果，不再需要类型数据
  await loadLatestTask()
  await loadResults()
})

onUnmounted(() => {
  stopProgressUpdate()
})

const loadLatestTask = async () => {
  try {
    // 获取所有分析任务，取最新的一个
    const tasks = await invoke<AnalysisTask[]>('get_analysis_tasks')
    const latestTask = tasks.length > 0 ? tasks[0] : null
    currentTask.value = latestTask
    if (latestTask) {
      // 如果任务还在运行中，定期更新状态
      if (latestTask.status === 'running') {
        setTimeout(loadLatestTask, 2000)
      }
    }
  } catch (error) {
    console.error('获取分析任务失败:', error)
  }
}

const loadResults = async () => {
  try {
    console.log('开始加载所有分析结果...')
    // 获取所有分析结果，而不仅仅是当前任务的
    const results = await invoke<AnalyzedNews[]>('get_all_analyzed_news', {
      limit: 500
    })
    console.log('获取到的分析结果数量:', results.length)
    analyzedNews.value = results
  } catch (error) {
    console.error('获取分析结果失败:', error)
    alert('获取分析结果失败: ' + error)
  }
}

const refreshResults = () => {
  loadLatestTask()
  loadResults()
}

const clearResults = async () => {
  if (!currentTask.value) return

  try {
    await invoke('clear_all_analyzed_news')
    analyzedNews.value = []
    alert('分析结果已清空')
  } catch (error) {
    console.error('清空分析结果失败:', error)
    alert('清空失败: ' + error)
  }
}


const getStatusText = (status: string) => {
  const statusMap: Record<string, string> = {
    pending: '等待中',
    running: '分析中',
    completed: '已完成',
    failed: '失败'
  }
  return statusMap[status] || status
}

const deleteNews = async (newsId: string) => {
  if (!confirm('确定要删除这条分析结果吗？')) {
    return
  }

  try {
    await invoke('delete_analyzed_news', { newsId })
    // 从本地数组中移除该条目
    const index = analyzedNews.value.findIndex(news => news.id === newsId)
    if (index > -1) {
      analyzedNews.value.splice(index, 1)
    }
    alert('分析结果已删除')
  } catch (error) {
    console.error('删除分析结果失败:', error)
    alert('删除失败: ' + error)
  }
}

const toggleSelectAll = () => {
  if (allSelected.value) {
    // 取消全选
    selectedNews.value = []
  } else {
    // 全选
    selectedNews.value = analyzedNews.value.map(news => news.id)
  }
}

const deleteSelected = async () => {
  if (selectedNews.value.length === 0) {
    return
  }

  if (!confirm(`确定要删除选中的 ${selectedNews.value.length} 条分析结果吗？`)) {
    return
  }

  try {
    await invoke('delete_multiple_analyzed_news', { newsIds: selectedNews.value })
    
    // 从本地数组中移除已删除的条目
    analyzedNews.value = analyzedNews.value.filter(news => !selectedNews.value.includes(news.id))
    
    // 清空选中状态
    selectedNews.value = []
    
    alert(`成功删除分析结果`)
  } catch (error) {
    console.error('批量删除分析结果失败:', error)
    alert('删除失败: ' + error)
  }
}

const toggleNewsSelection = (newsId: string) => {
  const index = selectedNews.value.indexOf(newsId)
  if (index > -1) {
    // 取消选中
    selectedNews.value.splice(index, 1)
  } else {
    // 选中
    selectedNews.value.push(newsId)
  }
}

// 筛选方法
const applyFilters = () => {
  filteredNews.value = analyzedNews.value.filter(news => {
    const confidence = news.confidence * 100
    
    // 置信度筛选
    if (confidence < filters.value.minConfidence || confidence > filters.value.maxConfidence) {
      return false
    }
    
    // 行业类型筛选
    if (filters.value.industryType && !news.industry_type.includes(filters.value.industryType)) {
      return false
    }
    
    // 新闻类型筛选
    if (filters.value.newsType && !news.news_type.includes(filters.value.newsType)) {
      return false
    }
    
    // 完成时间筛选
    if (filters.value.analyzeDate) {
      const newsDate = new Date(news.analyzed_at).toISOString().split('T')[0]
      if (newsDate !== filters.value.analyzeDate) {
        return false
      }
    }
    
    return true
  })
}

// 清除筛选
const clearFilters = () => {
  filters.value = {
    minConfidence: 0,
    maxConfidence: 100,
    industryType: '',
    newsType: '',
    analyzeDate: ''
  }
  filteredNews.value = [...analyzedNews.value]
}

// 格式化时间
const formatTime = (timeStr: string) => {
  try {
    const date = new Date(timeStr)
    const now = new Date()
    const diff = now.getTime() - date.getTime()
    
    if (diff < 60000) { // 小于1分钟
      return '刚刚'
    } else if (diff < 3600000) { // 小于1小时
      return `${Math.floor(diff / 60000)}分钟前`
    } else if (diff < 86400000) { // 小于1天
      return `${Math.floor(diff / 3600000)}小时前`
    } else {
      return date.toLocaleDateString('zh-CN')
    }
  } catch {
    return timeStr
  }
}

// 切换到文章页面
const switchToArticles = () => {
  // 这里可以添加页面切换逻辑
  console.log('切换到文章页面')
  // 实际项目中可能需要使用路由或事件总线
}

// 监听原始数据变化，自动更新筛选结果
watch(analyzedNews, () => {
  filteredNews.value = [...analyzedNews.value]
}, { immediate: true })
</script>

<style scoped>
.analysis-results-page {
  background: transparent;
  padding: 0;
  min-height: 100vh;
  position: relative;
  z-index: 1;
}

/* 页面头部 */
.page-header {
  background: white;
  border-radius: 12px;
  padding: 20px 24px;
  margin-bottom: 20px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
  border: 1px solid #f0f0f0;
}

.header-content {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 24px;
}

.header-text {
  flex: 1;
}

.page-title {
  font-size: 20px;
  font-weight: 600;
  color: #2c3e50;
  margin-bottom: 4px;
}

.page-subtitle {
  font-size: 14px;
  color: #6c757d;
  font-weight: 500;
}

.header-stats {
  display: flex;
  gap: 12px;
}

.stat-card {
  background: #f8f9fa;
  border-radius: 8px;
  padding: 12px 16px;
  text-align: center;
  min-width: 60px;
  border: 1px solid #e9ecef;
}

.stat-number {
  font-size: 18px;
  font-weight: 600;
  color: #495057;
  margin-bottom: 2px;
}

.stat-label {
  font-size: 11px;
  color: #6c757d;
  font-weight: 500;
}

.header-actions {
  display: flex;
  gap: 12px;
}

/* 按钮样式 */
.btn {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  transition: all 0.2s ease;
  display: flex;
  align-items: center;
  gap: 6px;
}

.btn-icon {
  font-size: 14px;
}

.btn-primary {
  background: #667eea;
  color: white;
}

.btn-primary:hover {
  background: #5a6fd8;
}

.btn-secondary {
  background: white;
  color: #6c757d;
  border: 1px solid #e9ecef;
}

.btn-secondary:hover {
  background: #f8f9fa;
  border-color: #dee2e6;
}

.btn-danger {
  background: #dc3545;
  color: white;
}

.btn-danger:hover {
  background: #c82333;
}

.btn-sm {
  padding: 6px 12px;
  font-size: 12px;
}

.btn-outline {
  background: transparent;
  color: #6c757d;
  border: 1px solid #e9ecef;
}

.btn-outline:hover {
  background: #f8f9fa;
  color: #495057;
}

.btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
  transform: none !important;
}

/* 筛选器样式 */
.filters-section {
  background: white;
  border-radius: 12px;
  padding: 20px;
  margin-bottom: 20px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
  border: 1px solid #f0f0f0;
}

.filters-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.filters-title {
  font-size: 16px;
  font-weight: 600;
  color: #2c3e50;
  display: flex;
  align-items: center;
  gap: 6px;
}

.filters-actions {
  display: flex;
  gap: 8px;
}

.filter-row {
  display: flex;
  align-items: flex-end;
  gap: 20px;
  flex-wrap: wrap;
}

.filter-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 180px;
}

.filter-label {
  font-size: 13px;
  font-weight: 600;
  color: #495057;
  margin-bottom: 4px;
}

.confidence-range {
  display: flex;
  align-items: center;
  gap: 12px;
}

.confidence-input {
  width: 60px;
  padding: 6px 8px;
  border: 1px solid #e9ecef;
  border-radius: 6px;
  font-size: 13px;
  text-align: center;
  background: white;
  transition: all 0.2s ease;
}

.confidence-input:focus {
  outline: none;
  border-color: #667eea;
  box-shadow: 0 0 0 2px rgba(102, 126, 234, 0.1);
}

.range-separator {
  color: #6c757d;
  font-weight: 600;
  margin: 0 4px;
}

.confidence-unit {
  font-size: 12px;
  color: #6c757d;
  font-weight: 500;
}

.filter-select {
  padding: 6px 8px;
  border: 1px solid #e9ecef;
  border-radius: 6px;
  font-size: 13px;
  background: white;
  min-width: 120px;
  transition: all 0.2s ease;
}

.filter-select:focus {
  outline: none;
  border-color: #667eea;
  box-shadow: 0 0 0 2px rgba(102, 126, 234, 0.1);
}

.filter-date {
  padding: 6px 8px;
  border: 1px solid #e9ecef;
  border-radius: 6px;
  font-size: 13px;
  min-width: 120px;
  transition: all 0.2s ease;
}

.filter-date:focus {
  outline: none;
  border-color: #667eea;
  box-shadow: 0 0 0 2px rgba(102, 126, 234, 0.1);
}

/* 任务状态卡片 */
.task-status-card {
  background: white;
  border: 1px solid #e9ecef;
  border-radius: 12px;
  padding: 20px;
  margin-bottom: 20px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
}

.task-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.task-title {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 14px;
  font-weight: 600;
  color: #2c3e50;
}

.task-icon {
  font-size: 16px;
}

.task-id {
  font-size: 11px;
  color: #6c757d;
  font-family: 'Courier New', monospace;
  background: #f8f9fa;
  padding: 2px 6px;
  border-radius: 4px;
}

.task-progress {
  margin-bottom: 16px;
}

.progress-info {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.progress-text {
  font-size: 14px;
  color: #495057;
  font-weight: 500;
}

.progress-stats {
  display: flex;
  gap: 12px;
}

.success-count {
  color: #28a745;
  font-weight: 600;
}

.failed-count {
  color: #dc3545;
  font-weight: 600;
}

.progress-bar {
  width: 100%;
  height: 6px;
  background: #e9ecef;
  border-radius: 3px;
  overflow: hidden;
  margin-bottom: 8px;
}

.progress-fill {
  height: 100%;
  background: #667eea;
  transition: width 0.3s ease;
}

.task-status-badge {
  padding: 4px 12px;
  border-radius: 12px;
  font-size: 11px;
  font-weight: 600;
  text-align: center;
  position: absolute;
  top: 16px;
  right: 20px;
}

.task-status-badge.pending {
  background: #ffc107;
  color: #856404;
}

.task-status-badge.running {
  background: #17a2b8;
  color: white;
}

.task-status-badge.completed {
  background: #28a745;
  color: white;
}

.task-status-badge.failed {
  background: #dc3545;
  color: white;
}

@keyframes pulse {
  0%, 100% {
    opacity: 1;
  }
 50% {
    opacity: 0.7;
  }
}

/* 结果内容区域 */
.results-content {
  min-height: 400px;
  position: relative;
  z-index: 1;
}

.empty-state {
  text-align: center;
  padding: 80px 20px;
  color: #6c757d;
  position: relative;
  z-index: 1;
}

.empty-icon {
  font-size: 64px;
  margin-bottom: 24px;
  opacity: 0.3;
  filter: grayscale(100%);
}

.empty-title {
  font-size: 24px;
  margin-bottom: 12px;
  font-weight: 600;
  color: #495057;
}

.empty-description {
  font-size: 16px;
  color: #6c757d;
  max-width: 400px;
  margin: 0 auto;
  line-height: 1.6;
  margin-bottom: 32px;
}

/* 结果网格布局 */
.results-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(350px, 1fr));
  gap: 16px;
  align-items: start;
}

.result-card {
  background: white;
  border-radius: 12px;
  padding: 20px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
  border: 1px solid #f0f0f0;
  transition: all 0.2s ease;
}

.result-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.result-card.selected {
  border: 2px solid #667eea;
  background: rgba(102, 126, 234, 0.05);
}

/* 卡片头部 */
.card-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 16px;
  margin-bottom: 16px;
}

.card-checkbox {
  display: flex;
  align-items: center;
  padding: 8px;
}

.news-checkbox {
  width: 20px;
  height: 20px;
  cursor: pointer;
  accent-color: #667eea;
}

.card-title {
  flex: 1;
  margin-right: 16px;
}

.card-title h3 {
  font-size: 16px;
  font-weight: 600;
  color: #2c3e50;
  margin: 0;
  line-height: 1.4;
}

.title-link {
  color: #667eea;
  text-decoration: none;
  transition: color 0.3s ease;
  word-break: break-word;
}

.title-link:hover {
  color: #5a6fd8;
  text-decoration: underline;
}

.card-confidence {
  text-align: center;
  min-width: 80px;
}

.confidence-value {
  font-size: 16px;
  font-weight: 600;
  color: #667eea;
  margin-bottom: 2px;
}

.confidence-label {
  font-size: 12px;
  color: #6c757d;
  font-weight: 500;
}

/* 标签组 */
.card-tags {
  margin-bottom: 16px;
}

.tag-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.tag-label {
  font-size: 12px;
  font-weight: 600;
  color: #495057;
  margin-bottom: 4px;
}

.tag-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.tag {
  padding: 4px 10px;
  border-radius: 20px;
  font-size: 12px;
  font-weight: 500;
  transition: all 0.2s ease;
}

.industry-tag {
  background: #e3f2fd;
  color: #1976d2;
}

.news-tag {
  background: #f3e5f5;
  color: #7b1fa2;
}

.tag:hover {
  background: #e8eaf6;
}

/* 摘要 */
.card-summary {
  background: #f8f9fa;
  border-radius: 8px;
  padding: 12px;
  margin-bottom: 16px;
}

.summary-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
}

.summary-icon {
  font-size: 16px;
}

.summary-title {
  font-size: 14px;
  font-weight: 600;
  color: #495057;
}

.summary-text {
  font-size: 14px;
  line-height: 1.6;
  color: #495057;
  margin: 0;
}

/* 卡片底部 */
.card-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-top: 16px;
  border-top: 1px solid #e9ecef;
}

.card-time {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: #6c757d;
}

.time-icon {
  font-size: 14px;
}

.card-actions {
  display: flex;
  gap: 12px;
}

.action-btn {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 4px 8px;
  border-radius: 6px;
  background: #667eea;
  color: white;
  text-decoration: none;
  font-size: 11px;
  font-weight: 500;
  transition: all 0.2s ease;
}

.action-btn:hover {
  background: #5a6fd8;
}

.action-icon {
  font-size: 14px;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .page-header {
    flex-direction: column;
    gap: 20px;
    align-items: stretch;
  }
  
  .header-actions {
    width: 100%;
    justify-content: flex-end;
  }
  
  .filter-row {
    flex-direction: column;
    align-items: stretch;
    gap: 16px;
  }
  
  .results-grid {
    grid-template-columns: 1fr;
  }
  
  .card-header {
    flex-direction: column;
    gap: 12px;
  }
  
  .card-title {
    margin-right: 0;
  }
  
  .card-confidence {
    min-width: 60px;
  }
}

@media (max-width: 480px) {
  .page-header {
    padding: 20px;
  }
  
  .results-grid {
    grid-template-columns: 1fr;
    gap: 16px;
  }
  
  .card {
    padding: 20px;
  }
  
  .card-header {
    flex-direction: column;
    gap: 12px;
  }
  
  .card-title h3 {
    font-size: 16px;
  }
  
  .card-confidence {
    min-width: 50px;
  }
}

/* 动画效果 */
@keyframes fadeInUp {
  from {
    opacity: 0;
    transform: translateY(20px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.result-card {
  animation: fadeInUp 0.6s ease-out;
}

.result-card:nth-child(even) {
  animation-delay: 0.1s;
}

.result-card:nth-child(odd) {
  animation-delay: 0.2s;
}

/* 滚动条样式 */
::-webkit-scrollbar {
  width: 8px;
}

::-webkit-scrollbar-track {
  background: rgba(0, 0, 0, 0.05);
  border-radius: 4px;
}

::-webkit-scrollbar-thumb {
  background: linear-gradient(135deg, #667eea, #764ba2);
  border-radius: 4px;
}

::-webkit-scrollbar-thumb:hover {
  background: linear-gradient(135deg, #5a6fd8, #6a4190);
}
</style>
