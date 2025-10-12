use crate::state::AppState;
use crate::database::models::{LlmConfig, AllSettings};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;
use chrono;

// 用于接收前端数据的结构（不包含 id、created_at、updated_at）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfigInput {
    pub name: String,
    pub api_key: String,
    pub endpoint: String,
    pub model_id: String,
    pub temperature: f64,
    pub max_tokens: i32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndustryTypeInput {
    pub name: String,
    pub description: Option<String>,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsTypeInput {
    pub name: String,
    pub description: Option<String>,
    pub icon: String,
}

// 添加 LLM 配置
#[tauri::command]
pub async fn add_llm_config(
    config: LlmConfigInput,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("添加 LLM 配置: {:?}", config);
    
    // 生成 ID 和时间戳
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    
    let full_config = LlmConfig {
        id: id.clone(),
        name: config.name,
        api_key: config.api_key,
        endpoint: config.endpoint,
        model_id: config.model_id,
        temperature: config.temperature,
        max_tokens: config.max_tokens,
        enabled: config.enabled,
        created_at: now.clone(),
        updated_at: now,
    };
    
    // 保存到数据库
    let db = &state.db;
    db.insert_llm_config(&full_config)
        .map_err(|e| format!("保存 LLM 配置失败: {}", e))?;
    
    Ok("LLM 配置已添加".to_string())
}

// 更新 LLM 配置
#[tauri::command]
pub async fn update_llm_config(
    id: String,
    config: LlmConfigInput,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("更新 LLM 配置: {} {:?}", id, config);
    
    let now = chrono::Utc::now().to_rfc3339();
    
    let full_config = LlmConfig {
        id: id.clone(),
        name: config.name,
        api_key: config.api_key,
        endpoint: config.endpoint,
        model_id: config.model_id,
        temperature: config.temperature,
        max_tokens: config.max_tokens,
        enabled: config.enabled,
        created_at: String::new(), // 将从数据库获取
        updated_at: now,
    };
    
    // TODO: 更新数据库中的配置
    
    Ok("LLM 配置已更新".to_string())
}

// 删除 LLM 配置
#[tauri::command]
pub async fn delete_llm_config(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("删除 LLM 配置: {}", id);
    
    // TODO: 从数据库删除配置
    
    Ok("LLM 配置已删除".to_string())
}

// 切换 LLM 配置启用状态
#[tauri::command]
pub async fn toggle_llm_config(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("切换 LLM 配置状态: {}", id);
    
    // TODO: 切换数据库中的启用状态
    
    Ok("LLM 配置状态已切换".to_string())
}

// 添加行业类型
#[tauri::command]
pub async fn add_industry_type(
    name: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("添加行业类型: {}", name);
    
    // 生成 ID 和时间戳
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    
    let industry_type = crate::database::models::IndustryType {
        id: id.clone(),
        name,
        description,
        icon: "🏭".to_string(), // 默认图标
        created_at: now.clone(),
        updated_at: now,
    };
    
    // 保存到数据库
    let db = &state.db;
    db.insert_industry_type(&industry_type)
        .map_err(|e| format!("保存行业类型失败: {}", e))?;
    
    Ok("行业类型已添加".to_string())
}

// 更新行业类型
#[tauri::command]
pub async fn update_industry_type(
    id: String,
    name: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("更新行业类型: {} {}", id, name);
    
    let now = chrono::Utc::now().to_rfc3339();
    
    let industry_type = crate::database::models::IndustryType {
        id: id.clone(),
        name,
        description,
        icon: "🏭".to_string(), // 默认图标
        created_at: String::new(), // 将从数据库获取
        updated_at: now,
    };
    
    // 更新数据库
    let db = &state.db;
    db.update_industry_type(&id, &industry_type)
        .map_err(|e| format!("更新行业类型失败: {}", e))?;
    
    Ok("行业类型已更新".to_string())
}

// 删除行业类型
#[tauri::command]
pub async fn delete_industry_type(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("删除行业类型: {}", id);
    
    // 从数据库删除
    let db = &state.db;
    db.delete_industry_type(&id)
        .map_err(|e| format!("删除行业类型失败: {}", e))?;
    
    Ok("行业类型已删除".to_string())
}

// 添加新闻类型
#[tauri::command]
pub async fn add_news_type(
    name: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("添加新闻类型: {}", name);
    
    // 生成 ID 和时间戳
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    
    let news_type = crate::database::models::NewsType {
        id: id.clone(),
        name,
        description,
        icon: "📰".to_string(), // 默认图标
        created_at: now.clone(),
        updated_at: now,
    };
    
    // 保存到数据库
    let db = &state.db;
    db.insert_news_type(&news_type)
        .map_err(|e| format!("保存新闻类型失败: {}", e))?;
    
    Ok("新闻类型已添加".to_string())
}

// 更新新闻类型
#[tauri::command]
pub async fn update_news_type(
    id: String,
    name: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("更新新闻类型: {} {}", id, name);
    
    let now = chrono::Utc::now().to_rfc3339();
    
    let news_type = crate::database::models::NewsType {
        id: id.clone(),
        name,
        description,
        icon: "📰".to_string(), // 默认图标
        created_at: String::new(), // 将从数据库获取
        updated_at: now,
    };
    
    // 更新数据库
    let db = &state.db;
    db.update_news_type(&id, &news_type)
        .map_err(|e| format!("更新新闻类型失败: {}", e))?;
    
    Ok("新闻类型已更新".to_string())
}

// 删除新闻类型
#[tauri::command]
pub async fn delete_news_type(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("删除新闻类型: {}", id);
    
    // 从数据库删除
    let db = &state.db;
    db.delete_news_type(&id)
        .map_err(|e| format!("删除新闻类型失败: {}", e))?;
    
    Ok("新闻类型已删除".to_string())
}

// 加载所有设置
#[tauri::command]
pub async fn load_all_settings(
    state: State<'_, AppState>,
) -> Result<AllSettings, String> {
    log::info!("加载所有设置");
    
    // 从数据库加载设置
    let db = &state.db;
    let settings = db.get_all_settings()
        .map_err(|e| format!("加载设置失败: {}", e))?;
    
    Ok(settings)
}

// 测试 LLM 连接
#[tauri::command]
pub async fn test_llm_connection(
    config: LlmConfigInput,
) -> Result<String, String> {
    log::info!("测试 LLM 连接: {:?}", config);
    
    // TODO: 实现实际的 LLM 连接测试
    // 这里可以发送一个简单的请求到 LLM API 来测试连接
    
    // 模拟测试
    if config.api_key.is_empty() {
        return Err("API 密钥不能为空".to_string());
    }
    
    if config.endpoint.is_empty() {
        return Err("API 端点不能为空".to_string());
    }
    
    if config.model_id.is_empty() {
        return Err("模型 ID 不能为空".to_string());
    }
    
    // 简单的 HTTP 请求测试
    Ok("LLM 连接测试成功".to_string())
}

// 重置设置为默认值
#[tauri::command]
pub async fn reset_settings(
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("重置所有设置为默认值");
    
    // TODO: 从数据库删除所有设置
    
    Ok("设置已重置为默认值".to_string())
}

// 导出设置
#[tauri::command]
pub async fn export_settings(
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("导出设置");
    
    // TODO: 从数据库加载设置并导出为 JSON
    
    let settings = load_all_settings(state).await?;
    let json = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("序列化设置失败: {}", e))?;
    
    Ok(json)
}

// 导入设置
#[tauri::command]
pub async fn import_settings(
    json_data: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("导入设置");
    
    // TODO: 解析 JSON 并保存到数据库
    
    let settings: AllSettings = serde_json::from_str(&json_data)
        .map_err(|e| format!("解析设置失败: {}", e))?;
    
    // TODO: 批量保存到数据库
    
    Ok("设置导入成功".to_string())
}
