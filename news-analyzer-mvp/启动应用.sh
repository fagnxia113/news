#!/bin/bash

# 新闻分析器启动脚本
echo "正在启动新闻分析器应用..."

# 检查可执行文件是否存在
if [ ! -f "./src-tauri/target/release/news-analyzer-mvp" ]; then
    echo "错误: 可执行文件不存在，请先构建应用"
    echo "运行: npm run tauri:build"
    exit 1
fi

# 启动应用
echo "启动应用中..."
./src-tauri/target/release/news-analyzer-mvp

echo "应用已退出"
