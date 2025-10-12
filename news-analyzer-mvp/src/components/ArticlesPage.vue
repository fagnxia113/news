<template>
  <div class="articles-page">
    <div class="articles-header">
      <div class="articles-count">共 {{ articles.length }} 篇文章</div>
      <div class="articles-actions">
        <select v-model="selectedFeedId" @change="loadArticles" class="feed-select">
          <option value="">全部订阅源</option>
          <option v-for="feed in feeds" :key="feed.id" :value="feed.id">
            {{ feed.mp_name }}
          </option>
        </select>
        <button class="btn btn-secondary" @click="loadArticles">🔄 刷新</button>
        <button class="btn btn-secondary" @click="toggleSelectAll">
          {{ allSelected ? '取消全选' : '全选' }}
        </button>
        <button 
          class="btn btn-primary" 
          @click="startAnalysis" 
          :disabled="selectedArticles.length === 0 || analyzing"
        >
          {{ analyzing ? '分析中...' : `开始分析 (${selectedArticles.length})` }}
        </button>
        <button class="btn btn-primary" @click="testClick">🧪 测试点击</button>
      </div>
    </div>
    
    <div class="articles-list">
      <div v-for="article in articles" :key="article.id" class="article-item" :class="{ 'selected': selectedArticles.includes(article.id) }">
        <div class="article-checkbox">
          <input 
            type="checkbox" 
            :checked="selectedArticles.includes(article.id)"
            @change="toggleArticleSelection(article.id)"
          />
        </div>
        
        <img v-if="article.pic_url" :src="article.pic_url" :alt="article.title" class="article-cover" />
        <div v-else class="article-cover placeholder">📄</div>
        
        <div class="article-content">
          <h4 class="article-title" @click="openArticle(article.id)">{{ article.title }}</h4>
          <div class="article-meta">
            <span class="article-time">{{ formatTime(article.publish_time) }}</span>
            <span class="article-id">ID: {{ article.id.slice(0, 8) }}...</span>
          </div>
        </div>
        
        <div class="article-actions">
          <button class="btn btn-secondary btn-small" @click="openArticle(article.id)">
            打开
          </button>
        </div>
      </div>
    </div>

    <!-- 空状态 -->
    <div v-if="articles.length === 0" class="empty-state">
      <div class="empty-icon">📭</div>
      <div class="empty-title">暂无文章</div>
      <div class="empty-description">
        请先添加订阅源并刷新文章
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { WeChatArticle, WeChatFeed, AnalysisRequest } from '../types'

const articles = ref<WeChatArticle[]>([])
const feeds = ref<WeChatFeed[]>([])
const selectedFeedId = ref('')
const selectedArticles = ref<string[]>([])
const analyzing = ref(false)

const allSelected = computed(() => {
  return articles.value.length > 0 && selectedArticles.value.length === articles.value.length
})

onMounted(() => {
  loadFeeds()
  loadArticles()
})

const loadFeeds = async () => {
  try {
    feeds.value = await invoke<WeChatFeed[]>('get_all_feeds')
  } catch (error) {
    console.error('加载订阅源失败:', error)
  }
}

const loadArticles = async () => {
  try {
    if (selectedFeedId.value) {
      articles.value = await invoke<WeChatArticle[]>('get_feed_articles', {
        feedId: selectedFeedId.value,
        limit: 100
      })
    } else {
      articles.value = await invoke<WeChatArticle[]>('get_all_articles', {
        limit: 100
      })
    }
  } catch (error) {
    console.error('加载文章失败:', error)
    // 清空数组以显示空状态
    articles.value = []
  }
}

const openArticle = (articleId: string) => {
  console.log('=== 点击文章事件触发 ===')
  console.log('文章ID:', articleId)
  console.log('文章标题:', articles.value.find(a => a.id === articleId)?.title)
  
  const url = `https://mp.weixin.qq.com/s/${articleId}`
  console.log('构造的URL:', url)
  
  // 显示确认对话框
  const confirmed = confirm(`是否打开文章？\n\n标题: ${articles.value.find(a => a.id === articleId)?.title}\n链接: ${url}`)
  
  if (confirmed) {
    console.log('用户确认打开链接')
    // 直接使用 window.open 打开外部链接
    try {
      const newWindow = window.open(url, '_blank')
      console.log('window.open 结果:', newWindow)
      if (!newWindow) {
        console.error('弹窗被阻止，尝试其他方式')
        // 备用方案：复制到剪贴板
        navigator.clipboard.writeText(url).then(() => {
          alert('链接已复制到剪贴板: ' + url)
        }).catch(err => {
          console.error('复制到剪贴板失败:', err)
          alert('请手动复制链接: ' + url)
        })
      } else {
        console.log('链接成功打开')
      }
    } catch (error) {
      console.error('打开链接失败:', error)
      alert('无法打开链接，请手动复制: ' + url)
    }
  } else {
    console.log('用户取消打开链接')
  }
}

const testClick = () => {
  console.log('测试按钮被点击了！')
  alert('测试按钮工作正常！')
}

const toggleSelectAll = () => {
  if (allSelected.value) {
    selectedArticles.value = []
  } else {
    selectedArticles.value = articles.value.map(article => article.id)
  }
}

const toggleArticleSelection = (articleId: string) => {
  const index = selectedArticles.value.indexOf(articleId)
  if (index > -1) {
    selectedArticles.value.splice(index, 1)
  } else {
    selectedArticles.value.push(articleId)
  }
}

const startAnalysis = async () => {
  if (selectedArticles.value.length === 0) {
    alert('请先选择要分析的文章')
    return
  }

  try {
    analyzing.value = true
    
    // 构建分析请求
    const request: AnalysisRequest = {
      article_ids: selectedArticles.value,
      industry_type_ids: ['1', '2', '3'], // 暂时使用默认值
      news_type_ids: ['1', '2', '3'] // 暂时使用默认值
    }
    
    // 调用后端分析API
    const taskId = await invoke<string>('start_analysis', {
      article_ids: request.article_ids,
      industry_type_ids: request.industry_type_ids,
      news_type_ids: request.news_type_ids
    })
    
    alert(`分析任务已启动，任务ID: ${taskId}`)
    
    // 这里可以添加进度监控逻辑
    console.log('分析任务已启动:', taskId)
    
  } catch (error) {
    console.error('启动分析失败:', error)
    alert('启动分析失败: ' + error)
  } finally {
    analyzing.value = false
  }
}

const formatTime = (timestamp: number) => {
  return new Date(timestamp * 1000).toLocaleString('zh-CN')
}
</script>

<style scoped>
.articles-page {
  background: white;
  border-radius: 8px;
  padding: 20px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.articles-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.articles-count {
  font-size: 16px;
  font-weight: 500;
  color: #666;
}

.articles-actions {
  display: flex;
  gap: 12px;
  align-items: center;
}

.feed-select {
  padding: 6px 12px;
  border: 1px solid #e0e0e0;
  border-radius: 6px;
  font-size: 14px;
  background: white;
  cursor: pointer;
  min-width: 150px;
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

.btn-primary {
  background: #3498db;
  color: white;
}

.btn-primary:hover {
  background: #2980b9;
}

.btn-small {
  padding: 6px 12px;
  font-size: 12px;
}

.articles-list {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.article-item {
  display: flex;
  align-items: flex-start;
  gap: 16px;
  padding: 16px;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  transition: all 0.3s;
}

.article-item:hover {
  border-color: #3498db;
  box-shadow: 0 2px 8px rgba(52, 152, 219, 0.1);
}

.article-cover {
  width: 80px;
  height: 60px;
  border-radius: 6px;
  object-fit: cover;
  flex-shrink: 0;
}

.article-cover.placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  background: #f0f0f0;
  color: #999;
  font-size: 24px;
}

.article-content {
  flex: 1;
  min-width: 0;
}

.article-title {
  font-size: 16px;
  font-weight: 500;
  margin-bottom: 8px;
  color: #333;
  line-height: 1.4;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  cursor: pointer;
  transition: color 0.3s;
}

.article-title:hover {
  color: #3498db;
  text-decoration: underline;
}

.article-meta {
  display: flex;
  gap: 16px;
  font-size: 12px;
  color: #999;
}

.article-checkbox {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  margin-right: 8px;
}

.article-checkbox input[type="checkbox"] {
  width: 18px;
  height: 18px;
  cursor: pointer;
}

.article-item.selected {
  border-color: #3498db;
  background-color: #f0f8ff;
}

.article-item.selected .article-title {
  color: #2980b9;
}

.article-actions {
  flex-shrink: 0;
  display: flex;
  align-items: center;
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
