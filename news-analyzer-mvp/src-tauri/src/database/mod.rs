pub mod models;
pub mod operations;

use rusqlite::{Connection, Result};
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: &str) -> Result<Self> {
        let mut conn = Connection::open(db_path)?;
        
        // 启用外键约束
        conn.execute("PRAGMA foreign_keys = ON", [])?;
        
        // 执行初始化脚本
        conn.execute_batch(include_str!("../sql/schema.sql"))?;
        
        // 检查并添加缺失的字段（用于数据库迁移）
        Self::migrate_database(&mut conn)?;
        
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
    
    /// 数据库迁移：添加新字段
    fn migrate_database(conn: &mut Connection) -> Result<()> {
        // 检查 wechat_feeds 表是否有 has_history 字段
        {
            let mut stmt = conn.prepare("PRAGMA table_info(wechat_feeds)")?;
            let columns: Vec<String> = stmt.query_map([], |row| {
                Ok(row.get::<_, String>(1)?)
            })?.collect::<Result<Vec<_>, _>>()?;
            
            if !columns.contains(&"has_history".to_string()) {
                log::info!("检测到旧版本数据库，添加 has_history 字段");
                conn.execute(
                    "ALTER TABLE wechat_feeds ADD COLUMN has_history INTEGER NOT NULL DEFAULT 1",
                    [],
                )?;
            }
        } // stmt 在这里被 drop
        
        // 检查 account_blacklist 表是否存在
        {
            let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='account_blacklist'")?;
            let blacklist_exists: Vec<String> = stmt.query_map([], |row| {
                Ok(row.get::<_, String>(0)?)
            })?.collect::<Result<Vec<_>, _>>()?;
            
            if blacklist_exists.is_empty() {
                log::info!("创建 account_blacklist 表");
                conn.execute(
                    "CREATE TABLE account_blacklist (
                        id TEXT PRIMARY KEY,
                        account_id TEXT NOT NULL,
                        reason TEXT NOT NULL,
                        banned_until INTEGER NOT NULL,
                        created_at TEXT NOT NULL,
                        FOREIGN KEY (account_id) REFERENCES wechat_accounts(id) ON DELETE CASCADE
                    )",
                    [],
                )?;
                
                // 创建索引
                conn.execute("CREATE INDEX idx_account_blacklist_account_id ON account_blacklist(account_id)", [])?;
                conn.execute("CREATE INDEX idx_account_blacklist_banned_until ON account_blacklist(banned_until)", [])?;
            }
        } // stmt 在这里被 drop
        
        // 检查并创建设置相关的表
        Self::migrate_settings_tables(conn)?;
        
        Ok(())
    }
    
    /// 迁移设置相关的表
    fn migrate_settings_tables(conn: &mut Connection) -> Result<()> {
        // 检查 llm_configs 表是否存在
        let llm_configs_exists = {
            let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='llm_configs'")?;
            let results: Vec<String> = stmt.query_map([], |row| {
                Ok(row.get::<_, String>(0)?)
            })?.collect::<Result<Vec<_>, _>>()?;
            !results.is_empty()
        };
        
        if llm_configs_exists {
            // 检查表结构并迁移
            let columns = {
                let mut stmt = conn.prepare("PRAGMA table_info(llm_configs)")?;
                let x = stmt.query_map([], |row| {
                    Ok(row.get::<_, String>(1)?)
                })?.collect::<Result<Vec<_>, _>>()?;
                x
            };
            
            // 如果有旧的 provider 字段，需要迁移
            if columns.contains(&"provider".to_string()) {
                log::info!("检测到旧版本 llm_configs 表，执行数据库迁移：移除 provider 字段");
                
                // 执行真正的表重建迁移
                Self::force_recreate_llm_configs_table(conn)?;
                
            } else if !columns.contains(&"model_id".to_string()) {
                log::info!("检测到旧版本 llm_configs 表，添加 model_id 字段");
                conn.execute(
                    "ALTER TABLE llm_configs ADD COLUMN model_id TEXT NOT NULL DEFAULT ''",
                    [],
                )?;
            }
        } else {
            log::info!("创建 llm_configs 表");
            conn.execute(
                "CREATE TABLE llm_configs (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    api_key TEXT NOT NULL,
                    endpoint TEXT NOT NULL,
                    model_id TEXT NOT NULL,
                    temperature REAL NOT NULL DEFAULT 0.7,
                    max_tokens INTEGER NOT NULL DEFAULT 2000,
                    enabled BOOLEAN NOT NULL DEFAULT 1,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )",
                [],
            )?;
            
            // 创建索引
            conn.execute("CREATE INDEX idx_llm_configs_enabled ON llm_configs(enabled)", [])?;
        }
        
        // 检查 industry_types 表是否存在
        let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='industry_types'")?;
        let industry_types_exists: Vec<String> = stmt.query_map([], |row| {
            Ok(row.get::<_, String>(0)?)
        })?.collect::<Result<Vec<_>, _>>()?;
        
        if industry_types_exists.is_empty() {
            log::info!("创建 industry_types 表");
            conn.execute(
                "CREATE TABLE industry_types (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL UNIQUE,
                    description TEXT,
                    icon TEXT NOT NULL DEFAULT '🏭',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )",
                [],
            )?;
            
            // 创建索引
            conn.execute("CREATE INDEX idx_industry_types_name ON industry_types(name)", [])?;
        }
        
        // 检查 news_types 表是否存在
        let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='news_types'")?;
        let news_types_exists: Vec<String> = stmt.query_map([], |row| {
            Ok(row.get::<_, String>(0)?)
        })?.collect::<Result<Vec<_>, _>>()?;
        
        if news_types_exists.is_empty() {
            log::info!("创建 news_types 表");
            conn.execute(
                "CREATE TABLE news_types (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL UNIQUE,
                    description TEXT,
                    icon TEXT NOT NULL DEFAULT '📰',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )",
                [],
            )?;
            
            // 创建索引
            conn.execute("CREATE INDEX idx_news_types_name ON news_types(name)", [])?;
        }
        
        Ok(())
    }
    
    /// 强制重建 llm_configs 表（用于删除旧字段）
    fn force_recreate_llm_configs_table(conn: &mut Connection) -> Result<()> {
        log::info!("强制重建 llm_configs 表以移除 provider 字段");
        
        // 开始事务
        let tx = conn.transaction()?;
        
        // 重命名旧表
        tx.execute("ALTER TABLE llm_configs RENAME TO llm_configs_old", [])?;
        
        // 创建新表
        tx.execute(
            "CREATE TABLE llm_configs (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                api_key TEXT NOT NULL,
                endpoint TEXT NOT NULL,
                model_id TEXT NOT NULL,
                temperature REAL NOT NULL DEFAULT 0.7,
                max_tokens INTEGER NOT NULL DEFAULT 2000,
                enabled BOOLEAN NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;
        
        // 创建索引
        tx.execute("CREATE INDEX idx_llm_configs_enabled ON llm_configs(enabled)", [])?;
        
        // 复制数据（排除旧字段，处理可能的 NULL 值）
        tx.execute(
            "INSERT INTO llm_configs (id, name, api_key, endpoint, model_id, temperature, max_tokens, enabled, created_at, updated_at)
             SELECT id, name, api_key, endpoint, 
                    COALESCE(model_id, COALESCE(provider, '')) as model_id,
                    temperature, max_tokens, enabled, created_at, updated_at
             FROM llm_configs_old",
            [],
        )?;
        
        // 删除旧表
        tx.execute("DROP TABLE llm_configs_old", [])?;
        
        // 提交事务
        tx.commit()?;
        
        Ok(())
    }
    
    pub fn get_connection(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap()
    }
}
