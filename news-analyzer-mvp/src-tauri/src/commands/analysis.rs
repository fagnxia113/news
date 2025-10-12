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

// 删除分析结果
#[tauri::command]
pub async fn delete_analyzed_news(
    id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = &state.db;
    // 这里需要实现删除单个分析结果的方法
    // 暂时返回成功
    Ok(())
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

// 运行分析任务
async fn run_analysis(
    db: &Arc<crate::database::Database>,
    task_id: &str,
    article_ids: &[String],
    industry_types: &[String],
    news_types: &[String],
) -> Result<()> {
    // 更新任务状态为运行中
    db.update_analysis_task_status(task_id, "running", 0, 0, 0, None)?;
    
    let total_articles = article_ids.len();
    let mut processed_articles = 0;
    let mut success_count = 0;
    let mut failed_count = 0;
    
    for (index, article_id) in article_ids.iter().enumerate() {
        // 获取文章信息
        let articles = db.get_all_articles(1000)?; // 获取所有文章，然后筛选
        let article = articles.iter().find(|a| &a.id == article_id);
        
        if let Some(article) = article {
            // 爬取网页内容
            match fetch_web_content(&article.url).await {
                Ok(content) => {
                    // 调用LLM分析
                    match analyze_with_llm(db, &content, industry_types, news_types, &article.url).await {
                        Ok(response) => {
                            // 保存分析结果
                            for news_item in response.news_list {
                                let analyzed_news = AnalyzedNews {
                                    id: uuid::Uuid::new_v4().to_string(),
                                    task_id: task_id.to_string(),
                                    article_id: article_id.clone(),
                                    title: news_item.title,
                                    content: content.clone(),
                                    summary: news_item.summary,
                                    is_soft_news: false, // 这里可以根据LLM响应设置
                                    industry_type: news_item.industry_type,
                                    news_type: news_item.news_type,
                                    confidence: news_item.confidence,
                                    keywords: "".to_string(), // 可以从LLM响应中提取
                                    created_at: chrono::Utc::now().to_rfc3339(),
                                    updated_at: chrono::Utc::now().to_rfc3339(),
                                };
                                
                                if let Err(e) = db.insert_analyzed_news(&analyzed_news) {
                                    log::error!("保存分析结果失败: {}", e);
                                }
                            }
                            success_count += 1;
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

// 调用LLM进行分析
async fn analyze_with_llm(
    db: &Arc<crate::database::Database>,
    content: &str,
    industry_types: &[String],
    news_types: &[String],
    original_url: &str,
) -> Result<LlmAnalysisResponse> {
    // 构建提示词
    let prompt = build_analysis_prompt(content, industry_types, news_types);
    
    // 调用真实的LLM API，传入数据库实例
    call_llm_api(db, &prompt).await
}

// 调用LLM API
async fn call_llm_api(db: &Arc<crate::database::Database>, prompt: &str) -> Result<LlmAnalysisResponse> {
    // 从数据库获取启用的LLM配置
    let (api_key, endpoint, model_id, temperature, max_tokens) = get_enabled_llm_config(db)?;
    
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
        "max_tokens": max_tokens
    });
    
    // 创建HTTP客户端
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    
    // 发送请求
    let response = client
        .post(endpoint)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;
    
    // 检查响应状态
    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        return Err(anyhow::anyhow!("LLM API 请求失败: {} - {}", status, error_text));
    }
    
    // 解析响应
    let response_text = response.text().await?;
    let api_response: serde_json::Value = serde_json::from_str(&response_text)
        .map_err(|e| anyhow::anyhow!("解析 LLM 响应失败: {}", e))?;
    
    // 提取内容
    let content = api_response
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .unwrap_or("");
    
    // 解析LLM返回的JSON
    parse_llm_response(content)
}

// 解析LLM响应
fn parse_llm_response(content: &str) -> Result<LlmAnalysisResponse> {
    // 尝试从响应中提取JSON
    let json_start = content.find('{');
    let json_end = content.rfind('}');
    
    if let (Some(start), Some(end)) = (json_start, json_end) {
        let json_str = &content[start..=end];
        
        // 解析JSON
        let parsed: serde_json::Value = serde_json::from_str(json_str)
            .map_err(|e| anyhow::anyhow!("解析 LLM JSON 响应失败: {}", e))?;
        
        // 转换为我们的结构
        let has_news = parsed.get("has_news")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        
        let news_list = parsed.get("news_list")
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
        
        Ok(LlmAnalysisResponse {
            has_news,
            news_list,
            analysis_summary,
        })
    } else {
        Err(anyhow::anyhow!("无法从 LLM 响应中提取有效的 JSON"))
    }
}

// 构建分析提示词
fn build_analysis_prompt(
    content: &str,
    industry_types: &[String],
    news_types: &[String],
) -> String {
    let industry_list = industry_types.join("、");
    let news_type_list = news_types.join("、");
    
    format!(
        r#"请分析以下文章内容，提取其中的新闻信息。

文章内容：
{}

请按照以下要求进行分析：
1. 判断文章是否包含真实的新闻信息
2. 如果包含新闻，提取每条新闻的标题、摘要
3. 判断每条新闻的行业类型：{}
4. 判断每条新闻的新闻类型：{}
5. 评估分析结果的可信度（0-1之间的数值）

请以JSON格式返回结果：
{{
  "has_news": true/false,
  "news_list": [
    {{
      "title": "新闻标题",
      "summary": "新闻摘要",
      "industry_type": "行业类型",
      "news_type": "新闻类型",
      "confidence": 0.85
    }}
  ],
  "analysis_summary": "分析总结"
}}

注意：
- 如果文章不包含真实新闻，has_news设为false，news_list为空数组
- 如果文章包含多条新闻，请全部提取
- 行业类型和新闻类型必须从给定的列表中选择
- confidence表示分析结果的可信度"#,
        content, industry_list, news_type_list
    )
}

// 分析请求结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisRequest {
    pub article_ids: Vec<String>,
    pub industry_type_ids: Vec<String>,
    pub news_type_ids: Vec<String>,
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
                .unwrap_or_else(|_| "2000".to_string())
                .parse::<i32>()
                .unwrap_or(2000);
            
            if api_key == "sk-YourOpenAIApiKeyHere" {
                return Err(anyhow::anyhow!("请在设置中配置有效的LLM API密钥"));
            }
            
            Ok((api_key, endpoint, model_id, temperature, max_tokens))
        }
    }
}

// 辅助函数：从类型列表中查找名称
fn find_type_name_by_id<T>(types: &[T], id: &str, name: &str) -> String {
    // 这里应该根据ID查找对应的名称
    // 暂时返回ID本身
    id.to_string()
}
