# 现在开始！Cursor 实操指南

既然你已经安装了 Cursor，我们现在就开始创建项目！

---

## 🚀 第一步：创建项目（10分钟）

### 1.1 打开终端创建项目

```bash
# 打开命令行（CMD/PowerShell/Windows Terminal）
# 导航到你的工作目录
cd D:\Projects  # 改成你的路径

# 创建 Tauri 项目
npm create tauri-app@latest

# 按提示选择：
# ✔ Project name: news-analyzer-desktop
# ✔ Choose which language to use for your frontend: TypeScript / JavaScript
# ✔ Choose your package manager: npm
# ✔ Choose your UI template: Vue
# ✔ Choose your UI flavor: TypeScript

# 等待创建完成（会自动安装依赖）
```

### 1.2 在 Cursor 中打开项目

```bash
cd news-analyzer-desktop
cursor .

# 或者：
# 打开 Cursor -> File -> Open Folder -> 选择 news-analyzer-desktop 文件夹
```

---

## 📝 第二步：配置项目上下文（5分钟）

### 2.1 创建项目规则文件

在 Cursor 中：

**① 按 `Ctrl+N` 创建新文件**

**② 粘贴以下内容**：

```
# .cursorrules

你是一个 Tauri + Rust + Vue 3 专家。

## 项目信息
- 项目名：新闻分析器桌面应用
- 技术栈：Tauri 2.0 + Vue 3 + TypeScript + Rust + SQLite
- 目标平台：Windows 11

## 代码规范
- Rust: snake_case 命名，使用 anyhow::Result
- TypeScript: camelCase，严格类型
- Vue: Composition API，<script setup lang="ts">

## 项目结构
src-tauri/src/
  - commands/      # Tauri 命令
  - database/      # 数据库操作
  - weread/        # 微信读书 API
  - llm/           # LLM 分析
  - utils/         # 工具函数

src/
  - components/    # Vue 组件
  - composables/   # 组合式函数
  - types/         # TypeScript 类型

## 关键依赖
- Rust: rusqlite, reqwest, serde, tokio
- Vue: @tauri-apps/api

## 注意事项
- 所有 Tauri 命令必须在 lib.rs 中注册
- 使用 log::info! 记录关键操作
- 错误要转换为 String 返回给前端
```

**③ 保存为 `.cursorrules`**（Ctrl+S）

### 2.2 创建项目上下文文档

**① 再次按 `Ctrl+N`**

**② 粘贴以下内容**：

```markdown
# 项目上下文

## 核心功能
1. 微信账号管理（扫码登录）
2. 微信公众号订阅源管理
3. 文章自动采集
4. LLM 智能分析（行业分类、类型识别、摘要生成）
5. 分析结果展示和导出

## 数据模型
### WeChatAccount
- id, name, avatar, vid, cookies, status, created_at, updated_at

### WeChatFeed  
- id, account_id, mp_id, mp_name, mp_avatar, mp_intro, status, last_updated

### WeChatArticle
- id, feed_id, article_id, title, url, content, description, cover, author, publish_time

### LLMModel
- id, name, api_url, api_key, model, timeout, enabled, is_default

### AnalysisResult
- id, article_id, article_title, article_url, industry, news_type, summary, confidence

## 微信读书 API
- 基础URL: https://weread.qq.com
- 登录：扫码 -> 轮询状态 -> 获取 cookies
- 订阅源：获取已关注公众号列表
- 文章：根据公众号ID获取文章列表

## 工作流程
1. 用户扫码登录微信账号
2. 获取已关注的公众号列表
3. 添加订阅源到系统
4. 定期刷新获取最新文章
5. 选择文章进行 LLM 分析
6. 查看和导出分析结果
```

**③ 保存为 `PROJECT_CONTEXT.md`**

---

## 🔧 第三步：添加 Rust 依赖（3分钟）

### 3.1 打开 Cargo.toml

在 Cursor 左侧文件树中：

**`src-tauri` -> `Cargo.toml`**

### 3.2 使用 AI 添加依赖

**① 选中 `[dependencies]` 整个部分**

**② 按 `Ctrl+K`（打开 AI 内联编辑）**

**③ 输入提示词**：

```
在现有依赖的基础上，添加以下依赖：

serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.35", features = ["full"] }
rusqlite = { version = "0.30", features = ["bundled"] }
reqwest = { version = "0.11", features = ["json", "cookies"] }
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
log = "0.4"
env_logger = "0.11"
anyhow = "1.0"
thiserror = "1.0"
aes-gcm = "0.10"
base64 = "0.21"
scraper = "0.18"
ammonia = "3.3"
regex = "1.10"
urlencoding = "2.1"

保持原有依赖不变，只添加新的。
```

**④ 按 `Tab` 接受 AI 生成的代码**

**⑤ `Ctrl+S` 保存**

---

## 🗄️ 第四步：创建数据库模块（20分钟）

### 4.1 创建目录结构

在 Cursor 中：

**① 在 `src-tauri/src` 上右键 -> New Folder -> 输入 `database`**

**② 在 `database` 文件夹上右键 -> New File -> 依次创建**：
- `mod.rs`
- `models.rs`
- `operations.rs`

**③ 在 `src-tauri` 上右键 -> New Folder -> 输入 `sql`**

**④ 在 `sql` 文件夹上右键 -> New File -> `schema.sql`**

### 4.2 生成数据模型

**① 打开 `src-tauri/src/database/models.rs`**

**② 按 `Ctrl+L` 打开 Chat**

**③ 输入以下提示词**：

```
创建 Rust 数据模型，每个都需要 #[derive(Debug, Clone, Serialize, Deserialize)]

1. WeChatAccount
   - id: String
   - name: String
   - avatar: String
   - vid: String
   - cookies: String
   - status: i32
   - created_at: String
   - updated_at: String

2. WeChatFeed
   - id: String
   - account_id: String
   - mp_id: String
   - mp_name: String
   - mp_avatar: String
   - mp_intro: String
   - status: i32
   - last_updated: Option<String>
   - created_at: String
   - updated_at: String

3. WeChatArticle
   - id: String
   - feed_id: String
   - article_id: String
   - title: String
   - url: String
   - content: String
   - description: Option<String>
   - cover: Option<String>
   - author: Option<String>
   - publish_time: i64
   - created_at: String
   - updated_at: String

4. LLMModel
   - id: String
   - name: String
   - api_url: String
   - api_key: String
   - model: String
   - timeout: i32
   - enabled: bool
   - is_default: bool
   - description: Option<String>
   - created_at: String
   - updated_at: String

5. IndustryTag
   - id: String
   - name: String
   - color: String
   - created_at: String
   - updated_at: String

6. NewsTypeTag
   - id: String
   - name: String
   - color: String
   - created_at: String
   - updated_at: String

7. AnalysisResult
   - id: String
   - article_id: String
   - source_type: String
   - article_title: Option<String>
   - article_url: Option<String>
   - industry: Option<String>
   - news_type: Option<String>
   - summary: Option<String>
   - confidence: f32
   - is_duplicate: bool
   - duplicate_of: Option<String>
   - created_at: i64

请生成完整代码，包含必要的 use 语句。
```

**④ 点击 "Insert at Cursor" 或直接复制代码到文件**

**⑤ `Ctrl+S` 保存**

### 4.3 生成数据库 SQL

**① 打开 `src-tauri/sql/schema.sql`**

**② 在 Chat 中输入**：

```
根据刚才的数据模型，生成 SQLite 建表 SQL。

要求：
1. 所有表使用 CREATE TABLE IF NOT EXISTS
2. 添加主键、外键约束
3. 添加必要的索引（id, status, created_at 等）
4. 字段类型匹配 Rust 模型
5. 添加 dedup_config 表（单例表，id 固定为 1）

请生成完整的 schema.sql
```

**③ 复制生成的 SQL 到文件**

**④ `Ctrl+S` 保存**

### 4.4 生成数据库核心代码

**① 打开 `src-tauri/src/database/mod.rs`**

**② 按 `Ctrl+K`**

**③ 输入**：

```
创建 Database 结构体：

pub mod models;
pub mod operations;

use rusqlite::{Connection, Result};
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: &str) -> Result<Self> {
        // 打开数据库
        // 启用外键: PRAGMA foreign_keys = ON
        // 执行 schema: include_str!("../../sql/schema.sql")
        // 返回 Self
    }
    
    pub fn get_connection(&self) -> std::sync::MutexGuard<Connection> {
        self.conn.lock().unwrap()
    }
}
```

**④ 接受生成的代码**

### 4.5 生成数据库操作

**① 打开 `src-tauri/src/database/operations.rs`**

**② 在 Chat 中输入**：

```
实现 Database 的数据库操作方法：

use super::Database;
use super::models::*;
use rusqlite::params;
use anyhow::Result;

impl Database {
    // 账号操作
    pub fn insert_account(&self, account: &WeChatAccount) -> Result<()>
    pub fn get_account(&self, id: &str) -> Result<WeChatAccount>
    pub fn get_all_accounts(&self) -> Result<Vec<WeChatAccount>>
    pub fn update_account_cookies(&self, id: &str, cookies: &str) -> Result<()>
    pub fn update_account_status(&self, id: &str, status: i32) -> Result<()>
    pub fn delete_account(&self, id: &str) -> Result<()>
    
    // 订阅源操作
    pub fn insert_feed(&self, feed: &WeChatFeed) -> Result<()>
    pub fn get_feed(&self, id: &str) -> Result<WeChatFeed>
    pub fn get_all_feeds(&self) -> Result<Vec<WeChatFeed>>
    pub fn update_feed_last_updated(&self, id: &str) -> Result<()>
    pub fn delete_feed(&self, id: &str) -> Result<()>
    
    // 文章操作
    pub fn insert_article(&self, article: &WeChatArticle) -> Result<()>
    pub fn get_article(&self, id: &str) -> Result<WeChatArticle>
    pub fn get_feed_articles(&self, feed_id: &str) -> Result<Vec<WeChatArticle>>
    pub fn article_exists(&self, url: &str) -> Result<bool>
    
    // LLM 模型操作
    pub fn insert_llm_model(&self, model: &LLMModel) -> Result<()>
    pub fn get_default_llm_model(&self) -> Result<LLMModel>
    pub fn get_all_llm_models(&self) -> Result<Vec<LLMModel>>
    
    // 标签操作
    pub fn get_all_industry_tags(&self) -> Result<Vec<IndustryTag>>
    pub fn get_all_news_type_tags(&self) -> Result<Vec<NewsTypeTag>>
    
    // 分析结果操作
    pub fn insert_analysis_result(&self, result: &AnalysisResult) -> Result<()>
    pub fn get_all_analysis_results(&self) -> Result<Vec<AnalysisResult>>
    pub fn delete_analysis_result(&self, id: &str) -> Result<()>
}

使用 self.get_connection() 获取连接。
每个方法实现完整的 SQL 查询。
```

**③ 如果代码太长，可以分批生成**：

```
先生成账号操作的 5 个方法
```

然后：

```
继续生成订阅源操作的方法
```

### 4.6 验证数据库模块

**在终端中（Cursor 底部的 Terminal）**：

```bash
cd src-tauri
cargo check
```

**如果有错误**：

1. **复制错误信息**
2. **在 Chat 中粘贴**：

```
遇到以下编译错误，请帮我修复：

[粘贴错误信息]
```

3. **按照 AI 建议修改**
4. **再次 `cargo check`**

---

## 🔌 第五步：创建微信读书 API 客户端（30分钟）

### 5.1 创建模块结构

**在 `src-tauri/src` 下创建 `weread` 文件夹和文件**：

```
weread/
  - mod.rs
  - client.rs
  - login.rs
  - feed.rs
  - article.rs
```

### 5.2 使用 Composer 批量生成

**① 按 `Ctrl+Shift+I` 打开 Composer**

**② 在文件选择中，添加刚创建的 5 个文件**

**③ 输入提示词**：

```
创建微信读书 API 客户端模块，参考 wewe-rss 项目。

基础 URL: https://weread.qq.com

## client.rs
创建 WeReadClient 结构体：
- client: reqwest::Client
- cookie_jar: Arc<Jar>
- base_url: String

方法：
- new() -> Self
- restore_from_cookies(&self, cookies: &str) -> anyhow::Result<()>
- extract_cookies(&self) -> String

## login.rs
数据结构：
- LoginQRCode { qrcode_url: String, login_token: String }
- LoginResult { vid: String, name: String, avatar: String, cookies: String }

实现 WeReadClient 的方法：
- get_login_qrcode(&self) -> Result<LoginQRCode>
- check_login_status(&self, login_token: &str) -> Result<Option<LoginResult>>

登录流程：
1. 访问 /web/login 获取二维码
2. 轮询 /web/login/check 检查状态
3. 成功后获取用户信息

## feed.rs
数据结构：
- MPInfo { mp_id: String, mp_name: String, mp_avatar: String, mp_intro: String }

实现方法：
- get_subscribed_mps(&self) -> Result<Vec<MPInfo>>
- search_mp(&self, keyword: &str) -> Result<Vec<MPInfo>>

## article.rs
数据结构：
- Article { article_id, title, url, content, description, cover, author, publish_time }

实现方法：
- get_mp_articles(&self, mp_id: &str, offset: u32, limit: u32) -> Result<Vec<Article>>
- get_article_content(&self, article_id: &str) -> Result<String>

## mod.rs
导出所有模块和 WeReadClient

请为每个文件生成完整代码。
```

**④ 点击 "Generate" 等待生成**

**⑤ 检查生成的代码，必要时调整**

**⑥ `Ctrl+S` 全部保存**

### 5.3 验证

```bash
cd src-tauri
cargo check
```

---

## ⚡ 第六步：创建 Tauri 命令（20分钟）

### 6.1 创建命令模块结构

```
src-tauri/src/commands/
  - mod.rs
  - account.rs
  - feed.rs
  - analysis.rs
  - config.rs
```

### 6.2 生成账号管理命令

**① 打开 `commands/account.rs`**

**② 按 `Ctrl+K`**

**③ 输入**：

```
创建账号管理的 Tauri 命令：

use crate::state::AppState;
use crate::database::models::WeChatAccount;
use crate::weread::login::{LoginQRCode, LoginResult};
use tauri::State;
use uuid::Uuid;
use chrono::Utc;

#[tauri::command]
pub async fn get_login_qrcode(state: State<'_, AppState>) -> Result<LoginQRCode, String>

#[tauri::command]
pub async fn check_login_status(
    login_token: String,
    state: State<'_, AppState>
) -> Result<Option<LoginResult>, String>

#[tauri::command]
pub async fn save_wechat_account(
    login_result: LoginResult,
    state: State<'_, AppState>
) -> Result<WeChatAccount, String>

#[tauri::command]
pub async fn get_all_accounts(state: State<'_, AppState>) -> Result<Vec<WeChatAccount>, String>

#[tauri::command]
pub async fn delete_account(account_id: String, state: State<'_, AppState>) -> Result<(), String>

#[tauri::command]
pub async fn update_account_status(
    account_id: String,
    status: i32,
    state: State<'_, AppState>
) -> Result<(), String>

请实现所有函数，包含完整的错误处理。
```

### 6.3 类似地生成其他命令

**对 `feed.rs`, `analysis.rs`, `config.rs` 重复上述步骤**

**或者使用 Chat 一次性生成多个**：

```
继续生成 commands/feed.rs，包含以下命令：
- get_subscribed_mps
- add_wechat_feed
- get_all_feeds
- delete_feed
- get_feed_articles
- refresh_feed
```

### 6.4 创建 commands/mod.rs

```rust
pub mod account;
pub mod feed;
pub mod analysis;
pub mod config;

pub use account::*;
pub use feed::*;
pub use analysis::*;
pub use config::*;
```

---

## 🎯 第七步：创建应用状态和主入口（15分钟）

### 7.1 创建 state.rs

**① 在 `src-tauri/src` 下创建 `state.rs`**

**② 按 `Ctrl+K`**

```
创建 AppState：

use crate::database::Database;
use crate::weread::WeReadClient;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub db: Arc<Database>,
    pub weread_client: Arc<Mutex<WeReadClient>>,
}

impl AppState {
    pub fn new(db_path: &str) -> anyhow::Result<Self> {
        let db = Arc::new(Database::new(db_path)?);
        let weread_client = Arc::new(Mutex::new(WeReadClient::new()));
        
        Ok(Self {
            db,
            weread_client,
        })
    }
}
```

### 7.2 更新 lib.rs

**① 打开 `src-tauri/src/lib.rs`**

**② 删除所有现有内容**

**③ 在 Chat 中输入**：

```
创建完整的 lib.rs：

1. 声明所有模块：
   mod commands;
   mod database;
   mod weread;
   mod state;

2. 在 run() 函数中：
   - 初始化日志 env_logger
   - 获取应用数据目录
   - 创建数据库路径
   - 初始化 AppState
   - 注册所有 Tauri 命令

3. 命令列表（使用 commands:: 前缀）：
   账号：get_login_qrcode, check_login_status, save_wechat_account, 
        get_all_accounts, delete_account, update_account_status
   订阅源：get_subscribed_mps, add_wechat_feed, get_all_feeds, 
          delete_feed, get_feed_articles, refresh_feed

请生成完整代码。
```

---

## 🎨 第八步：创建前端（30分钟）

### 8.1 安装前端依赖

**在终端中**：

```bash
# 回到项目根目录
cd ..

# 安装 Tauri API
npm install @tauri-apps/api
```

### 8.2 创建类型定义

**① 在 `src` 下创建 `types` 文件夹和 `index.ts`**

**② 按 `Ctrl+K`**

```
根据 Rust 后端模型，创建 TypeScript 类型：

export interface WeChatAccount {
  id: string
  name: string
  avatar: string
  vid: string
  cookies: string
  status: number
  created_at: string
  updated_at: string
}

同样创建：
- WeChatFeed
- WeChatArticle
- LLMModel
- AnalysisResult
- LoginQRCode
- LoginResult
- MPInfo
```

### 8.3 创建组合式函数

**① 在 `src` 下创建 `composables` 文件夹**

**② 创建 `useWeChatAccount.ts`**

**③ 在 Chat 中**：

```
创建 Vue 3 组合式函数 useWeChatAccount：

功能：
1. 状态管理：
   - accounts: ref<WeChatAccount[]>
   - loading: ref<boolean>
   - error: ref<string | null>

2. 方法（使用 invoke）：
   - loadAccounts()
   - getLoginQRCode()
   - checkLoginStatus(token: string)
   - saveAccount(loginResult: LoginResult)
   - deleteAccount(id: string)
   - toggleAccountStatus(id: string, enabled: boolean)

使用：
import { invoke } from '@tauri-apps/api/tauri'
import type { WeChatAccount, LoginQRCode, LoginResult } from '../types'

返回所有状态和方法。
```

**④ 复制代码到文件**

### 8.4 创建第一个组件

**① 在 `src/components` 下创建 `WeChatAccountManagement.vue`**

**② 使用 Composer (`Ctrl+Shift+I`)**

```
创建 WeChatAccountManagement.vue 组件：

功能：
1. 显示账号列表（卡片形式）
2. "添加账号"按钮
3. 登录对话框（显示二维码、轮询状态、倒计时）
4. 每个账号卡片：头像、名称、状态、操作按钮

技术：
- Vue 3 Composition API
- <script setup lang="ts">
- 使用 useWeChatAccount composable
- Fluent UI 风格样式（圆角、阴影、蓝色主题）

UI 结构：
- 顶部：标题 + 添加按钮
- 账号列表：网格布局
- 对话框：居中显示

请生成完整代码（template + script + style）。
```

---

## ✅ 第九步：验证运行（10分钟）

### 9.1 编译检查

```bash
# 后端检查
cd src-tauri
cargo check

# 前端检查
cd ..
npm run build
```

### 9.2 启动开发服务器

```bash
npm run tauri dev
```

**预期结果**：
- 编译成功
- 打开应用窗口
- 显示基本界面

**如果有错误**：

1. **复制完整错误**
2. **在 Cursor Chat 中**：

```
启动应用时遇到错误：

[粘贴错误信息]

相关文件：
[Cursor 会自动包含打开的文件]

请帮我诊断和修复。
```

---

## 📊 当前进度检查清单

完成上述步骤后，你应该有：

- [x] ✅ 项目创建并在 Cursor 中打开
- [x] ✅ 项目配置文件（.cursorrules, PROJECT_CONTEXT.md）
- [x] ✅ Rust 依赖已添加
- [x] ✅ 数据库模块（models, operations, SQL）
- [x] ✅ 微信读书 API 客户端
- [x] ✅ Tauri 命令
- [x] ✅ 应用状态和入口
- [x] ✅ TypeScript 类型定义
- [x] ✅ 至少一个组合式函数
- [x] ✅ 至少一个 Vue 组件
- [x] ✅ 应用可以启动

---

## 🔄 下一步计划

现在你已经有了基础框架，接下来按顺序完成：

### 第十步：完成所有前端组件（2-3小时）

```
在 Cursor Chat 中：

"按照 WeChatAccountManagement.vue 的风格，继续创建：
1. WeChatFeedManagement.vue（订阅源管理）
2. AnalysisConfig.vue（分析配置）
3. ResultsDisplay.vue（结果展示）

每个组件请分别生成完整代码。"
```

### 第十一步：添加路由和导航（30分钟）

```
"创建 Vue Router 配置和主应用布局：
1. router/index.ts（路由配置）
2. 更新 App.vue（侧边栏导航）
3. main.ts（注册路由）"
```

### 第十二步：实现 LLM 分析模块（1小时）

```
"创建 LLM 分析模块：
1. src-tauri/src/llm/client.rs（LLM API 调用）
2. src-tauri/src/llm/analyzer.rs（文章分析逻辑）
3. 更新 commands/analysis.rs"
```

### 第十三步：测试和调试（1-2小时）

- 测试每个功能
- 使用 AI 诊断问题
- 优化用户体验

### 第十四步：打包发布（30分钟）

```bash
npm run tauri build
```

---

## 💡 Cursor 使用技巧

### 快捷键速查

| 快捷键 | 功能 | 何时使用 |
|--------|------|----------|
| `Ctrl+L` | Chat | 询问问题、获取建议 |
| `Ctrl+K` | Inline Edit | 修改当前文件 |
| `Ctrl+Shift+I` | Composer | 同时编辑多个文件 |
| `Tab` | 接受建议 | AI 生成代码后 |
| `Ctrl+Z` | 撤销 | 不满意生成的代码 |

### 高效提示词模板

**生成新功能**：
```
创建 [功能名称]：

数据结构：
- [列出所有结构体/接口]

功能要求：
- [列出具体需求]

技术栈：
- [使用的库/框架]

请生成完整代码。
```

**调试错误**：
```
遇到以下错误：
[错误信息]

相关代码：
[Cursor 会自动包含]

请：
1. 分析原因
2. 给出修复代码
3. 说明如何避免
```

**代码优化**：
```
优化以下代码：
[选中代码，Cursor 自动包含]

关注：
1. 性能
2. 可读性
3. 错误处理
4. 最佳实践
```

---

## 🆘 遇到问题？

### 常见问题快速解决

**问题 1：Rust 编译失败**
```
在 Chat 中：
"cargo check 报错：
[粘贴错误]

项目使用 Tauri 2.0 + Rust。"
```

**问题 2：前端组件不显示**
```
"Vue 组件无法渲染：
[描述问题]
[粘贴控制台错误]"
```

**问题 3：Tauri 命令调用失败**
```
"前端调用后端命令失败：
命令名：xxx
错误信息：xxx

检查：
1. 命令是否注册？
2. 参数类型是否匹配？
3. 返回类型是否正确？"
```

---

## 🎯 今天的目标

**建议第一天完成**：

- [x] 环境搭建
- [x] 项目创建
- [x] 数据库模块
- [x] 基础 API 客户端
- [x] 简单的账号管理功能
- [x] 应用可以运行

**明天继续**：
- [ ] 完善所有前端组件
- [ ] 实现订阅源管理
- [ ] 实现文章分析

---

现在，你已经有了完整的起步指南！

**立即开始吧**！

如果在任何步骤遇到问题，随时在 Chat 中询问 AI，或者把错误信息发给我。

祝开发顺利！🚀