// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod database;
mod weread;
mod state;
mod rss;

use state::AppState;

fn main() {
    // 设置panic处理
    std::panic::set_hook(Box::new(|panic_info| {
        let location = panic_info.location().unwrap_or_else(|| std::panic::Location::caller());
        let message = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            s
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s
        } else {
            "Unknown panic message"
        };
        
        log::error!(
            "Panic occurred at {}:{}: {}",
            location.file(),
            location.line(),
            message
        );
        
        eprintln!("应用遇到严重错误: {} at {}:{}", message, location.file(), location.line());
    }));
    
    // 初始化日志
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();
    
    log::info!("应用启动中...");
    
    // 获取应用数据目录 - 使用系统临时目录避免触发文件监听
    let app_data_dir = std::env::temp_dir()
        .join("news-analyzer-mvp");
    
    // 确保数据目录存在
    std::fs::create_dir_all(&app_data_dir).unwrap_or_else(|e| {
        log::error!("Failed to create app data directory: {}", e);
        eprintln!("Failed to create app data directory: {}", e);
    });
    
    let db_path = app_data_dir.join("news_analyzer.db").to_string_lossy().to_string();
    log::info!("数据库路径: {}", db_path);
    
    // 初始化应用状态
    let app_state = match AppState::new(&db_path) {
        Ok(state) => {
            log::info!("应用状态初始化成功");
            state
        },
        Err(e) => {
            log::error!("Failed to initialize app state: {}", e);
            eprintln!("Failed to initialize app state: {}", e);
            std::process::exit(1);
        }
    };
    
    log::info!("开始运行Tauri应用...");
    
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            // 账号管理
            commands::get_login_qrcode,
            commands::check_login_status,
            commands::save_wechat_account,
            commands::get_all_accounts,
            commands::update_account_status,
            commands::delete_account,
            
            // 订阅源管理
            commands::add_feed_from_url,
            commands::get_all_feeds,
            commands::delete_feed,
            commands::refresh_feed,
            commands::refresh_all_feeds,
            commands::debug_database_info,
            
            // RSS订阅源管理
            commands::add_rss_feed,
            commands::get_all_rss_feeds,
            commands::delete_rss_feed,
            commands::refresh_rss_feed,
            commands::refresh_all_rss_feeds,
            commands::validate_rss_url,
            
            // 文章管理
            commands::get_feed_articles,
            commands::get_all_articles,
            commands::get_rss_articles_debug,
            commands::debug_articles,
            
            // LLM 配置管理
            commands::add_llm_config,
            commands::update_llm_config,
            commands::delete_llm_config,
            commands::toggle_llm_config,
            commands::test_llm_connection,
            
            // 提示词模板管理
            commands::add_prompt_template,
            commands::update_prompt_template,
            commands::delete_prompt_template,
            commands::get_default_prompt_template,
            commands::create_default_prompt_templates,
            
            // 智能分析
            commands::start_analysis,
            commands::get_analysis_task,
            commands::get_analysis_tasks,
            commands::get_analyzed_news,
            commands::get_all_analyzed_news,
            commands::clear_all_analyzed_news,
            commands::delete_analyzed_news,
            commands::delete_multiple_analyzed_news,
            commands::fix_analyzed_news_type_ids,
            commands::get_recent_month_stats,
            
            // 设置管理
            commands::load_all_settings,
            commands::reset_settings,
            commands::export_settings,
            commands::import_settings,
        ])
        .run(tauri::generate_context!());
    
    match result {
        Ok(_) => {
            log::info!("应用正常退出");
        }
        Err(e) => {
            log::error!("应用运行出错: {}", e);
            eprintln!("error while running tauri application: {}", e);
            std::process::exit(1);
        }
    }
}
