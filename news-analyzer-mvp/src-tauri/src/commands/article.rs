use crate::database::models::WeChatArticle;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_feed_articles(
    feed_id: String,
    limit: Option<i32>,
    state: State<'_, AppState>,
) -> Result<Vec<WeChatArticle>, String> {
    let limit = limit.unwrap_or(0); // 0 表示返回所有文章
    state.db.get_feed_articles(&feed_id, limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_all_articles(
    limit: Option<i32>,
    state: State<'_, AppState>,
) -> Result<Vec<WeChatArticle>, String> {
    let limit = limit.unwrap_or(0); // 0 表示返回所有文章
    state.db.get_all_articles(limit)
        .map_err(|e| e.to_string())
}
