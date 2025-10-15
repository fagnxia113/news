# 新闻分析器 MVP - Windows 版本构建说明

## 构建完成状态

✅ Windows 版本构建成功完成！

## 构建产物

### Windows 可执行文件
- **位置**: `src-tauri/target/x86_64-pc-windows-gnu/release/news-analyzer-mvp.exe`
- **类型**: 独立可执行文件 (Windows x64)
- **大小**: 约 32 MB

### Windows 发布包
- **位置**: `dist-package-windows/`
- **包含文件**:
  - `news-analyzer-mvp.exe` - 主程序 (32 MB)
  - `WebView2Loader.dll` - WebView2 加载器 (155 KB)
  - `启动应用.bat` - 启动脚本
  - `README.md` - 使用说明
- **总大小**: 约 33 MB

## 运行方式

### 方式一：直接运行
1. 将 `dist-package-windows/` 目录复制到 Windows 系统
2. 双击 `news-analyzer-mvp.exe` 运行

### 方式二：使用启动脚本
1. 将 `dist-package-windows/` 目录复制到 Windows 系统
2. 双击 `启动应用.bat` 运行

### 方式三：命令行运行
```cmd
cd dist-package-windows
news-analyzer-mvp.exe
```

## 系统要求
- Windows 10/11 x64
- 至少 100 MB 可用磁盘空间
- 网络连接（用于新闻抓取和分析）

## 交叉构建说明

### 环境准备
```bash
# 安装 Windows 交叉编译工具链
sudo apt install mingw-w64

# 添加 Windows 目标平台
rustup target add x86_64-pc-windows-gnu
```

### 构建命令
```bash
# 设置环境变量
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc

# 构建 Windows 版本
npm run tauri:build -- --target x86_64-pc-windows-gnu
```

### 发布包制作
```bash
# 创建发布目录
mkdir -p dist-package-windows

# 复制必要文件
cp src-tauri/target/x86_64-pc-windows-gnu/release/news-analyzer-mvp.exe dist-package-windows/
cp src-tauri/target/x86_64-pc-windows-gnu/release/WebView2Loader.dll dist-package-windows/
```

## 测试状态

### 构建测试
✅ 交叉编译成功
✅ 可执行文件生成
✅ 依赖文件完整
✅ 启动脚本创建
✅ 说明文档完成

### 运行测试
⚠️ 需要在 Windows 环境中实际测试

## 注意事项

1. **交叉编译限制**: 
   - 由于是交叉编译版本，可能缺少部分 Windows 特定优化
   - 建议在 Windows 环境中进行最终测试

2. **依赖项**:
   - WebView2Loader.dll 是必需的，不能删除
   - 应用依赖 Windows 系统的 WebView2 运行时

3. **安全软件**:
   - 可能会被杀毒软件误报
   - 建议添加到白名单或临时关闭实时防护

4. **权限要求**:
   - 首次运行可能需要管理员权限
   - 需要网络访问权限

## 故障排除

### 常见问题
1. **应用无法启动**
   - 检查系统是否为 x64 版本
   - 确认 WebView2Loader.dll 文件存在
   - 尝试以管理员身份运行

2. **编译错误**
   - 确认 mingw-w64 工具链正确安装
   - 检查环境变量设置
   - 清理构建缓存后重试

3. **运行时错误**
   - 检查 Windows 事件查看器
   - 确认系统满足最低要求
   - 检查网络连接

## 发布建议

1. **测试**: 在多个 Windows 版本上测试
2. **签名**: 考虑对可执行文件进行数字签名
3. **打包**: 可以创建 ZIP 或自解压包进行分发
4. **文档**: 提供详细的安装和使用说明

---
*构建时间: 2025-10-16*
*构建环境: Linux (交叉编译)*
*目标平台: Windows x64*
