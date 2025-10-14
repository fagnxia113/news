@echo off
echo 正在启动新闻分析器应用...
cd /d "%~dp0"
start "" "src-tauri\target\release\news-analyzer-mvp.exe"
echo 应用已启动！
pause
