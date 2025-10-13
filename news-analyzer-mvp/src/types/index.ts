export interface WeChatAccount {
  id: string
  name: string
  avatar: string
  vid: string
  token: string
  status: number
  is_banned: boolean
  created_at: string
  updated_at: string
}

export interface WeChatFeed {
  id: string
  mp_name: string
  mp_intro: string
  mp_cover: string
  status: number
  sync_time: number
  update_time: number
  created_at: string
  updated_at: string
}

export interface WeChatArticle {
  id: string
  mp_id: string
  title: string
  url: string
  pic_url: string | null
  publish_time: number
  created_at: string
  updated_at: string
}

export interface LoginQRCode {
  uuid: string
  scan_url: string
}

export interface LoginResult {
  vid?: string | null
  token?: string | null
  username?: string | null
  message?: string | null
}

// 设置相关类型
export interface LlmConfig {
  id: string;
  name: string;
  api_key: string;
  endpoint: string;
  model_id: string;
  temperature: number;
  max_tokens: number;
  enabled: boolean;
  created_at: string;
  updated_at: string;
}

export interface IndustryType {
  id: string;
  name: string;
  description?: string;
  icon: string;
  created_at: string;
  updated_at: string;
}

export interface NewsType {
  id: string;
  name: string;
  description?: string;
  icon: string;
  created_at: string;
  updated_at: string;
}

export interface AllSettings {
  llm_configs: LlmConfig[];
  industry_types: IndustryType[];
  news_types: NewsType[];
}

// 智能分析相关类型
export interface AnalysisRequest {
  article_ids: string[];
  industry_type_ids: string[];
  news_type_ids: string[];
}

export interface AnalysisTask {
  id: string;
  status: string; // "pending", "running", "completed", "failed"
  total_articles: number;
  processed_articles: number;
  success_count: number;
  failed_count: number;
  start_time: number;
  end_time?: number;
  error_message?: string;
  created_at: string;
  updated_at: string;
}

export interface AnalyzedNews {
  id: string;
  task_id: string;
  article_id: string;
  title: string;
  content: string;
  summary: string;
  is_soft_news: boolean;
  industry_type: string;
  news_type: string;
  confidence: number;
  keywords: string;
  original_url: string;
  analyzed_at: string;
  created_at: string;
  updated_at: string;
}
