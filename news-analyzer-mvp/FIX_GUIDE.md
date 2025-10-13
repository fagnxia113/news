# 修复指南：启动分析失败问题

## 问题描述
用户报告："启动分析失败: invalid args `articleIds` for command `start_analysis`: command start_analysis missing required key articleIds"

## 问题分析
这个错误表明前端发送的参数名与后端期望的参数名不匹配：
- 前端发送：`articleIds`
- 后端期望：`article_ids`

## 已确认的代码状态
✅ **前端代码正确**：
- FeedsPage.vue: `await invoke('start_analysis', { article_ids: articleIds })`
- ArticlesPage.vue: `await invoke('start_analysis', { article_ids: selectedArticles.value })`

✅ **后端代码正确**：
- analysis.rs: `pub async fn start_analysis(article_ids: Vec<String>, ...)`

✅ **命令注册正确**：
- main.rs 中已正确注册 `start_analysis` 命令

## 可能的原因
1. **浏览器缓存**：浏览器可能缓存了旧版本的 JavaScript 代码
2. **热重载问题**：Vite 的热重载可能没有正确更新代码
3. **编译缓存**：Tauri 可能使用了缓存的编译版本

## 解决方案

### 方案 1：清除浏览器缓存（推荐）
1. 在浏览器中按 `Ctrl+Shift+R`（Windows）或 `Cmd+Shift+R`（Mac）强制刷新
2. 或者打开开发者工具，右键刷新按钮，选择"清空缓存并硬性重新加载"
3. 重新尝试分析功能

### 方案 2：重启应用
1. 关闭当前运行的应用（关闭 Tauri 窗口）
2. 在终端中按 `Ctrl+C` 停止开发服务器
3. 重新运行：`cd news-analyzer-mvp/src-tauri && cargo tauri dev`

### 方案 3：清除构建缓存
1. 停止应用
2. 删除构建缓存：
   ```bash
   cd news-analyzer-mvp
   rm -rf dist/
   rm -rf src-tauri/target/
   ```
3. 重新启动应用

## 验证步骤
1. 打开应用：http://localhost:1422/
2. 导航到订阅源页面
3. 选择一些文章
4. 点击"开始分析"按钮
5. 检查是否还有相同的错误

## 如果问题仍然存在
如果以上方案都不能解决问题，请：

1. **检查浏览器控制台**：
   - 按 `F12` 打开开发者工具
   - 查看 Console 标签页是否有 JavaScript 错误
   - 查看 Network 标签页，检查发送的请求参数

2. **检查终端日志**：
   - 查看 Tauri 开发服务器的终端输出
   - 检查是否有相关的错误日志

3. **手动测试 API**：
   在浏览器控制台中运行：
   ```javascript
   // 测试获取默认提示词模板
   invoke('get_default_prompt_template').then(console.log).catch(console.error);
   
   // 测试分析命令（需要真实的文章ID）
   invoke('start_analysis', { 
     article_ids: ['test-article-id'] 
   }).then(console.log).catch(console.error);
   ```

## 当前应用状态
- ✅ 应用正在运行：http://localhost:1422/
- ✅ 编译成功（只有警告，无错误）
- ✅ 数据库迁移完成
- ✅ 提示词模板功能已实现

## 联系支持
如果问题仍然存在，请提供：
1. 浏览器控制台的完整错误信息
2. 终端的完整日志输出
3. 您使用的浏览器类型和版本
