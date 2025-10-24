import { ref } from 'vue'
import type {
  LlmConfig,
  LlmConfigInput,
  PromptTemplate,
  PromptTemplateInput
} from '../types'
import {
  loadAllSettings as loadAllSettingsApi,
  addLlmConfig as addLlmConfigApi,
  updateLlmConfig as updateLlmConfigApi,
  deleteLlmConfig as deleteLlmConfigApi,
  toggleLlmConfig as toggleLlmConfigApi,
  testLlmConnection as testLlmConnectionApi,
  createDefaultPromptTemplates as createDefaultPromptTemplatesApi,
  addPromptTemplate as addPromptTemplateApi,
  updatePromptTemplate as updatePromptTemplateApi,
  deletePromptTemplate as deletePromptTemplateApi
} from '../api/settings'

export function useSettings() {
  const llmConfigs = ref<LlmConfig[]>([])
  const promptTemplates = ref<PromptTemplate[]>([])
  const loading = ref(false)

  const loadAllSettings = async () => {
    loading.value = true
    try {
      const settings = await loadAllSettingsApi()
      llmConfigs.value = settings.llm_configs
      promptTemplates.value = settings.prompt_templates ?? []
    } finally {
      loading.value = false
    }
  }

  const runWithReload = async (action: () => Promise<unknown>) => {
    try {
      await action()
      await loadAllSettings()
    } catch (error) {
      throw error
    }
  }

  const addLlmConfig = (config: LlmConfigInput) => {
    return runWithReload(() => addLlmConfigApi(config))
  }

  const updateLlmConfig = (id: string, config: LlmConfigInput) => {
    return runWithReload(() => updateLlmConfigApi(id, config))
  }

  const deleteLlmConfig = (id: string) => {
    return runWithReload(() => deleteLlmConfigApi(id))
  }

  const toggleLlmConfig = (id: string) => {
    return runWithReload(() => toggleLlmConfigApi(id))
  }

  const testLlmConnection = (config: LlmConfigInput) => {
    return testLlmConnectionApi(config)
  }

  const createDefaultPromptTemplates = () => {
    return runWithReload(() => createDefaultPromptTemplatesApi())
  }

  const addPromptTemplate = (template: PromptTemplateInput) => {
    return runWithReload(() => addPromptTemplateApi(template))
  }

  const updatePromptTemplate = (id: string, template: PromptTemplateInput) => {
    return runWithReload(() => updatePromptTemplateApi(id, template))
  }

  const deletePromptTemplate = (id: string) => {
    return runWithReload(() => deletePromptTemplateApi(id))
  }

  const setDefaultPromptTemplate = async (templateId: string) => {
    const target = promptTemplates.value.find((item) => item.id === templateId)

    if (!target) {
      throw new Error('提示词模板不存在')
    }

    await runWithReload(async () => {
      for (const template of promptTemplates.value) {
        if (template.id !== templateId && template.is_default) {
          await updatePromptTemplateApi(template.id, {
            name: template.name,
            template: template.template,
            is_default: false
          })
        }
      }

      await updatePromptTemplateApi(target.id, {
        name: target.name,
        template: target.template,
        is_default: true
      })
    })
  }

  return {
    llmConfigs,
    promptTemplates,
    loading,
    loadAllSettings,
    addLlmConfig,
    updateLlmConfig,
    deleteLlmConfig,
    toggleLlmConfig,
    testLlmConnection,
    createDefaultPromptTemplates,
    addPromptTemplate,
    updatePromptTemplate,
    deletePromptTemplate,
    setDefaultPromptTemplate
  }
}
