<template>
  <div class="settings-page">
    <div class="page-header">
      <h1>系统设置</h1>
      <p>配置新闻分析系统的各项参数</p>
    </div>

    <!-- 标签页导航 -->
    <div class="tabs-container">
      <div class="tabs">
        <button 
          class="tab-button"
          :class="{ active: activeTab === 'llm' }"
          @click="activeTab = 'llm'"
        >
          🤖 LLM设置
        </button>
        <button 
          class="tab-button"
          :class="{ active: activeTab === 'industry' }"
          @click="activeTab = 'industry'"
        >
          🏭 行业类型
        </button>
        <button 
          class="tab-button"
          :class="{ active: activeTab === 'news' }"
          @click="activeTab = 'news'"
        >
          📰 新闻类型
        </button>
      </div>
    </div>

    <!-- 标签页内容 -->
    <div class="tab-content">
      <!-- LLM 设置标签页 -->
      <div v-if="activeTab === 'llm'" class="tab-panel">
        <div class="panel-header">
          <h2>LLM 配置管理</h2>
          <button class="btn btn-primary" @click="showAddLlmConfig">
            ➕ 添加配置
          </button>
        </div>

        <!-- LLM 配置列表 -->
        <div class="config-list">
          <div 
            v-for="config in llmConfigs" 
            :key="config.id"
            class="config-item"
            :class="{ disabled: !config.enabled }"
          >
            <div class="config-info">
              <div class="config-name">
                {{ config.name }}
                <span v-if="config.enabled" class="status-badge enabled">启用</span>
                <span v-else class="status-badge disabled">禁用</span>
              </div>
              <div class="config-details">
                {{ config.endpoint }} - {{ config.model_id }}
              </div>
            </div>
            <div class="config-actions">
              <button class="btn btn-sm btn-secondary" @click="testLlmConfig(config)">
                🧪 测试
              </button>
              <button class="btn btn-sm btn-secondary" @click="editLlmConfig(config)">
                ✏️ 编辑
              </button>
              <button 
                class="btn btn-sm" 
                :class="config.enabled ? 'btn-warning' : 'btn-success'"
                @click="toggleLlmConfig(config)"
              >
                {{ config.enabled ? '🔒 禁用' : '🔓 启用' }}
              </button>
              <button class="btn btn-sm btn-danger" @click="deleteLlmConfig(config)">
                🗑️ 删除
              </button>
            </div>
          </div>
        </div>

        <!-- 添加/编辑 LLM 配置对话框 -->
        <div v-if="isAddingLlmConfig || editingLlmConfig" class="modal-overlay">
          <div class="modal">
            <div class="modal-header">
              <h3>{{ isAddingLlmConfig ? '添加 LLM 配置' : '编辑 LLM 配置' }}</h3>
              <button class="modal-close" @click="cancelLlmEdit">×</button>
            </div>
            <div class="modal-body">
              <div class="form-group">
                <label>配置名称</label>
                <input v-model="llmForm.name" type="text" placeholder="输入配置名称" />
              </div>
              <div class="form-group">
                <label>模型 ID</label>
                <input v-model="llmForm.modelId" type="text" placeholder="输入模型 ID，如：gpt-4" />
              </div>
              <div class="form-group">
                <label>API 密钥</label>
                <input v-model="llmForm.apiKey" type="password" placeholder="输入 API 密钥" />
              </div>
              <div class="form-group">
                <label>API 端点</label>
                <input v-model="llmForm.endpoint" type="url" placeholder="https://api.example.com/v1" />
              </div>
              <div class="form-group">
                <label>Temperature ({{ llmForm.temperature }})</label>
                <input v-model.number="llmForm.temperature" type="range" min="0" max="1" step="0.1" />
              </div>
              <div class="form-group">
                <label>最大 Tokens</label>
                <input v-model.number="llmForm.maxTokens" type="number" min="100" max="8000" />
              </div>
              <div class="form-group">
                <label>
                  <input v-model="llmForm.enabled" type="checkbox" />
                  启用此配置
                </label>
              </div>
            </div>
            <div class="modal-footer">
              <button class="btn btn-secondary" @click="cancelLlmEdit">取消</button>
              <button class="btn btn-primary" @click="saveLlmConfig">保存</button>
            </div>
          </div>
        </div>
      </div>

      <!-- 行业类型标签页 -->
      <div v-if="activeTab === 'industry'" class="tab-panel">
        <div class="panel-header">
          <h2>行业类型管理</h2>
          <button class="btn btn-primary" @click="showAddIndustryType">
            ➕ 添加类型
          </button>
        </div>

        <!-- 行业类型列表 -->
        <div class="config-list">
          <div 
            v-for="type in industryTypes" 
            :key="type.id"
            class="config-item"
          >
            <div class="config-info">
              <div class="config-name">
                {{ type.icon }} {{ type.name }}
              </div>
              <div class="config-details" v-if="type.description">
                {{ type.description }}
              </div>
            </div>
            <div class="config-actions">
              <button class="btn btn-sm btn-secondary" @click="editIndustryType(type)">
                ✏️ 编辑
              </button>
              <button class="btn btn-sm btn-danger" @click="deleteIndustryType(type)">
                🗑️ 删除
              </button>
            </div>
          </div>
        </div>

        <!-- 添加/编辑行业类型对话框 -->
        <div v-if="isAddingIndustryType || editingIndustryType" class="modal-overlay">
          <div class="modal">
            <div class="modal-header">
              <h3>{{ isAddingIndustryType ? '添加行业类型' : '编辑行业类型' }}</h3>
              <button class="modal-close" @click="cancelIndustryEdit">×</button>
            </div>
            <div class="modal-body">
              <div class="form-group">
                <label>类型名称 *</label>
                <input v-model="industryForm.name" type="text" placeholder="输入行业类型名称" required />
              </div>
              <div class="form-group">
                <label>描述（选填）</label>
                <textarea v-model="industryForm.description" placeholder="输入类型描述（可选）"></textarea>
              </div>
            </div>
            <div class="modal-footer">
              <button class="btn btn-secondary" @click="cancelIndustryEdit">取消</button>
              <button class="btn btn-primary" @click="saveIndustryType" :disabled="!industryForm.name.trim()">保存</button>
            </div>
          </div>
        </div>
      </div>

      <!-- 新闻类型标签页 -->
      <div v-if="activeTab === 'news'" class="tab-panel">
        <div class="panel-header">
          <h2>新闻类型管理</h2>
          <button class="btn btn-primary" @click="showAddNewsType">
            ➕ 添加类型
          </button>
        </div>

        <!-- 新闻类型列表 -->
        <div class="config-list">
          <div 
            v-for="type in newsTypes" 
            :key="type.id"
            class="config-item"
          >
            <div class="config-info">
              <div class="config-name">
                {{ type.icon }} {{ type.name }}
              </div>
              <div class="config-details" v-if="type.description">
                {{ type.description }}
              </div>
            </div>
            <div class="config-actions">
              <button class="btn btn-sm btn-secondary" @click="editNewsType(type)">
                ✏️ 编辑
              </button>
              <button class="btn btn-sm btn-danger" @click="deleteNewsType(type)">
                🗑️ 删除
              </button>
            </div>
          </div>
        </div>

        <!-- 添加/编辑新闻类型对话框 -->
        <div v-if="isAddingNewsType || editingNewsType" class="modal-overlay">
          <div class="modal">
            <div class="modal-header">
              <h3>{{ isAddingNewsType ? '添加新闻类型' : '编辑新闻类型' }}</h3>
              <button class="modal-close" @click="cancelNewsEdit">×</button>
            </div>
            <div class="modal-body">
              <div class="form-group">
                <label>类型名称 *</label>
                <input v-model="newsForm.name" type="text" placeholder="输入新闻类型名称" required />
              </div>
              <div class="form-group">
                <label>描述（选填）</label>
                <textarea v-model="newsForm.description" placeholder="输入类型描述（可选）"></textarea>
              </div>
            </div>
            <div class="modal-footer">
              <button class="btn btn-secondary" @click="cancelNewsEdit">取消</button>
              <button class="btn btn-primary" @click="saveNewsType" :disabled="!newsForm.name.trim()">保存</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { LlmConfig, IndustryType, NewsType, AllSettings } from '../types'

// 当前选中的标签页
const activeTab = ref('llm')

// LLM 配置列表
const llmConfigs = ref<LlmConfig[]>([])
const editingLlmConfig = ref<LlmConfig | null>(null)
const isAddingLlmConfig = ref(false)

// 行业类型列表
const industryTypes = ref<IndustryType[]>([])
const editingIndustryType = ref<IndustryType | null>(null)
const isAddingIndustryType = ref(false)

// 新闻类型列表
const newsTypes = ref<NewsType[]>([])
const editingNewsType = ref<NewsType | null>(null)
const isAddingNewsType = ref(false)

// 新增/编辑表单数据
const llmForm = ref({
  name: '',
  apiKey: '',
  endpoint: '',
  modelId: '',
  temperature: 0.7,
  maxTokens: 2000,
  enabled: true
})

const industryForm = ref({
  name: '',
  description: '',
  icon: '🏭'
})

const newsForm = ref({
  name: '',
  description: '',
  icon: '📰'
})


// LLM 配置管理方法
const showAddLlmConfig = () => {
  isAddingLlmConfig.value = true
  editingLlmConfig.value = null
  resetLlmForm()
}

const editLlmConfig = (config: LlmConfig) => {
  editingLlmConfig.value = config
  isAddingLlmConfig.value = false
  llmForm.value = {
    name: config.name,
    apiKey: config.api_key,
    endpoint: config.endpoint,
    modelId: config.model_id,
    temperature: config.temperature,
    maxTokens: config.max_tokens,
    enabled: config.enabled
  }
}

const resetLlmForm = () => {
  llmForm.value = {
    name: '',
    apiKey: '',
    endpoint: '',
    modelId: '',
    temperature: 0.7,
    maxTokens: 2000,
    enabled: true
  }
}

const cancelLlmEdit = () => {
  isAddingLlmConfig.value = false
  editingLlmConfig.value = null
  resetLlmForm()
}

const saveLlmConfig = async () => {
  try {
    if (isAddingLlmConfig.value) {
      await invoke('add_llm_config', {
        config: {
          name: llmForm.value.name,
          api_key: llmForm.value.apiKey,
          endpoint: llmForm.value.endpoint,
          model_id: llmForm.value.modelId,
          temperature: llmForm.value.temperature,
          max_tokens: llmForm.value.maxTokens,
          enabled: llmForm.value.enabled
        }
      })
    } else if (editingLlmConfig.value) {
      await invoke('update_llm_config', {
        id: editingLlmConfig.value.id,
        config: {
          name: llmForm.value.name,
          api_key: llmForm.value.apiKey,
          endpoint: llmForm.value.endpoint,
          model_id: llmForm.value.modelId,
          temperature: llmForm.value.temperature,
          max_tokens: llmForm.value.maxTokens,
          enabled: llmForm.value.enabled
        }
      })
    }
    await loadAllSettings()
    cancelLlmEdit()
  } catch (error) {
    console.error('保存 LLM 配置失败:', error)
    alert('保存失败: ' + error)
  }
}

const deleteLlmConfig = async (config: LlmConfig) => {
  if (confirm(`确定要删除配置 "${config.name}" 吗？`)) {
    try {
      await invoke('delete_llm_config', { id: config.id })
      await loadAllSettings()
    } catch (error) {
      console.error('删除 LLM 配置失败:', error)
      alert('删除失败: ' + error)
    }
  }
}

const toggleLlmConfig = async (config: LlmConfig) => {
  try {
    await invoke('toggle_llm_config', { id: config.id })
    await loadAllSettings()
  } catch (error) {
    console.error('切换 LLM 配置状态失败:', error)
    alert('操作失败: ' + error)
  }
}

const testLlmConfig = async (config: LlmConfig) => {
  try {
    const result = await invoke('test_llm_connection', {
      config: {
        name: config.name,
        api_key: config.api_key,
        endpoint: config.endpoint || null,
        model_id: config.model_id,
        temperature: config.temperature,
        max_tokens: config.max_tokens,
        enabled: config.enabled
      }
    })
    alert('连接测试成功: ' + result)
  } catch (error) {
    console.error('LLM 连接测试失败:', error)
    alert('连接测试失败: ' + error)
  }
}

// 行业类型管理方法
const showAddIndustryType = () => {
  isAddingIndustryType.value = true
  editingIndustryType.value = null
  resetIndustryForm()
}

const editIndustryType = (type: IndustryType) => {
  editingIndustryType.value = type
  isAddingIndustryType.value = false
  industryForm.value = {
    name: type.name,
    description: type.description || '',
    icon: type.icon
  }
}

const resetIndustryForm = () => {
  industryForm.value = {
    name: '',
    description: '',
    icon: '🏭'
  }
}

const cancelIndustryEdit = () => {
  isAddingIndustryType.value = false
  editingIndustryType.value = null
  resetIndustryForm()
}

const saveIndustryType = async () => {
  try {
    if (isAddingIndustryType.value) {
      await invoke('add_industry_type', {
        name: industryForm.value.name,
        description: industryForm.value.description || null
      })
    } else if (editingIndustryType.value) {
      await invoke('update_industry_type', {
        id: editingIndustryType.value.id,
        name: industryForm.value.name,
        description: industryForm.value.description || null
      })
    }
    await loadAllSettings()
    cancelIndustryEdit()
  } catch (error) {
    console.error('保存行业类型失败:', error)
    alert('保存失败: ' + error)
  }
}

const deleteIndustryType = async (type: IndustryType) => {
  if (confirm(`确定要删除行业类型 "${type.name}" 吗？`)) {
    try {
      await invoke('delete_industry_type', { id: type.id })
      await loadAllSettings()
    } catch (error) {
      console.error('删除行业类型失败:', error)
      alert('删除失败: ' + error)
    }
  }
}

// 新闻类型管理方法
const showAddNewsType = () => {
  isAddingNewsType.value = true
  editingNewsType.value = null
  resetNewsForm()
}

const editNewsType = (type: NewsType) => {
  editingNewsType.value = type
  isAddingNewsType.value = false
  newsForm.value = {
    name: type.name,
    description: type.description || '',
    icon: type.icon
  }
}

const resetNewsForm = () => {
  newsForm.value = {
    name: '',
    description: '',
    icon: '📰'
  }
}

const cancelNewsEdit = () => {
  isAddingNewsType.value = false
  editingNewsType.value = null
  resetNewsForm()
}

const saveNewsType = async () => {
  try {
    if (isAddingNewsType.value) {
      await invoke('add_news_type', {
        name: newsForm.value.name,
        description: newsForm.value.description || null
      })
    } else if (editingNewsType.value) {
      await invoke('update_news_type', {
        id: editingNewsType.value.id,
        name: newsForm.value.name,
        description: newsForm.value.description || null
      })
    }
    await loadAllSettings()
    cancelNewsEdit()
  } catch (error) {
    console.error('保存新闻类型失败:', error)
    alert('保存失败: ' + error)
  }
}

const deleteNewsType = async (type: NewsType) => {
  if (confirm(`确定要删除新闻类型 "${type.name}" 吗？`)) {
    try {
      await invoke('delete_news_type', { id: type.id })
      await loadAllSettings()
    } catch (error) {
      console.error('删除新闻类型失败:', error)
      alert('删除失败: ' + error)
    }
  }
}


// 加载所有设置
const loadAllSettings = async () => {
  try {
    const settings = await invoke<AllSettings>('load_all_settings')
    llmConfigs.value = settings.llm_configs
    industryTypes.value = settings.industry_types
    newsTypes.value = settings.news_types
  } catch (error) {
    console.error('加载设置失败:', error)
  }
}

onMounted(() => {
  loadAllSettings()
})
</script>

<style scoped>
.settings-page {
  padding: 24px;
  max-width: 1200px;
  margin: 0 auto;
}

.page-header {
  margin-bottom: 32px;
  text-align: center;
}

.page-header h1 {
  font-size: 28px;
  font-weight: 600;
  color: #1f2937;
  margin-bottom: 8px;
}

.page-header p {
  color: #6b7280;
  font-size: 16px;
}

/* 标签页样式 */
.tabs-container {
  margin-bottom: 24px;
}

.tabs {
  display: flex;
  border-bottom: 2px solid #e5e7eb;
  background: white;
  border-radius: 8px 8px 0 0;
  overflow: hidden;
}

.tab-button {
  flex: 1;
  padding: 16px 24px;
  border: none;
  background: #f9fafb;
  color: #6b7280;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
  border-bottom: 3px solid transparent;
}

.tab-button:hover {
  background: #f3f4f6;
  color: #374151;
}

.tab-button.active {
  background: white;
  color: #3b82f6;
  border-bottom-color: #3b82f6;
}

/* 标签页内容 */
.tab-content {
  background: white;
  border-radius: 0 0 12px 12px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

.tab-panel {
  padding: 24px;
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
  padding-bottom: 16px;
  border-bottom: 1px solid #e5e7eb;
}

.panel-header h2 {
  font-size: 20px;
  font-weight: 600;
  color: #1f2937;
  margin: 0;
}

/* 配置列表样式 */
.config-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.config-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px;
  border: 1px solid #e5e7eb;
  border-radius: 8px;
  transition: all 0.2s;
}

.config-item:hover {
  border-color: #d1d5db;
  background: #f9fafb;
}

.config-item.disabled {
  opacity: 0.6;
  background: #f9fafb;
}

.config-info {
  flex: 1;
}

.config-name {
  font-size: 16px;
  font-weight: 500;
  color: #1f2937;
  margin-bottom: 4px;
  display: flex;
  align-items: center;
  gap: 8px;
}

.config-details {
  font-size: 14px;
  color: #6b7280;
}

.status-badge {
  padding: 2px 8px;
  border-radius: 12px;
  font-size: 12px;
  font-weight: 500;
}

.status-badge.enabled {
  background: #dcfce7;
  color: #166534;
}

.status-badge.disabled {
  background: #fef2f2;
  color: #dc2626;
}

.config-actions {
  display: flex;
  gap: 8px;
}

/* 按钮样式 */
.btn {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.btn-sm {
  padding: 6px 12px;
  font-size: 12px;
}

.btn-primary {
  background: #3b82f6;
  color: white;
}

.btn-primary:hover {
  background: #2563eb;
}

.btn-secondary {
  background: #f3f4f6;
  color: #374151;
  border: 1px solid #d1d5db;
}

.btn-secondary:hover {
  background: #e5e7eb;
}

.btn-success {
  background: #10b981;
  color: white;
}

.btn-success:hover {
  background: #059669;
}

.btn-warning {
  background: #f59e0b;
  color: white;
}

.btn-warning:hover {
  background: #d97706;
}

.btn-danger {
  background: #ef4444;
  color: white;
}

.btn-danger:hover {
  background: #dc2626;
}

/* 模态框样式 */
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
  max-width: 500px;
  max-height: 90vh;
  overflow-y: auto;
  box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.1);
}

.modal-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 24px;
  border-bottom: 1px solid #e5e7eb;
}

.modal-header h3 {
  font-size: 18px;
  font-weight: 600;
  color: #1f2937;
  margin: 0;
}

.modal-close {
  background: none;
  border: none;
  font-size: 24px;
  color: #6b7280;
  cursor: pointer;
  padding: 0;
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 4px;
}

.modal-close:hover {
  background: #f3f4f6;
  color: #374151;
}

.modal-body {
  padding: 24px;
}

.modal-footer {
  display: flex;
  gap: 12px;
  justify-content: flex-end;
  padding: 20px 24px;
  border-top: 1px solid #e5e7eb;
}

/* 表单样式 */
.form-group {
  margin-bottom: 20px;
}

.form-group:last-child {
  margin-bottom: 0;
}

.form-group label {
  display: block;
  font-size: 14px;
  font-weight: 500;
  color: #374151;
  margin-bottom: 6px;
}

.form-group input,
.form-group select,
.form-group textarea {
  width: 100%;
  padding: 10px 12px;
  border: 1px solid #d1d5db;
  border-radius: 6px;
  font-size: 14px;
  transition: border-color 0.2s;
}

.form-group input:focus,
.form-group select:focus,
.form-group textarea:focus {
  outline: none;
  border-color: #3b82f6;
  box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.1);
}

.form-group textarea {
  resize: vertical;
  min-height: 80px;
}

.form-group input[type="checkbox"] {
  width: auto;
  margin-right: 8px;
}

.form-group input[type="range"] {
  padding: 0;
}
</style>
