<template>
  <div class="analysis-results-page">
    <div class="results-header">
      <h2>智能分析结果</h2>
      <div class="results-actions">
        <button class="btn btn-secondary" @click="refreshResults">
          🔄 刷新结果
        </button>
        <button class="btn btn-danger" @click="deleteSelected" :disabled="selectedNews.length === 0">
          🗑️ 删除选中 ({{ selectedNews.length }})
        </button>
        <button class="btn btn-secondary" @click="toggleSelectAll" :disabled="analyzedNews.length === 0">
          {{ allSelected ? '取消全选' : '全选' }}
        </button>
      </div>
    </div>

    <!-- 筛选器 -->
    <div class="filters-section">
      <div class="filter-row">
        <div class="filter-group">
          <label>置信度范围:</label>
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
            <span>-</span>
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
          <label>行业类型:</label>
          <select v-model="filters.industryType" class="filter-select">
            <option value="">全部</option>
            <option v-for="type in uniqueIndustryTypes" :key="type" :value="type">
              {{ type }}
            </option>
          </select>
        </div>
        
        <div class="filter-group">
          <label>新闻类型:</label>
          <select v-model="filters.newsType" class="filter-select">
            <option value="">全部</option>
            <option v-for="type in uniqueNewsTypes" :key="type" :value="type">
              {{ type }}
            </option>
          </select>
        </div>
        
        <div class="filter-group">
          <label>完成时间:</label>
          <input 
            type="date" 
            v-model="filters.analyzeDate" 
            class="filter-date"
          />
        </div>
        
        <button class="btn btn-secondary" @click="applyFilters">
          🔍 应用筛选
        </button>
        <button class="btn btn-secondary" @click="clearFilters">
          🔄 清除筛选
        </button>
      </div>
    </div>

    <!-- 分析任务状态 -->
    <div v-if="currentTask" class="task-status">
      <div class="task-info">
        <div class="task-title">分析任务 #{{ currentTask.id.slice(0, 8) }}...</div>
        <div class="task-progress">
          <div class="progress-bar">
            <div 
              class="progress-fill" 
              :style="{ width: `${progressPercentage}%` }"
            ></div>
          </div>
          <div class="progress-text">
            {{ currentTask.processed_articles }} / {{ currentTask.total_articles }} 篇文章
            (成功: {{ currentTask.success_count }}, 失败: {{ currentTask.failed_count }})
          </div>
        </div>
        <div class="task-status-badge" :class="currentTask.status">
          {{ getStatusText(currentTask.status) }}
        </div>
      </div>
    </div>

    <!-- 分析结果列表 -->
    <div class="results-content">
      <div v-if="analyzedNews.length === 0" class="empty-state">
        <div class="empty-icon">📊</div>
        <div class="empty-title">暂无分析结果</div>
        <div class="empty-description">
          请先在文章页面选择文章并开始分析
        </div>
      </div>

      <div v-else class="results-list">
        <div v-for="news in filteredNews" :key="news.id" class="result-item" :class="{ 'selected': selectedNews.includes(news.id) }">
          
          <div class="result-header">
            <div class="result-title-row">
              <input 
                type="checkbox" 
                :checked="selectedNews.includes(news.id)"
                @change="toggleNewsSelection(news.id)"
                class="news-checkbox"
              />
              <h3 class="result-title">
                <a :href="news.original_url" target="_blank" class="title-link">{{ news.title }}</a>
              </h3>
            </div>
            <div class="result-meta">
              <span class="confidence">置信度: {{ (news.confidence * 100).toFixed(1) }}%</span>
              <span class="industry-type">{{ news.industry_type }}</span>
              <span class="news-type">{{ news.news_type }}</span>
            </div>
          </div>
          
          <div class="result-summary">
            <strong>摘要：</strong>{{ news.summary }}
          </div>
          
          
          <div class="result-keywords" v-if="news.keywords">
            <strong>关键词：</strong>{{ news.keywords }}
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
  const types = new Set(analyzedNews.value.map(news => news.industry_type))
  return Array.from(types).sort()
})

const uniqueNewsTypes = computed(() => {
  const types = new Set(analyzedNews.value.map(news => news.news_type))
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
let progressUpdateInterval: number | null = null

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

// 监听原始数据变化，自动更新筛选结果
watch(analyzedNews, () => {
  filteredNews.value = [...analyzedNews.value]
}, { immediate: true })
</script>

<style scoped>
.analysis-results-page {
  background: white;
  border-radius: 8px;
  padding: 20px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.results-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.results-header h2 {
  margin: 0;
  color: #333;
}

.results-actions {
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

.btn-secondary {
  background: #ecf0f1;
  color: #2c3e50;
}

.btn-secondary:hover {
  background: #bdc3c7;
}

.btn-danger {
  background: #e74c3c;
  color: white;
}

.btn-danger:hover {
  background: #c0392a;
}

.btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.btn-delete {
  background: #dc3545;
  color: white;
  padding: 4px 8px;
  border-radius: 4px;
  font-size: 12px;
  margin-left: auto;
}

.btn-delete:hover {
  background: #c82333;
}

/* 筛选器样式 */
.filters-section {
  background: #f8f9fa;
  border: 1px solid #e9ecef;
  border-radius: 8px;
  padding: 16px;
  margin-bottom: 20px;
}

.filter-row {
  display: flex;
  align-items: center;
  gap: 16px;
  flex-wrap: wrap;
}

.filter-group {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 150px;
}

.filter-group label {
  font-size: 12px;
  font-weight: 500;
  color: #666;
  margin-bottom: 2px;
}

.confidence-range {
  display: flex;
  align-items: center;
  gap: 8px;
}

.confidence-input {
  width: 60px;
  padding: 6px 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
  font-size: 12px;
  text-align: center;
}

.confidence-input:focus {
  outline: none;
  border-color: #3498db;
  box-shadow: 0 0 0 2px rgba(52, 152, 219, 0.2);
}

.confidence-unit {
  font-size: 12px;
  color: #666;
  font-weight: 500;
}

.filter-select {
  padding: 6px 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
  font-size: 12px;
  background: white;
  min-width: 120px;
}

.filter-select:focus {
  outline: none;
  border-color: #3498db;
  box-shadow: 0 0 0 2px rgba(52, 152, 219, 0.2);
}

.filter-date {
  padding: 6px 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
  font-size: 12px;
  min-width: 120px;
}

.filter-date:focus {
  outline: none;
  border-color: #3498db;
  box-shadow: 0 0 0 2px rgba(52, 152, 219, 0.2);
}

/* 任务状态 */
.task-status {
  background: #f8f9fa;
  border: 1px solid #e9ecef;
  border-radius: 8px;
  padding: 16px;
  margin-bottom: 20px;
}

.task-info {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.task-title {
  font-size: 16px;
  font-weight: 500;
  color: #333;
}

.task-progress {
  flex: 1;
  margin: 0 20px;
}

.progress-bar {
  width: 100%;
  height: 8px;
  background: #e9ecef;
  border-radius: 4px;
  overflow: hidden;
  margin-bottom: 8px;
}

.progress-fill {
  height: 100%;
  background: #3498db;
  transition: width 0.3s ease;
}

.progress-text {
  font-size: 12px;
  color: #666;
}

.task-status-badge {
  padding: 4px 12px;
  border-radius: 12px;
  font-size: 12px;
  font-weight: 500;
  text-align: center;
}

.task-status-badge.pending {
  background: #ffc107;
  color: #856404;
}

.task-status-badge.running {
  background: #17a2b8;
  color: white;
  animation: pulse 1.5s infinite;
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
  0% {
    opacity: 1;
  }
  50% {
    opacity: 0.7;
  }
  100% {
    opacity: 1;
  }
}

/* 结果列表 */
.results-content {
  min-height: 400px;
}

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

.results-list {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.result-item {
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  padding: 20px;
  transition: all 0.3s;
}

.result-item:hover {
  border-color: #3498db;
  box-shadow: 0 2px 8px rgba(52, 152, 219, 0.1);
}

.result-item.selected {
  border-color: #3498db;
  background-color: #f8f9ff;
  box-shadow: 0 2px 8px rgba(52, 152, 219, 0.15);
}

.result-title-row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 8px;
}

.news-checkbox {
  margin-top: 2px;
  width: 18px;
  height: 18px;
  cursor: pointer;
  accent-color: #3498db;
}

.news-checkbox:checked {
  accent-color: #3498db;
}

.result-header {
  margin-bottom: 12px;
}

.result-title {
  font-size: 18px;
  font-weight: 600;
  color: #333;
  margin-bottom: 8px;
}

.title-link {
  color: #3498db;
  text-decoration: none;
  transition: color 0.3s;
}

.title-link:hover {
  color: #2980b9;
  text-decoration: underline;
}

.result-meta {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
}

.confidence {
  background: #d4edda;
  color: #155724;
  padding: 2px 8px;
  border-radius: 12px;
  font-size: 12px;
  font-weight: 500;
}

.industry-type {
  background: #d1ecf1;
  color: #0c5460;
  padding: 2px 8px;
  border-radius: 12px;
  font-size: 12px;
  font-weight: 500;
}

.news-type {
  background: #f8d7da;
  color: #795548;
  padding: 2px 8px;
  border-radius: 12px;
  font-size: 12px;
  font-weight: 500;
}

.soft-news {
  padding: 2px 8px;
  border-radius: 12px;
  font-size: 12px;
  font-weight: 500;
}

.soft-news.is-soft {
  background: #fff3cd;
  color: #856404;
}

.soft-news:not(.is-soft) {
  background: #d4edda;
  color: #155724;
}

.result-summary {
  margin-bottom: 12px;
  padding: 12px;
  background: #f8f9fa;
  border-radius: 6px;
  font-size: 14px;
  line-height: 1.5;
  color: #555;
}

.result-content {
  margin-bottom: 12px;
}

.content-text {
  padding: 12px;
  background: #f8f9fa;
  border-radius: 6px;
  font-size: 14px;
  line-height: 1.5;
  color: #555;
  max-height: 200px;
  overflow-y: auto;
}

.result-keywords {
  font-size: 14px;
  color: #666;
}

.result-keywords strong {
  color: #333;
}
</style>
