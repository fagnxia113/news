use super::Database;
use super::models::*;
use rusqlite::params;
use rusqlite::OptionalExtension;
use anyhow::Result;

impl Database {
    // ========== 账号操作 ==========
    
    pub fn insert_account(&self, account: &WeChatAccount) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT INTO wechat_accounts (id, name, avatar, vid, token, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                account.id,
                account.name,
                account.avatar,
                account.vid,
                account.token,
                account.status,
                account.created_at,
                account.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_all_accounts(&self) -> Result<Vec<WeChatAccount>> {
        let conn = self.get_connection();
        let now = chrono::Utc::now().timestamp();
        
        let mut stmt = conn.prepare(
            "SELECT a.id, a.name, a.avatar, a.vid, a.token, a.status, a.created_at, a.updated_at,
                    CASE WHEN b.id IS NOT NULL AND b.banned_until > ?1 THEN 1 ELSE 0 END as is_banned
             FROM wechat_accounts a
             LEFT JOIN account_blacklist b ON a.id = b.account_id AND b.banned_until > ?1
             ORDER BY a.created_at DESC"
        )?;
        
        let accounts = stmt.query_map(params![now], |row| {
            Ok(WeChatAccount {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar: row.get(2)?,
                vid: row.get(3)?,
                token: row.get(4)?,
                status: row.get(5)?,
                is_banned: row.get(8)?, // 从查询结果获取黑名单状态
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(accounts)
    }
    
    pub fn update_account_status(&self, id: &str, status: i32) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE wechat_accounts SET status = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![status, id],
        )?;
        Ok(())
    }
    
    pub fn delete_account(&self, id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute("DELETE FROM wechat_accounts WHERE id = ?1", params![id])?;
        Ok(())
    }
    
    // ========== 订阅源操作 ==========
    
    pub fn insert_feed(&self, feed: &WeChatFeed) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT OR REPLACE INTO wechat_feeds (id, mp_name, mp_intro, mp_cover, status, sync_time, update_time, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                feed.id,
                feed.mp_name,
                feed.mp_intro,
                feed.mp_cover,
                feed.status,
                feed.sync_time,
                feed.update_time,
                feed.created_at,
                feed.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_all_feeds(&self) -> Result<Vec<WeChatFeed>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, mp_name, mp_intro, mp_cover, status, sync_time, update_time, has_history, created_at, updated_at
             FROM wechat_feeds ORDER BY update_time DESC"
        )?;
        
        let feeds = stmt.query_map([], |row| {
            Ok(WeChatFeed {
                id: row.get(0)?,
                mp_name: row.get(1)?,
                mp_intro: row.get(2)?,
                mp_cover: row.get(3)?,
                status: row.get(4)?,
                sync_time: row.get(5)?,
                update_time: row.get(6)?,
                has_history: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(feeds)
    }
    
    pub fn delete_feed(&self, id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute("DELETE FROM wechat_feeds WHERE id = ?1", params![id])?;
        Ok(())
    }
    
    pub fn update_feed_sync_time(&self, id: &str, sync_time: i64, has_history: i32) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE wechat_feeds SET sync_time = ?1, has_history = ?2, updated_at = datetime('now') WHERE id = ?3",
            params![sync_time, has_history, id],
        )?;
        Ok(())
    }
    
    // ========== 文章操作 ==========
    
    pub fn insert_article(&self, article: &WeChatArticle) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT OR IGNORE INTO wechat_articles (id, mp_id, title, pic_url, publish_time, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                article.id,
                article.mp_id,
                article.title,
                article.pic_url,
                article.publish_time,
                article.created_at,
                article.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_feed_articles(&self, feed_id: &str, limit: i32) -> Result<Vec<WeChatArticle>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, mp_id, title, pic_url, publish_time, created_at, updated_at
             FROM wechat_articles WHERE mp_id = ?1 ORDER BY publish_time DESC LIMIT ?2"
        )?;
        
        let articles = stmt.query_map(params![feed_id, limit], |row| {
            let article_id: String = row.get(0)?;
            Ok(WeChatArticle {
                id: row.get(0)?,
                mp_id: row.get(1)?,
                title: row.get(2)?,
                url: format!("https://mp.weixin.qq.com/s/{}", article_id), // 动态构造链接
                pic_url: row.get(3)?,
                publish_time: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(articles)
    }
    
    pub fn get_all_articles(&self, limit: i32) -> Result<Vec<WeChatArticle>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, mp_id, title, pic_url, publish_time, created_at, updated_at
             FROM wechat_articles ORDER BY publish_time DESC LIMIT ?1"
        )?;
        
        let articles = stmt.query_map(params![limit], |row| {
            let article_id: String = row.get(0)?;
            Ok(WeChatArticle {
                id: row.get(0)?,
                mp_id: row.get(1)?,
                title: row.get(2)?,
                url: format!("https://mp.weixin.qq.com/s/{}", article_id), // 动态构造链接
                pic_url: row.get(3)?,
                publish_time: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(articles)
    }
    
    // ========== 黑名单操作 ==========
    
    pub fn add_to_blacklist(&self, account_id: &str, reason: &str, banned_hours: i32) -> Result<()> {
        let conn = self.get_connection();
        let banned_until = chrono::Utc::now().timestamp() + (banned_hours as i64 * 3600);
        let id = uuid::Uuid::new_v4().to_string();
        
        // 先检查是否已经在黑名单中
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM account_blacklist WHERE account_id = ?1",
            params![account_id],
            |row| row.get(0),
        )?;
        
        if count == 0 {
            conn.execute(
                "INSERT INTO account_blacklist (id, account_id, reason, banned_until, created_at)
                 VALUES (?1, ?2, ?3, ?4, datetime('now'))",
                params![id, account_id, reason, banned_until],
            )?;
        }
        
        // 同时禁用账号
        self.update_account_status(account_id, 0)?;
        
        Ok(())
    }
    
    pub fn is_account_banned(&self, account_id: &str) -> Result<bool> {
        let conn = self.get_connection();
        let now = chrono::Utc::now().timestamp();
        
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM account_blacklist 
             WHERE account_id = ?1 AND banned_until > ?2",
            params![account_id, now],
            |row| row.get(0),
        )?;
        
        Ok(count > 0)
    }
    
    pub fn get_available_accounts(&self) -> Result<Vec<WeChatAccount>> {
        let conn = self.get_connection();
        let now = chrono::Utc::now().timestamp();
        
        let mut stmt = conn.prepare(
            "SELECT a.id, a.name, a.avatar, a.vid, a.token, a.status, a.created_at, a.updated_at
             FROM wechat_accounts a
             LEFT JOIN account_blacklist b ON a.id = b.account_id AND b.banned_until > ?1
             WHERE a.status = 1 AND b.id IS NULL
             ORDER BY a.created_at DESC"
        )?;
        
        let accounts = stmt.query_map(params![now], |row| {
            Ok(WeChatAccount {
                id: row.get(0)?,
                name: row.get(1)?,
                avatar: row.get(2)?,
                vid: row.get(3)?,
                token: row.get(4)?,
                status: row.get(5)?,
                is_banned: false, // 可用账号不在黑名单中
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(accounts)
    }
    
    pub fn cleanup_expired_blacklist(&self) -> Result<usize> {
        let conn = self.get_connection();
        let now = chrono::Utc::now().timestamp();
        
        let rows_affected = conn.execute(
            "DELETE FROM account_blacklist WHERE banned_until <= ?1",
            params![now],
        )?;
        
        Ok(rows_affected)
    }
    
    // ========== 设置相关操作 ==========
    
    // LLM 配置操作
    pub fn insert_llm_config(&self, config: &LlmConfig) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT INTO llm_configs (id, name, api_key, endpoint, model_id, temperature, max_tokens, enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                config.id,
                config.name,
                config.api_key,
                config.endpoint,
                config.model_id,
                config.temperature,
                config.max_tokens,
                config.enabled,
                config.created_at,
                config.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_all_llm_configs(&self) -> Result<Vec<LlmConfig>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, name, api_key, endpoint, model_id, temperature, max_tokens, enabled, created_at, updated_at
             FROM llm_configs ORDER BY created_at DESC"
        )?;
        
        let configs = stmt.query_map([], |row| {
            Ok(LlmConfig {
                id: row.get(0)?,
                name: row.get(1)?,
                api_key: row.get(2)?,
                endpoint: row.get(3)?,
                model_id: row.get(4)?,
                temperature: row.get(5)?,
                max_tokens: row.get(6)?,
                enabled: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(configs)
    }
    
    pub fn update_llm_config(&self, id: &str, config: &LlmConfig) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE llm_configs SET name = ?1, api_key = ?2, endpoint = ?3, model_id = ?4, 
             temperature = ?5, max_tokens = ?6, enabled = ?7, updated_at = datetime('now') WHERE id = ?8",
            params![
                config.name,
                config.api_key,
                config.endpoint,
                config.model_id,
                config.temperature,
                config.max_tokens,
                config.enabled,
                id,
            ],
        )?;
        Ok(())
    }
    
    pub fn delete_llm_config(&self, id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute("DELETE FROM llm_configs WHERE id = ?1", params![id])?;
        Ok(())
    }
    
    pub fn toggle_llm_config(&self, id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE llm_configs SET enabled = NOT enabled, updated_at = datetime('now') WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }
    
    pub fn get_enabled_llm_config(&self) -> Result<Option<LlmConfig>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, name, api_key, endpoint, model_id, temperature, max_tokens, enabled, created_at, updated_at
             FROM llm_configs WHERE enabled = 1 ORDER BY updated_at DESC LIMIT 1"
        )?;
        
        let config = stmt.query_row([], |row| {
            Ok(LlmConfig {
                id: row.get(0)?,
                name: row.get(1)?,
                api_key: row.get(2)?,
                endpoint: row.get(3)?,
                model_id: row.get(4)?,
                temperature: row.get(5)?,
                max_tokens: row.get(6)?,
                enabled: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        }).optional()?;
        
        Ok(config)
    }
    
    // 行业类型操作
    pub fn insert_industry_type(&self, industry_type: &IndustryType) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT INTO industry_types (id, name, description, icon, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                industry_type.id,
                industry_type.name,
                industry_type.description,
                industry_type.icon,
                industry_type.created_at,
                industry_type.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_all_industry_types(&self) -> Result<Vec<IndustryType>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, name, description, icon, created_at, updated_at
             FROM industry_types ORDER BY created_at DESC"
        )?;
        
        let types = stmt.query_map([], |row| {
            Ok(IndustryType {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                icon: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(types)
    }
    
    pub fn update_industry_type(&self, id: &str, industry_type: &IndustryType) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE industry_types SET name = ?1, description = ?2, icon = ?3, updated_at = datetime('now') WHERE id = ?4",
            params![
                industry_type.name,
                industry_type.description,
                industry_type.icon,
                id,
            ],
        )?;
        Ok(())
    }
    
    pub fn delete_industry_type(&self, id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute("DELETE FROM industry_types WHERE id = ?1", params![id])?;
        Ok(())
    }
    
    // 新闻类型操作
    pub fn insert_news_type(&self, news_type: &NewsType) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT INTO news_types (id, name, description, icon, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                news_type.id,
                news_type.name,
                news_type.description,
                news_type.icon,
                news_type.created_at,
                news_type.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_all_news_types(&self) -> Result<Vec<NewsType>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, name, description, icon, created_at, updated_at
             FROM news_types ORDER BY created_at DESC"
        )?;
        
        let types = stmt.query_map([], |row| {
            Ok(NewsType {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                icon: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(types)
    }
    
    pub fn update_news_type(&self, id: &str, news_type: &NewsType) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE news_types SET name = ?1, description = ?2, icon = ?3, updated_at = datetime('now') WHERE id = ?4",
            params![
                news_type.name,
                news_type.description,
                news_type.icon,
                id,
            ],
        )?;
        Ok(())
    }
    
    pub fn delete_news_type(&self, id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute("DELETE FROM news_types WHERE id = ?1", params![id])?;
        Ok(())
    }
    
    // 获取所有设置
    pub fn get_all_settings(&self) -> Result<AllSettings> {
        let llm_configs = self.get_all_llm_configs()?;
        let industry_types = self.get_all_industry_types()?;
        let news_types = self.get_all_news_types()?;
        
        Ok(AllSettings {
            llm_configs,
            industry_types,
            news_types,
        })
    }
    
    // ========== 智能分析操作 ==========
    
    // 分析任务操作
    pub fn insert_analysis_task(&self, task: &AnalysisTask) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "INSERT INTO analysis_tasks (id, status, total_articles, processed_articles, 
             success_count, failed_count, start_time, end_time, error_message, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                task.id,
                task.status,
                task.total_articles,
                task.processed_articles,
                task.success_count,
                task.failed_count,
                task.start_time,
                task.end_time,
                task.error_message,
                task.created_at,
                task.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_analysis_task(&self, task_id: &str) -> Result<Option<AnalysisTask>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, status, total_articles, processed_articles, success_count, failed_count,
             start_time, end_time, error_message, created_at, updated_at
             FROM analysis_tasks WHERE id = ?1"
        )?;
        
        let task = stmt.query_row(params![task_id], |row| {
            Ok(AnalysisTask {
                id: row.get(0)?,
                status: row.get(1)?,
                total_articles: row.get(2)?,
                processed_articles: row.get(3)?,
                success_count: row.get(4)?,
                failed_count: row.get(5)?,
                start_time: row.get(6)?,
                end_time: row.get(7)?,
                error_message: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        }).optional()?;
        
        Ok(task)
    }
    
    pub fn update_analysis_task_status(&self, task_id: &str, status: &str, processed_articles: i32, 
                                     success_count: i32, failed_count: i32, error_message: Option<String>) -> Result<()> {
        let conn = self.get_connection();
        let end_time = if status == "completed" || status == "failed" {
            Some(chrono::Utc::now().timestamp())
        } else {
            None
        };
        
        conn.execute(
            "UPDATE analysis_tasks SET status = ?1, processed_articles = ?2, 
             success_count = ?3, failed_count = ?4, error_message = ?5, 
             end_time = ?6, updated_at = datetime('now') WHERE id = ?7",
            params![
                status,
                processed_articles,
                success_count,
                failed_count,
                error_message,
                end_time,
                task_id,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_all_analysis_tasks(&self) -> Result<Vec<AnalysisTask>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, status, total_articles, processed_articles, success_count, failed_count,
             start_time, end_time, error_message, created_at, updated_at
             FROM analysis_tasks ORDER BY created_at DESC"
        )?;
        
        let tasks = stmt.query_map([], |row| {
            Ok(AnalysisTask {
                id: row.get(0)?,
                status: row.get(1)?,
                total_articles: row.get(2)?,
                processed_articles: row.get(3)?,
                success_count: row.get(4)?,
                failed_count: row.get(5)?,
                start_time: row.get(6)?,
                end_time: row.get(7)?,
                error_message: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(tasks)
    }
    
    pub fn get_latest_analysis_task(&self) -> Result<Option<AnalysisTask>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, status, total_articles, processed_articles, success_count, failed_count,
             start_time, end_time, error_message, created_at, updated_at
             FROM analysis_tasks ORDER BY created_at DESC LIMIT 1"
        )?;
        
        let task = stmt.query_row([], |row| {
            Ok(AnalysisTask {
                id: row.get(0)?,
                status: row.get(1)?,
                total_articles: row.get(2)?,
                processed_articles: row.get(3)?,
                success_count: row.get(4)?,
                failed_count: row.get(5)?,
                start_time: row.get(6)?,
                end_time: row.get(7)?,
                error_message: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        }).optional()?;
        
        Ok(task)
    }
    
    // 分析结果操作
    pub fn insert_analyzed_news(&self, news: &AnalyzedNews) -> Result<()> {
        let conn = self.get_connection();
        
        conn.execute(
            "INSERT INTO analyzed_news (id, task_id, article_id, title, content, summary, 
             is_soft_news, industry_type, news_type, confidence, keywords, original_url, analyzed_at, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                news.id,
                news.task_id,
                news.article_id,
                news.title,
                news.content,
                news.summary,
                news.is_soft_news,
                news.industry_type,
                news.news_type,
                news.confidence,
                news.keywords,
                news.original_url,
                news.analyzed_at,
                news.created_at,
                news.updated_at,
            ],
        )?;
        Ok(())
    }
    
    pub fn get_analyzed_news(&self, task_id: &str, limit: Option<i32>) -> Result<Vec<AnalyzedNews>> {
        let conn = self.get_connection();
        let limit_clause = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();
        let sql = format!(
            "SELECT id, task_id, article_id, title, content, summary, is_soft_news, 
             industry_type, news_type, confidence, keywords, original_url, analyzed_at, created_at, updated_at
             FROM analyzed_news WHERE task_id = ?1 ORDER BY created_at DESC{}",
            limit_clause
        );
        
        let mut stmt = conn.prepare(&sql)?;
        let news_list = stmt.query_map(params![task_id], |row| {
            Ok(AnalyzedNews {
                id: row.get(0)?,
                task_id: row.get(1)?,
                article_id: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                summary: row.get(5)?,
                is_soft_news: row.get(6)?,
                industry_type: row.get(7)?,
                news_type: row.get(8)?,
                confidence: row.get(9)?,
                keywords: row.get(10)?,
                original_url: row.get(11)?,
                analyzed_at: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(news_list)
    }
    
    pub fn clear_analyzed_news(&self, task_id: &str) -> Result<usize> {
        let conn = self.get_connection();
        let rows_affected = conn.execute(
            "DELETE FROM analyzed_news WHERE task_id = ?1",
            params![task_id],
        )?;
        Ok(rows_affected)
    }
    
    // 数据库迁移方法
    pub fn migrate_analyzed_news_table(&self) -> Result<()> {
        let conn = self.get_connection();
        
        // 检查所有字段是否存在
        let mut stmt = conn.prepare("PRAGMA table_info(analyzed_news)")?;
        let columns = stmt.query_map([], |row| {
            let column_name: String = row.get(1)?;
            Ok(column_name)
        })?;
        
        // 收集所有列名
        let column_names: Result<Vec<String>, _> = columns.collect();
        let column_names = column_names?;
        
        // 检查并添加 original_url 字段
        if !column_names.iter().any(|col| col == "original_url") {
            log::info!("正在添加 original_url 字段到 analyzed_news 表");
            conn.execute("ALTER TABLE analyzed_news ADD COLUMN original_url TEXT NOT NULL DEFAULT ''", [])?;
        }
        
        // 检查并添加 analyzed_at 字段
        if !column_names.iter().any(|col| col == "analyzed_at") {
            log::info!("正在添加 analyzed_at 字段到 analyzed_news 表");
            conn.execute("ALTER TABLE analyzed_news ADD COLUMN analyzed_at TEXT NOT NULL DEFAULT ''", [])?;
        }
        
        Ok(())
    }
    
    pub fn get_analyzed_news_by_filter(&self, task_id: &str, is_soft_news: Option<bool>, 
                                     industry_type: Option<String>, news_type: Option<String>) -> Result<Vec<AnalyzedNews>> {
        let conn = self.get_connection();
        
        let mut sql = String::from(
            "SELECT id, task_id, article_id, title, content, summary, is_soft_news, 
             industry_type, news_type, confidence, keywords, original_url, analyzed_at, created_at, updated_at
             FROM analyzed_news WHERE task_id = ?1"
        );
        
        let mut param_values: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(task_id.to_string())];
        
        if let Some(is_soft) = is_soft_news {
            sql.push_str(" AND is_soft_news = ?");
            param_values.push(Box::new(if is_soft { 1 } else { 0 }));
        }
        
        if let Some(industry) = &industry_type {
            sql.push_str(" AND industry_type = ?");
            param_values.push(Box::new(industry.clone()));
        }
        
        if let Some(news_type_filter) = &news_type {
            sql.push_str(" AND news_type = ?");
            param_values.push(Box::new(news_type_filter.clone()));
        }
        
        sql.push_str(" ORDER BY created_at DESC");
        
        let mut stmt = conn.prepare(&sql)?;
        let param_refs: Vec<&dyn rusqlite::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
        
        let news_list = stmt.query_map(&param_refs[..], |row| {
            Ok(AnalyzedNews {
                id: row.get(0)?,
                task_id: row.get(1)?,
                article_id: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                summary: row.get(5)?,
                is_soft_news: row.get(6)?,
                industry_type: row.get(7)?,
                news_type: row.get(8)?,
                confidence: row.get(9)?,
                keywords: row.get(10)?,
                original_url: row.get(11)?,
                analyzed_at: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(news_list)
    }
    
    // 获取所有分析结果（用于数据修复）
    pub fn get_all_analyzed_news(&self) -> Result<Vec<AnalyzedNews>> {
        let conn = self.get_connection();
        let mut stmt = conn.prepare(
            "SELECT id, task_id, article_id, title, content, summary, is_soft_news, 
             industry_type, news_type, confidence, keywords, original_url, analyzed_at, created_at, updated_at
             FROM analyzed_news ORDER BY created_at DESC"
        )?;
        
        let news_list = stmt.query_map([], |row| {
            Ok(AnalyzedNews {
                id: row.get(0)?,
                task_id: row.get(1)?,
                article_id: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                summary: row.get(5)?,
                is_soft_news: row.get(6)?,
                industry_type: row.get(7)?,
                news_type: row.get(8)?,
                confidence: row.get(9)?,
                keywords: row.get(10)?,
                original_url: row.get(11)?,
                analyzed_at: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        Ok(news_list)
    }
    
    // 获取所有分析结果（带限制，用于前端显示）
    pub fn get_all_analyzed_news_with_limit(&self, limit: Option<i32>) -> Result<Vec<AnalyzedNews>> {
        let conn = self.get_connection();
        
        log::info!("开始查询所有分析结果...");
        
        // 查询所有必要字段
        let limit_clause = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();
        let sql = format!(
            "SELECT id, task_id, article_id, title, content, summary, is_soft_news, 
             industry_type, news_type, confidence, keywords, original_url, analyzed_at, created_at, updated_at
             FROM analyzed_news ORDER BY created_at DESC{}",
            limit_clause
        );
        
        log::info!("执行SQL: {}", sql);
        
        let mut stmt = conn.prepare(&sql)?;
        let news_list = stmt.query_map([], |row| {
            Ok(AnalyzedNews {
                id: row.get(0)?,
                task_id: row.get(1)?,
                article_id: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                summary: row.get(5)?,
                is_soft_news: row.get(6)?,
                industry_type: row.get(7)?,
                news_type: row.get(8)?,
                confidence: row.get(9)?,
                keywords: row.get(10)?,
                original_url: row.get(11)?,
                analyzed_at: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        log::info!("查询完成，返回 {} 条记录", news_list.len());
        
        Ok(news_list)
    }
    
    // 更新分析结果（用于数据修复）
    pub fn update_analyzed_news(&self, news: &AnalyzedNews) -> Result<()> {
        let conn = self.get_connection();
        conn.execute(
            "UPDATE analyzed_news SET title = ?1, content = ?2, summary = ?3, is_soft_news = ?4, 
             industry_type = ?5, news_type = ?6, confidence = ?7, keywords = ?8, original_url = ?9, 
             analyzed_at = ?10, updated_at = datetime('now') WHERE id = ?11",
            params![
                news.title,
                news.content,
                news.summary,
                news.is_soft_news,
                news.industry_type,
                news.news_type,
                news.confidence,
                news.keywords,
                news.original_url,
                news.analyzed_at,
                news.id,
            ],
        )?;
        Ok(())
    }
    
    // 删除单个分析结果
    pub fn delete_analyzed_news(&self, news_id: &str) -> Result<()> {
        let conn = self.get_connection();
        conn.execute("DELETE FROM analyzed_news WHERE id = ?1", params![news_id])?;
        Ok(())
    }
    
    // ========== 智能新闻去重操作 ==========
    
    // 计算字符串相似度（使用简化的编辑距离算法）
    fn calculate_similarity(&self, s1: &str, s2: &str) -> f64 {
        if s1.is_empty() && s2.is_empty() {
            return 1.0;
        }
        if s1.is_empty() || s2.is_empty() {
            return 0.0;
        }
        
        let len1 = s1.chars().count();
        let len2 = s2.chars().count();
        let max_len = std::cmp::max(len1, len2);
        
        // 简化的编辑距离计算
        let mut dp = vec![vec![0; len2 + 1]; len1 + 1];
        
        for i in 0..=len1 {
            dp[i][0] = i;
        }
        for j in 0..=len2 {
            dp[0][j] = j;
        }
        
        let chars1: Vec<char> = s1.chars().collect();
        let chars2: Vec<char> = s2.chars().collect();
        
        for i in 1..=len1 {
            for j in 1..=len2 {
                if chars1[i-1] == chars2[j-1] {
                    dp[i][j] = dp[i-1][j-1];
                } else {
                    dp[i][j] = 1 + std::cmp::min(
                        std::cmp::min(dp[i-1][j], dp[i][j-1]),
                        dp[i-1][j-1]
                    );
                }
            }
        }
        
        let edit_distance = dp[len1][len2];
        1.0 - (edit_distance as f64 / max_len as f64)
    }
    
    // 检查是否存在相似的新闻标题（第一阶段快速筛选）- 支持跨批次去重
    pub fn find_similar_news_candidates(&self, title: &str, task_id: &str, similarity_threshold: f64) -> Result<Vec<AnalyzedNews>> {
        let conn = self.get_connection();
        
        // 计算一个月前的时间戳
        let one_month_ago = chrono::Utc::now().timestamp() - (30 * 24 * 60 * 60);
        
        // 查询当前批次和近一个月的所有新闻
        let mut stmt = conn.prepare(
            "SELECT id, task_id, article_id, title, content, summary, is_soft_news, 
             industry_type, news_type, confidence, keywords, original_url, analyzed_at, created_at, updated_at
             FROM analyzed_news 
             WHERE (task_id = ?1 OR created_at >= ?2)
             ORDER BY created_at ASC"
        )?;
        
        let existing_news = stmt.query_map(params![task_id, one_month_ago], |row| {
            Ok(AnalyzedNews {
                id: row.get(0)?,
                task_id: row.get(1)?,
                article_id: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                summary: row.get(5)?,
                is_soft_news: row.get(6)?,
                industry_type: row.get(7)?,
                news_type: row.get(8)?,
                confidence: row.get(9)?,
                keywords: row.get(10)?,
                original_url: row.get(11)?,
                analyzed_at: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
        
        // 预处理标题：移除常见的标点符号和空格，转换为小写
        let normalize_title = |s: &str| {
            s.chars()
                .filter(|c| !c.is_whitespace() && !matches!(c, '，' | '。' | '！' | '？' | ',' | '.' | '!' | '?' | '：' | ':' | '；' | ';'))
                .collect::<String>()
                .to_lowercase()
        };
        
        let normalized_new_title = normalize_title(title);
        let mut similar_candidates = Vec::new();
        
        for news in existing_news {
            // 跳过同一篇文章的不同新闻（同一文章ID）
            // 这里我们允许同一篇文章的不同新闻，因为可能包含多个独立事件
            
            let normalized_existing_title = normalize_title(&news.title);
            let similarity = self.calculate_similarity(&normalized_new_title, &normalized_existing_title);
            
            if similarity >= similarity_threshold {
                // 解析 created_at 字符串为时间戳
                let created_timestamp = news.created_at.parse::<chrono::DateTime<chrono::Utc>>()
                    .map(|dt| dt.timestamp())
                    .unwrap_or_else(|_| {
                        log::warn!("无法解析 created_at 时间戳: {}", news.created_at);
                        chrono::Utc::now().timestamp()
                    });
                
                let time_diff = chrono::Utc::now().timestamp() - created_timestamp;
                let days_ago = time_diff / (24 * 60 * 60);
                
                if news.task_id == task_id {
                    log::info!("发现同批次相似新闻候选: '{}' (相似度: {:.2})", news.title, similarity);
                } else {
                    log::info!("发现历史相似新闻候选: '{}' (相似度: {:.2}, {}天前)", news.title, similarity, days_ago);
                }
                
                similar_candidates.push(news);
            }
        }
        
        Ok(similar_candidates)
    }
    
    // 获取近一个月的分析结果统计
    pub fn get_recent_month_stats(&self) -> Result<(i64, i64)> {
        let conn = self.get_connection();
        
        // 计算一个月前的时间戳
        let one_month_ago = chrono::Utc::now().timestamp() - (30 * 24 * 60 * 60);
        
        // 统计近一个月的任务数量和新闻数量
        let task_count: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT task_id) FROM analysis_tasks WHERE created_at >= ?1",
            params![one_month_ago],
            |row| row.get(0),
        )?;
        
        let news_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM analyzed_news WHERE created_at >= ?1",
            params![one_month_ago],
            |row| row.get(0),
        )?;
        
        Ok((task_count, news_count))
    }
}
