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
    
    // 更新数据库中的配置
    let db = &state.db;
    db.update_llm_config(&id, &full_config)
        .map_err(|e| format!("更新 LLM 配置失败: {}", e))?;
    
    Ok("LLM 配置已更新".to_string())
}

// 删除 LLM 配置
#[tauri::command]
pub async fn delete_llm_config(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("删除 LLM 配置: {}", id);
    
    // 从数据库删除配置
    let db = &state.db;
    db.delete_llm_config(&id)
        .map_err(|e| format!("删除 LLM 配置失败: {}", e))?;
    
    Ok("LLM 配置已删除".to_string())
}

// 切换 LLM 配置启用状态
#[tauri::command]
pub async fn toggle_llm_config(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("切换 LLM 配置状态: {}", id);
    
    // 切换数据库中的启用状态
    let db = &state.db;
    db.toggle_llm_config(&id)
        .map_err(|e| format!("切换 LLM 配置状态失败: {}", e))?;
    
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
    
    // 参数验证
    if config.api_key.is_empty() {
        return Err("API 密钥不能为空".to_string());
    }
    
    if config.endpoint.is_empty() {
        return Err("API 端点不能为空".to_string());
    }
    
    if config.model_id.is_empty() {
        return Err("模型 ID 不能为空".to_string());
    }
    
    // 发送真实的测试请求
    let test_prompt = "请回复一个简单的'测试成功'来验证连接。";
    
    // 构建请求体
    let request_body = serde_json::json!({
        "model": config.model_id,
        "messages": [
            {
                "role": "user",
                "content": test_prompt
            }
        ],
        "temperature": 0.1,
        "max_tokens": 50
    });
    
    // 创建HTTP客户端
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30)) // 测试连接用较短超时
        .build()
        .map_err(|e| format!("创建HTTP客户端失败: {}", e))?;
    
    // 发送请求
    let response = client
        .post(&config.endpoint)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("发送请求失败: {}", e))?;
    
    // 检查响应状态
    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        return Err(format!("API 请求失败: {} - {}", status, error_text));
    }
    
    // 解析响应
    let response_text = response.text().await
        .map_err(|e| format!("读取响应失败: {}", e))?;
    
    log::info!("LLM API 原始响应: {}", response_text);
    
    // 检查响应是否为空
    if response_text.trim().is_empty() {
        return Err("API 返回了空响应".to_string());
    }
    
    // 尝试解析JSON
    let api_response: Result<serde_json::Value, serde_json::Error> = serde_json::from_str(&response_text);
    let api_response = match api_response {
        Ok(response) => response,
        Err(e) => {
            log::error!("JSON解析失败: {}, 原始响应: {}", e, response_text);
            return Err(format!("API 响应格式错误: {}", e));
        }
    };
    
    // 检查是否有错误信息
    if let Some(error) = api_response.get("error") {
        let error_msg = error.get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("未知错误");
        return Err(format!("API 返回错误: {}", error_msg));
    }
    
    // 提取内容 - 支持智谱API格式
    let content = if let Some(reasoning_content) = api_response
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("reasoning_content"))
        .and_then(|content| content.as_str()) {
        // 智谱API特殊格式：优先使用reasoning_content
        log::info!("使用智谱API的reasoning_content字段");
        reasoning_content
    } else if let Some(content) = api_response
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str()) {
        content
    } else if let Some(content) = api_response.get("content") {
        content.as_str().unwrap_or("")
    } else if let Some(reasoning_content) = api_response.get("reasoning_content") {
        reasoning_content.as_str().unwrap_or("")
    } else {
        ""
    };
    
    if content.is_empty() {
        log::error!("无法从响应中提取内容，完整响应: {}", api_response);
        return Err("API 返回了空内容".to_string());
    }
    
    log::info!("LLM 测试响应: {}", content);
    Ok(format!("LLM 连接测试成功: {}", content))
}

// 重置设置为默认值
#[tauri::command]
pub async fn reset_settings(
    _state: State<'_, AppState>,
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
    
    let _settings = load_all_settings(state).await?;
    let json = serde_json::to_string_pretty(&_settings)
        .map_err(|e| format!("序列化设置失败: {}", e))?;
    
    Ok(json)
}

// 导入设置
#[tauri::command]
pub async fn import_settings(
    json_data: String,
    _state: State<'_, AppState>,
) -> Result<String, String> {
    log::info!("导入设置");
    
    // TODO: 解析 JSON 并保存到数据库
    
    let _settings: AllSettings = serde_json::from_str(&json_data)
        .map_err(|e| format!("解析设置失败: {}", e))?;
    
    // TODO: 批量保存到数据库
    
    Ok("设置导入成功".to_string())
}
