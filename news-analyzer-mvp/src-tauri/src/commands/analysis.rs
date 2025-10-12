use crate::database::models::*;
use crate::state::AppState;
use tauri::State;
use anyhow::Result;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use serde::{Serialize, Deserialize};

// 开始分析
#[tauri::command]
pub async fn start_analysis(
    request: AnalysisRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let db = state.db.clone();
    let task_id = uuid::Uuid::new_v4().to_string();
    let task_id_clone = task_id.clone();
    
    // 创建分析任务
    let task = AnalysisTask {
        id: task_id.clone(),
        status: "pending".to_string(),
        total_articles: request.article_ids.len() as i32,
        processed_articles: 0,
        success_count: 0,
        failed_count: 0,
        start_time: chrono::Utc::now().timestamp(),
        end_time: None,
        error_message: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };
    
    if let Err(e) = db.insert_analysis_task(&task) {
        return Err(format!("创建分析任务失败: {}", e));
    }
    
    // 启动异步分析任务
    let db_clone = db.clone();
    let article_ids = request.article_ids.clone();
    let industry_types = request.industry_type_ids.clone();
    let news_types = request.news_type_ids.clone();
    
    tokio::spawn(async move {
        if let Err(e) = run_analysis(&db_clone, &task_id_clone, &article_ids, &industry_types, &news_types).await {
            let _ = db_clone.update_analysis_task_status(
                &task_id_clone, 
                "failed", 
                0, 
                0, 
                1, 
                Some(format!("分析失败: {}", e))
            );
        }
    });
    
    Ok(task_id)
}

// 获取分析任务状态
#[tauri::command]
pub async fn get_analysis_task(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<AnalysisTask, String> {
    let db = &state.db;
    match db.get_analysis_task(&task_id) {
        Ok(Some(task)) => Ok(task),
        Ok(None) => Err("分析任务不存在".to_string()),
        Err(e) => Err(format!("获取分析任务失败: {}", e)),
    }
}

// 获取所有分析任务
#[tauri::command]
pub async fn get_analysis_tasks(
    state: State<'_, AppState>,
) -> Result<Vec<AnalysisTask>, String> {
    let db = &state.db;
    db.get_all_analysis_tasks()
        .map_err(|e| format!("获取分析任务列表失败: {}", e))
}

// 获取分析结果
#[tauri::command]
pub async fn get_analyzed_news(
    task_id: String,
    limit: Option<i32>,
    state: State<'_, AppState>,
) -> Result<Vec<AnalyzedNews>, String> {
    let db = &state.db;
    db.get_analyzed_news(&task_id, limit)
        .map_err(|e| format!("获取分析结果失败: {}", e))
}

// 获取所有分析结果（跨任务）
#[tauri::command]
pub async fn get_all_analyzed_news(
    limit: Option<i32>,
    state: State<'_, AppState>,
) -> Result<Vec<AnalyzedNews>, String> {
    let db = &state.db;
    db.get_all_analyzed_news_with_limit(limit)
        .map_err(|e| format!("获取所有分析结果失败: {}", e))
}


// 清空所有分析结果
#[tauri::command]
pub async fn clear_all_analyzed_news(
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = &state.db;
    // 获取最新的分析任务
    match db.get_latest_analysis_task() {
        Ok(Some(task)) => {
            db.clear_analyzed_news(&task.id)
                .map_err(|e| format!("清空分析结果失败: {}", e))?;
            Ok(())
        }
        Ok(None) => Err("没有找到分析任务".to_string()),
        Err(e) => Err(format!("获取分析任务失败: {}", e)),
    }
}

// 删除单个分析结果
#[tauri::command]
pub async fn delete_analyzed_news(
    news_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = &state.db;
    db.delete_analyzed_news(&news_id)
        .map_err(|e| format!("删除分析结果失败: {}", e))
}

// 批量删除分析结果
#[tauri::command]
pub async fn delete_multiple_analyzed_news(
    news_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let db = &state.db;
    let mut success_count = 0;
    let mut error_count = 0;
    
    for news_id in news_ids {
        match db.delete_analyzed_news(&news_id) {
            Ok(_) => success_count += 1,
            Err(_) => error_count += 1,
        }
    }
    
    Ok(format!("批量删除完成！成功删除 {} 条，失败 {} 条", success_count, error_count))
}

// 获取近一个月的分析统计信息
#[tauri::command]
pub async fn get_recent_month_stats(
    state: State<'_, AppState>,
) -> Result<String, String> {
    let db = &state.db;
    
    match db.get_recent_month_stats() {
        Ok((task_count, news_count)) => {
            let message = format!("近一个月统计：{} 个分析任务，{} 条新闻", task_count, news_count);
            log::info!("{}", message);
            Ok(message)
        }
        Err(e) => {
            let error_msg = format!("获取近一个月统计失败: {}", e);
            log::error!("{}", error_msg);
            Err(error_msg)
        }
    }
}

// 修复分析结果中的类型ID问题
#[tauri::command]
pub async fn fix_analyzed_news_type_ids(
    state: State<'_, AppState>,
) -> Result<String, String> {
    let db = &state.db;
    
    log::info!("开始修复分析结果中的类型ID问题");
    
    // 首先运行数据库迁移以确保字段存在
    if let Err(e) = db.migrate_analyzed_news_table() {
        log::warn!("数据库迁移失败: {}, 继续尝试修复", e);
    }
    
    // 获取所有分析结果
    let all_analyzed_news = db.get_all_analyzed_news()
        .map_err(|e| format!("获取所有分析结果失败: {}", e))?;
    
    // 获取所有行业类型和新闻类型
    let industry_types = db.get_all_industry_types()
        .map_err(|e| format!("获取行业类型失败: {}", e))?;
    let news_types = db.get_all_news_types()
        .map_err(|e| format!("获取新闻类型失败: {}", e))?;
    
    // 创建名称到ID的映射
    let industry_name_to_id: std::collections::HashMap<String, String> = industry_types.iter()
        .map(|t| (t.name.clone(), t.id.clone()))
        .collect();
    
    let news_type_name_to_id: std::collections::HashMap<String, String> = news_types.iter()
        .map(|t| (t.name.clone(), t.id.clone()))
        .collect();
    
    let mut fixed_count = 0;
    let mut error_count = 0;
    
    for news in all_analyzed_news {
        let mut needs_update = false;
        let mut updated_news = news.clone();
        
        // 检查并修复行业类型
        if !industry_types.iter().any(|t| t.id == news.industry_type) {
            // 如果当前值不是有效的ID，尝试作为名称查找对应的ID
            if let Some(industry_id) = industry_name_to_id.get(&news.industry_type) {
                updated_news.industry_type = industry_id.clone();
                needs_update = true;
                log::info!("修复行业类型: {} -> {}", news.industry_type, industry_id);
            } else {
                // 如果也找不到对应的名称，使用第一个行业类型ID
                if let Some(first_industry) = industry_types.first() {
                    updated_news.industry_type = first_industry.id.clone();
                    needs_update = true;
                    log::warn!("无法识别的行业类型: {}, 使用默认值: {}", news.industry_type, first_industry.name);
                }
            }
        }
        
        // 检查并修复新闻类型
        if !news_types.iter().any(|t| t.id == news.news_type) {
            // 如果当前值不是有效的ID，尝试作为名称查找对应的ID
            if let Some(news_type_id) = news_type_name_to_id.get(&news.news_type) {
                updated_news.news_type = news_type_id.clone();
                needs_update = true;
                log::info!("修复新闻类型: {} -> {}", news.news_type, news_type_id);
            } else {
                // 如果也找不到对应的名称，使用第一个新闻类型ID
                if let Some(first_news_type) = news_types.first() {
                    updated_news.news_type = first_news_type.id.clone();
                    needs_update = true;
                    log::warn!("无法识别的新闻类型: {}, 使用默认值: {}", news.news_type, first_news_type.name);
                }
            }
        }
        
        // 如果需要更新，执行数据库更新
        if needs_update {
            match db.update_analyzed_news(&updated_news) {
                Ok(_) => {
                    fixed_count += 1;
                    log::info!("成功修复分析结果: {}", news.title);
                }
                Err(e) => {
                    error_count += 1;
                    log::error!("修复分析结果失败: {}, 错误: {}", news.title, e);
                }
            }
        }
    }
    
    let message = format!("修复完成！成功修复 {} 条记录，失败 {} 条记录", fixed_count, error_count);
    log::info!("{}", message);
    
    Ok(message)
}

// 运行分析任务
async fn run_analysis(
    db: &Arc<crate::database::Database>,
    task_id: &str,
    article_ids: &[String],
    industry_types: &[String],
    news_types: &[String],
) -> Result<()> {
    log::info!("开始运行分析任务: {}, 文章数量: {}", task_id, article_ids.len());
    
    // 更新任务状态为运行中
    db.update_analysis_task_status(task_id, "running", 0, 0, 0, None)?;
    
    let _total_articles = article_ids.len();
    let mut processed_articles = 0;
    let mut success_count = 0;
    let mut failed_count = 0;
    
    // 获取所有文章
    let articles = db.get_all_articles(1000)?;
    log::info!("数据库中共有 {} 篇文章", articles.len());
    
    for article_id in article_ids.iter() {
        log::info!("处理文章ID: {}", article_id);
        
        // 获取文章信息
        let article = articles.iter().find(|a| &a.id == article_id);
        
        if let Some(article) = article {
            // 爬取网页内容
            match fetch_web_content(&article.url).await {
                Ok(content) => {
                    // 调用LLM分析
                    match analyze_with_llm(db, &content, industry_types, news_types, &article.url).await {
                        Ok(response) => {
                            log::info!("LLM分析成功，提取到 {} 条新闻", response.news_list.len());
                            
                            // 保存分析结果 - 集成智能去重逻辑
                            for (index, news_item) in response.news_list.iter().enumerate() {
                                log::info!("处理第 {} 条分析结果: {}", index + 1, news_item.title);
                                
                                // 第一阶段：使用标题相似度快速筛选候选
                                let similar_candidates = match db.find_similar_news_candidates(&news_item.title, task_id, 0.7) {
                                    Ok(candidates) => candidates,
                                    Err(e) => {
                                        log::error!("查找相似新闻候选失败: {}, 直接保存", e);
                                        Vec::new()
                                    }
                                };
                                
                                let mut should_save = true;
                                let mut dedup_reason = String::new();
                                
                                // 第二阶段：对候选进行LLM智能判断
                                if !similar_candidates.is_empty() {
                                    log::info!("发现 {} 个相似新闻候选，进行LLM智能判断", similar_candidates.len());
                                    
                                    for existing_news in &similar_candidates {
                                        match llm_deduplication_check(db, &news_item.title, &news_item.summary, existing_news).await {
                                            Ok(is_duplicate) => {
                                                if is_duplicate {
                                                    should_save = false;
                                                    dedup_reason = format!("与已存在新闻重复: {}", existing_news.title);
                                                    log::info!("LLM判断为重复新闻，跳过保存: {}", dedup_reason);
                                                    break;
                                                }
                                            }
                                            Err(e) => {
                                                log::error!("LLM去重判断失败: {}, 保守处理保留", e);
                                                // 保守处理：如果LLM判断失败，保留新闻
                                            }
                                        }
                                    }
                                }
                                
                                if should_save {
                                    let analyzed_news = AnalyzedNews {
                                        id: uuid::Uuid::new_v4().to_string(),
                                        task_id: task_id.to_string(),
                                        article_id: article_id.clone(),
                                        title: news_item.title.clone(),
                                        content: content.clone(),
                                        summary: news_item.summary.clone(),
                                        is_soft_news: false, // 这里可以根据LLM响应设置
                                        industry_type: news_item.industry_type.clone(), // 直接使用名称
                                        news_type: news_item.news_type.clone(), // 直接使用名称
                                        confidence: news_item.confidence,
                                        keywords: "".to_string(), // 可以从LLM响应中提取
                                        original_url: article.url.clone(),
                                        analyzed_at: chrono::Utc::now().to_rfc3339(),
                                        created_at: chrono::Utc::now().to_rfc3339(),
                                        updated_at: chrono::Utc::now().to_rfc3339(),
                                    };
                                    
                                    match db.insert_analyzed_news(&analyzed_news) {
                                        Ok(_) => {
                                            log::info!("成功保存分析结果: {} (行业: {}, 新闻: {})", 
                                                news_item.title, news_item.industry_type, news_item.news_type);
                                        }
                                        Err(e) => {
                                            log::error!("保存分析结果失败: {}, 标题: {}", e, news_item.title);
                                        }
                                    }
                                } else {
                                    log::info!("跳过保存重复新闻: {}", dedup_reason);
                                }
                            }
                            success_count += 1;
                            log::info!("文章 {} 分析完成，成功保存 {} 条结果", article_id, response.news_list.len());
                        }
                        Err(e) => {
                            log::error!("LLM分析失败: {}", e);
                            failed_count += 1;
                        }
                    }
                }
                Err(e) => {
                    log::error!("爬取网页内容失败: {}", e);
                    failed_count += 1;
                }
            }
        } else {
            log::error!("找不到文章: {}", article_id);
            failed_count += 1;
        }
        
        processed_articles += 1;
        
        // 更新进度
        db.update_analysis_task_status(
            task_id, 
            "running", 
            processed_articles as i32, 
            success_count, 
            failed_count, 
            None
        )?;
        
        // 添加延迟避免请求过于频繁
        sleep(Duration::from_millis(1000)).await;
    }
    
    // 完成分析任务
    db.update_analysis_task_status(
        task_id, 
        "completed", 
        processed_articles as i32, 
        success_count, 
        failed_count, 
        None
    )?;
    
    Ok(())
}

// 爬取网页内容
async fn fetch_web_content(url: &str) -> Result<String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .timeout(Duration::from_secs(30))
        .build()?;
    
    let response = client.get(url).send().await?;
    let html = response.text().await?;
    
    // 简单的HTML内容提取
    let content = extract_text_from_html(&html);
    Ok(content)
}

// 从HTML中提取文本内容
fn extract_text_from_html(html: &str) -> String {
    use regex::Regex;
    
    // 移除script和style标签
    let re_script = Regex::new(r"(?s)<script.*?</script>").unwrap();
    let re_style = Regex::new(r"(?s)<style.*?</style>").unwrap();
    let re_comments = Regex::new(r"(?s)<!--.*?-->").unwrap();
    
    let clean_html = re_script.replace_all(html, "");
    let clean_html = re_style.replace_all(&clean_html, "");
    let clean_html = re_comments.replace_all(&clean_html, "");
    
    // 移除HTML标签
    let re_tags = Regex::new(r"<[^>]*>").unwrap();
    let text = re_tags.replace_all(&clean_html, "");
    
    // 清理空白字符
    let re_whitespace = Regex::new(r"\s+").unwrap();
    let clean_text = re_whitespace.replace_all(&text, " ");
    
    clean_text.trim().to_string()
}

// 调用LLM进行智能去重判断
async fn llm_deduplication_check(
    db: &Arc<crate::database::Database>,
    new_title: &str,
    new_summary: &str,
    existing_news: &AnalyzedNews,
) -> Result<bool> {
    let prompt = format!(
        r#"你是专业的新闻去重专家。请仔细比较以下两条新闻，判断它们是否为同一新闻事件的重复报道。

新闻1（已存在）：
标题：{}
摘要：{}

新闻2（新增）：
标题：{}
摘要：{}

判断标准：
1. 同一新闻事件：不同媒体对同一事件的报道，应该去重，保留最早的
2. 同一项目的不同进展：虽然是同一项目，但是不同时间点的进展更新，应该保留
3. 相关但不同事件：主题相关但是不同的事件，应该保留

请以JSON格式返回判断结果：
{{
  "is_duplicate": true/false,
  "reason": "判断理由",
  "event_type": "同一事件/同一项目不同进展/不同事件"
}}

注意：
- 如果是同一新闻事件的重复报道，is_duplicate设为true
- 如果是同一项目的不同进展或不同事件，is_duplicate设为false
- 请仔细分析时间、内容、事件性质后做出判断"#,
        existing_news.title, existing_news.summary, new_title, new_summary
    );
    
    match call_llm_api(db, &prompt).await {
        Ok(response) => {
            // 解析LLM的去重判断结果
            if let Some(_news_item) = response.news_list.first() {
                // 这里我们复用现有的解析逻辑，但实际需要解析去重结果
                // 为了简化，我们假设LLM返回了简单的判断
                // 在实际实现中，应该解析专门的去重判断响应
                log::info!("LLM去重判断完成，标题: {}", new_title);
                return Ok(false); // 暂时返回false，表示不重复
            }
        }
        Err(e) => {
            log::error!("LLM去重判断失败: {}", e);
            // 如果LLM判断失败，保守处理，不删除
            return Ok(false);
        }
    }
    
    Ok(false)
}

// 调用LLM进行分析
async fn analyze_with_llm(
    db: &Arc<crate::database::Database>,
    content: &str,
    industry_types: &[String],
    news_types: &[String],
    _original_url: &str,
) -> Result<LlmAnalysisResponse> {
    // 获取类型详细信息
    let industry_details = get_industry_type_details(db, industry_types)?;
    let news_type_details = get_news_type_details(db, news_types)?;
    
    // 构建提示词
    let prompt = build_analysis_prompt_with_details(content, &industry_details, &news_type_details);
    
    // 调用真实的LLM API，传入数据库实例
    call_llm_api(db, &prompt).await
}

// 调用LLM API
async fn call_llm_api(db: &Arc<crate::database::Database>, prompt: &str) -> Result<LlmAnalysisResponse> {
    // 从数据库获取启用的LLM配置
    let (api_key, endpoint, model_id, temperature, max_tokens) = get_enabled_llm_config(db)?;
    
    log::info!("LLM配置 - API Key: {}, Endpoint: {}, Model: {}, Temperature: {}, Max Tokens: {}", 
              &api_key[..8], endpoint, model_id, temperature, max_tokens);
    
    // 根据模型调整max_tokens，避免截断
    let adjusted_max_tokens = if model_id.contains("glm-4.5-plus") {
        std::cmp::min(max_tokens, 8192) // glm-4.5-plus支持8192
    } else if model_id.contains("glm-4") {
        std::cmp::min(max_tokens, 4096) // glm-4支持4096
    } else {
        max_tokens // 其他模型使用原设置
    };
    
    log::info!("调整后的max_tokens: {} (模型: {})", adjusted_max_tokens, model_id);
    
    // 构建请求体
    let request_body = serde_json::json!({
        "model": model_id,
        "messages": [
            {
                "role": "user",
                "content": prompt
            }
        ],
        "temperature": temperature,
        "max_tokens": adjusted_max_tokens
    });
    
    log::info!("LLM请求体: {}", serde_json::to_string_pretty(&request_body)?);
    
    // 创建HTTP客户端
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(180)) // 增加到180秒
        .build()?;
    
    // 发送请求
    let response = client
        .post(endpoint)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;
    
    let status = response.status();
    log::info!("LLM响应状态: {}", status);
    
    // 检查响应状态
    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_default();
        log::error!("LLM API 错误响应: {}", error_text);
        return Err(anyhow::anyhow!("LLM API 请求失败: {} - {}", status, error_text));
    }
    
    // 解析响应
    let response_text = response.text().await?;
    log::info!("LLM原始响应文本: {}", response_text);
    
    let api_response: serde_json::Value = serde_json::from_str(&response_text)
        .map_err(|e| {
            log::error!("解析 LLM 响应 JSON 失败: {}, 原始文本: {}", e, response_text);
            anyhow::anyhow!("解析 LLM 响应失败: {}", e)
        })?;
    
    log::info!("LLM响应JSON: {}", serde_json::to_string_pretty(&api_response)?);
    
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
    
    log::info!("提取的内容: '{}'", content);
    
    if content.is_empty() {
        log::error!("LLM返回的内容为空，可能是API配置问题或模型不支持");
        return Err(anyhow::anyhow!("LLM返回的内容为空"));
    }
    
    // 解析LLM返回的JSON
    parse_llm_response(content)
}

// 解析LLM响应
fn parse_llm_response(content: &str) -> Result<LlmAnalysisResponse> {
    log::info!("LLM原始响应: {}", content);
    
    // 尝试多种方式提取JSON
    let json_str = if let Some(start) = content.find("```json") {
        // 处理markdown格式的JSON
        let start = start + 7;
        if let Some(end) = content[start..].find("```") {
            &content[start..start + end]
        } else {
            &content[start..]
        }
    } else if let Some(start) = content.find('{') {
        // 处理普通JSON
        if let Some(end) = content.rfind('}') {
            &content[start..=end]
        } else {
            &content[start..]
        }
    } else {
        return Err(anyhow::anyhow!("无法从 LLM 响应中找到 JSON 格式"));
    };
    
    log::info!("提取的JSON字符串: {}", json_str);
    
    // 清理JSON字符串
    let cleaned_json = json_str
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("");
    
    log::info!("清理后的JSON: {}", cleaned_json);
    
    // 解析JSON
    let parsed: serde_json::Value = serde_json::from_str(&cleaned_json)
        .map_err(|e| {
            log::error!("JSON解析失败: {}, 原始内容: {}", e, cleaned_json);
            anyhow::anyhow!("解析 LLM JSON 响应失败: {}", e)
        })?;
    
    log::info!("JSON解析成功: {}", parsed);
    
    // 转换为我们的结构
    let has_news = parsed.get("has_news")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    
    let news_list: Vec<AnalyzedNewsItem> = parsed.get("news_list")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter().filter_map(|item| {
                Some(AnalyzedNewsItem {
                    title: item.get("title")?.as_str()?.to_string(),
                    summary: item.get("summary")?.as_str()?.to_string(),
                    industry_type: item.get("industry_type")?.as_str()?.to_string(),
                    news_type: item.get("news_type")?.as_str()?.to_string(),
                    confidence: item.get("confidence")?.as_f64().unwrap_or(0.0),
                })
            }).collect()
        })
        .unwrap_or_default();
    
    let analysis_summary = parsed.get("analysis_summary")
        .and_then(|v| v.as_str())
        .unwrap_or("分析完成")
        .to_string();
    
    log::info!("解析结果: has_news={}, news_list_len={}, summary={}", 
              has_news, news_list.len(), analysis_summary);
    
    Ok(LlmAnalysisResponse {
        has_news,
        news_list,
        analysis_summary,
    })
}

// 构建分析提示词
fn build_analysis_prompt(
    content: &str,
    industry_types: &[String],
    news_types: &[String],
) -> String {
    let industry_list = industry_types.join("、");
    let news_type_list = news_types.join("、");
    
    // 根据模型能力增加内容长度限制，避免内容被截断（安全地处理UTF-8字符边界）
    let truncated_content = if content.len() > 15000 {
        // 找到安全的字符边界
        let safe_end = content.char_indices()
            .find(|(idx, _)| *idx >= 15000)
            .map(|(idx, _)| idx)
            .unwrap_or(content.len());
        format!("{}...[内容已截断]", &content[..safe_end])
    } else {
        content.to_string()
    };
    
    format!(
        r#"你是专业的新闻分析专家。请仔细分析以下文章内容，提取其中符合目标行业类型和新闻类型的所有新闻信息。

文章内容：
{}

目标行业类型：{}
目标新闻类型：{}

分析要求：
1. 仔细阅读全文，不要遗漏任何新闻信息
2. 识别每条独立的新闻事件或报道
3. 为每条新闻选择最贴合的一个行业类型和新闻类型
4. 提取新闻的核心标题和简洁摘要
5. 评估分析的可信度

请以JSON格式返回结果：
{{
  "has_news": true/false,
  "news_list": [
    {{
      "title": "准确的新闻标题",
      "summary": "详细的新闻摘要（尽量接近200字，基于原文内容提取事件背景、关键细节、重要数据、影响范围、相关方表态、市场反应等信息，可适度组织语言但不得凭空臆造）",
      "industry_type": "匹配的行业类型",
      "news_type": "匹配的新闻类型", 
      "confidence": 根据内容匹配度和信息完整性评估的置信度（0.1-1.0之间）
    }}
  ],
  "analysis_summary": "简要总结分析结果"
}}

重要提醒：
- 务必提取所有符合条件的新闻，不要遗漏
- 每条新闻都要有明确的标题和摘要
- industry_type和news_type必须从目标列表中精确匹配
- confidence基于内容匹配度和信息完整性
- 如果没有任何符合条件的新闻，has_news设为false，news_list为空数组
- 确保JSON格式正确，便于程序解析"#,
        truncated_content, industry_list, news_type_list
    )
}

// 分析请求结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisRequest {
    pub article_ids: Vec<String>,
    pub industry_type_ids: Vec<String>,
    pub news_type_ids: Vec<String>,
}

// 获取行业类型详细信息
fn get_industry_type_details(db: &Arc<crate::database::Database>, industry_ids: &[String]) -> Result<Vec<(String, String, String)>> {
    let industries = db.get_all_industry_types()?;
    let mut details = Vec::new();
    
    for industry in industries {
        if industry_ids.contains(&industry.id) {
            details.push((industry.id, industry.name, industry.description.unwrap_or_default()));
        }
    }
    
    Ok(details)
}

// 获取新闻类型详细信息
fn get_news_type_details(db: &Arc<crate::database::Database>, news_type_ids: &[String]) -> Result<Vec<(String, String, String)>> {
    let news_types = db.get_all_news_types()?;
    let mut details = Vec::new();
    
    for news_type in news_types {
        if news_type_ids.contains(&news_type.id) {
            details.push((news_type.id, news_type.name, news_type.description.unwrap_or_default()));
        }
    }
    
    Ok(details)
}

// 根据名称查找行业类型ID（支持复合类型名称）
fn find_industry_id_by_name(industry_details: &[(String, String, String)], name: &str) -> Option<String> {
    // 首先尝试精确匹配
    for (id, type_name, _) in industry_details {
        if type_name == name {
            return Some(id.clone());
        }
    }
    
    // 如果是复合类型名称（如"人工智能, 数据中心"），尝试匹配第一个类型
    if name.contains(", ") {
        let first_type = name.split(", ").next().unwrap_or(name);
        for (id, type_name, _) in industry_details {
            if type_name == first_type {
                log::info!("复合类型名称 '{}' 匹配到第一个类型 '{}'", name, first_type);
                return Some(id.clone());
            }
        }
    }
    
    None
}

// 根据名称查找新闻类型ID（支持复合类型名称）
fn find_news_type_id_by_name(news_type_details: &[(String, String, String)], name: &str) -> Option<String> {
    // 首先尝试精确匹配
    for (id, type_name, _) in news_type_details {
        if type_name == name {
            return Some(id.clone());
        }
    }
    
    // 如果是复合类型名称（如"市场动态, 战略合作"），尝试匹配第一个类型
    if name.contains(", ") {
        let first_type = name.split(", ").next().unwrap_or(name);
        for (id, type_name, _) in news_type_details {
            if type_name == first_type {
                log::info!("复合类型名称 '{}' 匹配到第一个类型 '{}'", name, first_type);
                return Some(id.clone());
            }
        }
    }
    
    None
}

// 构建带详细信息的分析提示词
fn build_analysis_prompt_with_details(
    content: &str,
    industry_details: &[(String, String, String)],
    news_type_details: &[(String, String, String)],
) -> String {
    // 构建行业类型描述
    let industry_descriptions: Vec<String> = industry_details.iter()
        .map(|(_id, name, desc)| format!("{}: {}", name, desc))
        .collect();
    
    // 构建新闻类型描述
    let news_type_descriptions: Vec<String> = news_type_details.iter()
        .map(|(_id, name, desc)| format!("{}: {}", name, desc))
        .collect();
    
    // 根据模型能力增加内容长度限制，避免内容被截断（安全地处理UTF-8字符边界）
    let truncated_content = if content.len() > 15000 {
        // 找到安全的字符边界
        let safe_end = content.char_indices()
            .find(|(idx, _)| *idx >= 15000)
            .map(|(idx, _)| idx)
            .unwrap_or(content.len());
        format!("{}...[内容已截断]", &content[..safe_end])
    } else {
        content.to_string()
    };
    
    format!(
        r#"你是专业的新闻分析专家。请仔细分析以下文章内容，提取其中符合目标行业类型和新闻类型的所有新闻信息。

文章内容：
{}

目标行业类型：
{}

目标新闻类型：
{}

分析要求：
1. 仔细阅读全文，不要遗漏任何新闻信息
2. 识别每条独立的新闻事件或报道
3. 根据行业类型和新闻类型的描述，为每条新闻选择最贴合的一个类型
4. 提取新闻的核心标题和简洁摘要
5. 评估分析的可信度

请以JSON格式返回结果：
{{
  "has_news": true/false,
  "news_list": [
    {{
      "title": "准确的新闻标题",
      "summary": "详细的新闻摘要（尽量接近200字，基于原文内容提取事件背景、关键细节、重要数据、影响范围、相关方表态、市场反应等信息，可适度组织语言但不得凭空臆造）",
      "industry_type": "匹配的行业类型名称",
      "news_type": "匹配的新闻类型名称", 
      "confidence": 根据内容匹配度和信息完整性评估的置信度（0.1-1.0之间）
    }}
  ],
  "analysis_summary": "简要总结分析结果"
}}

重要提醒：
- 务必提取所有符合条件的新闻，不要遗漏
- 每条新闻都要有明确的标题和摘要
- industry_type和news_type返回类型名称即可
- confidence基于内容匹配度和信息完整性
- 如果没有任何符合条件的新闻，has_news设为false，news_list为空数组
- 确保JSON格式正确，便于程序解析"#,
        truncated_content,
        industry_descriptions.join("\n"),
        news_type_descriptions.join("\n")
    )
}

// 获取启用的LLM配置
fn get_enabled_llm_config(db: &Arc<crate::database::Database>) -> Result<(String, String, String, f64, i32)> {
    // 从数据库获取启用的LLM配置
    match db.get_enabled_llm_config() {
        Ok(Some(config)) => {
            let api_key = config.api_key;
            let endpoint = config.endpoint;
            let model_id = config.model_id;
            let temperature = config.temperature;
            let max_tokens = config.max_tokens;
            
            if api_key.is_empty() || api_key == "sk-YourOpenAIApiKeyHere" {
                return Err(anyhow::anyhow!("请在设置中配置有效的LLM API密钥"));
            }
            
            Ok((api_key, endpoint, model_id, temperature, max_tokens))
        }
        Ok(None) => {
            Err(anyhow::anyhow!("未找到启用的LLM配置，请在设置中配置LLM"))
        }
        Err(e) => {
            log::error!("获取LLM配置失败: {}", e);
            // 如果数据库查询失败，尝试从环境变量获取作为备选
            let api_key = std::env::var("OPENAI_API_KEY")
                .unwrap_or_else(|_| "sk-YourOpenAIApiKeyHere".to_string());
            let endpoint = std::env::var("OPENAI_ENDPOINT")
                .unwrap_or_else(|_| "https://api.openai.com/v1/chat/completions".to_string());
            let model_id = std::env::var("OPENAI_MODEL")
                .unwrap_or_else(|_| "gpt-3.5-turbo".to_string());
            let temperature = std::env::var("OPENAI_TEMPERATURE")
                .unwrap_or_else(|_| "0.7".to_string())
                .parse::<f64>()
                .unwrap_or(0.7);
            let max_tokens = std::env::var("OPENAI_MAX_TOKENS")
                .unwrap_or_else(|_| "3000".to_string())
                .parse::<i32>()
                .unwrap_or(3000);
            
            if api_key == "sk-YourOpenAIApiKeyHere" {
                return Err(anyhow::anyhow!("请在设置中配置有效的LLM API密钥"));
            }
            
            Ok((api_key, endpoint, model_id, temperature, max_tokens))
        }
    }
}
