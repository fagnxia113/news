@echo off
chcp 65001 >nul
title 新闻分析器 MVP

echo.
echo ========================================
echo           新闻分析器 MVP
echo              版本 0.1.0
echo ========================================
echo.

REM 检查可执行文件是否存在
if not exist "news-analyzer-mvp.exe" (
    echo 错误: 找不到主程序文件 news-analyzer-mvp.exe
    echo 请确保所有文件都在同一目录下
    pause
    exit /b 1
)

REM 检查DLL文件是否存在
if not exist "WebView2Loader.dll" (
    echo 错误: 找不到 WebView2Loader.dll 文件
    echo 请确保所有文件都在同一目录下
    pause
    exit /b 1
)

echo 正在启动应用...
echo.

REM 启动应用
news-analyzer-mvp.exe

REM 检查退出代码
if %errorlevel% neq 0 (
    echo.
    echo 应用异常退出，错误代码: %errorlevel%
    echo 可能的原因：
    echo 1. 系统不兼容（需要 Windows 10/11 x64）
    echo 2. 缺少必要的系统组件
    echo 3. 被杀毒软件阻止
    echo.
    echo 建议尝试：
    echo - 以管理员身份运行此脚本
    echo - 临时关闭杀毒软件
    echo - 检查系统事件查看器
) else (
    echo.
    echo 应用已正常退出
)

echo.
pause
