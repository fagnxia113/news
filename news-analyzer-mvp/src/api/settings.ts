import { invoke } from '@tauri-apps/api/core'
import type {
  AllSettings,
  LlmConfigInput,
  PromptTemplateInput
} from '../types'

export const loadAllSettings = () => {
  return invoke<AllSettings>('load_all_settings')
}

export const addLlmConfig = (config: LlmConfigInput) => {
  return invoke<string>('add_llm_config', { config })
}

export const updateLlmConfig = (id: string, config: LlmConfigInput) => {
  return invoke<string>('update_llm_config', { id, config })
}

export const deleteLlmConfig = (id: string) => {
  return invoke<string>('delete_llm_config', { id })
}

export const toggleLlmConfig = (id: string) => {
  return invoke<string>('toggle_llm_config', { id })
}

export const testLlmConnection = (config: LlmConfigInput) => {
  return invoke<string>('test_llm_connection', { config })
}

export const createDefaultPromptTemplates = () => {
  return invoke<string>('create_default_prompt_templates')
}

export const addPromptTemplate = (template: PromptTemplateInput) => {
  return invoke<string>('add_prompt_template', { template })
}

export const updatePromptTemplate = (id: string, template: PromptTemplateInput) => {
  return invoke<string>('update_prompt_template', { id, template })
}

export const deletePromptTemplate = (id: string) => {
  return invoke<string>('delete_prompt_template', { id })
}
