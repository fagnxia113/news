@echo off
chcp 65001 >nul
echo ========================================
echo           新闻分析器 MVP
echo ========================================
echo.
echo 正在启动应用...
echo.

REM 检查可执行文件是否存在
if not exist "news-analyzer-mvp.exe" (
    echo 错误：找不到可执行文件 news-analyzer-mvp.exe
    echo 请确保所有文件都在同一目录下
    pause
    exit /b 1
)

REM 启动应用
start "" "news-analyzer-mvp.exe"

echo 应用已启动！
echo 如果应用没有正常显示，请检查：
echo 1. 是否有足够的磁盘空间
echo 2. 网络连接是否正常
echo 3. 防病毒软件是否阻止了应用运行
echo.
echo 更多信息请查看 README.md 文件
echo.
timeout /t 3 >nul
