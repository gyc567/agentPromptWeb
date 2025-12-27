# 🚀 Agent Prompt Web - Replit 部署指南

本指南将帮助您将 Agent Prompt Web 项目部署到 Replit 平台，即使您是新手也能轻松完成。

## 📋 项目概述

**Agent Prompt Web** 是一个用于管理 Claude Code 提示词的 Web 应用程序，特点包括：

- 🦀 **Rust + Axum** 高性能后端框架
- 🗄️ **SQLite** 轻量级数据库（无需额外配置）
- 🎨 **现代化 Web 界面** 响应式设计
- 🔌 **RESTful API** 完整的 API 接口
- 📱 **移动端友好** 支持各种设备

## 🎯 部署前准备

### 1. 注册 Replit 账号
1. 访问 [https://replit.com](https://replit.com)
2. 点击 "Sign Up" 注册新账号（或使用 Google/GitHub 账号登录）
3. 完成邮箱验证

### 2. 了解项目结构
```
agentPromptWeb/
├── src/              # Rust 源代码
│   ├── main.rs       # 主程序入口
│   ├── api.rs        # API 路由
│   ├── service.rs    # 业务逻辑
│   ├── model.rs      # 数据模型
│   └── error.rs      # 错误处理
├── static/           # 静态文件
│   └── index.html    # 前端页面
├── Cargo.toml        # Rust 依赖配置
├── .env              # 环境变量配置
└── start.sh          # 启动脚本
```

## 🚀 详细部署步骤

### 步骤 1: 创建 Replit 项目

#### 方法一：从 GitHub 导入（推荐）
1. 登录 Replit 后点击 "Create Repl"
2. 选择 "Import from GitHub"
3. 输入您的 GitHub 仓库地址（或先 fork 本项目到您的 GitHub）
4. 选择 "Rust" 作为语言
5. 点击 "Import from GitHub"

#### 方法二：手动创建
1. 登录 Replit 后点击 "Create Repl"
2. 选择 "Rust" 作为语言
3. 输入项目名称，如 "agent-prompt-web"
4. 点击 "Create Repl"

### 步骤 2: 上传项目文件

如果您选择手动创建，需要上传所有项目文件：

#### 上传方式一：拖拽上传
1. 在 Replit 的文件浏览器中
2. 将本地项目文件拖拽到左侧文件面板
3. 确保保持相同的目录结构

#### 上传方式二：使用 Shell 命令
在 Replit 的 Console 中执行：
```bash
# 如果您有 GitHub 仓库
git clone https://github.com/your-username/agentPromptWeb.git
cd agentPromptWeb

# 或者使用 wget 下载 ZIP 文件
wget https://github.com/your-username/agentPromptWeb/archive/main.zip
unzip main.zip
cd agentPromptWeb-main
```

### 步骤 3: 配置环境变量

1. 在 Replit 左侧找到 "Secrets"（环境变量）选项卡
2. 点击 "New Secret"
3. 添加以下环境变量：

```env
# 数据库配置
DATABASE_URL=sqlite://./prompts.db?mode=rwc

# 日志级别
RUST_LOG=info

# 服务器端口（Replit 会自动分配，但我们需要设置）
PORT=3000
```

### 步骤 4: 修改配置文件

#### 创建 `.replit` 配置文件
在 Replit 中创建 `.replit` 文件：

```toml
# .replit 配置文件
run = "cargo run"
language = "rust"

[env]
DATABASE_URL = "sqlite://./prompts.db?mode=rwc"
RUST_LOG = "info"
PORT = "3000"

[deployment]
run = ["cargo", "run"]
deploymentTarget = "cloud"
```

#### 创建 `replit.nix` 文件（确保 Rust 环境）
```nix
# replit.nix
{ pkgs }: {
  deps = [
    pkgs.rustc
    pkgs.cargo
    pkgs.pkg-config
    pkgs.openssl
    pkgs.sqlite
  ];
}
```

### 步骤 5: 数据库初始化

在 Replit 的 Shell 中执行：

```bash
# 确保 SQLite 可用
sqlite3 --version

# 创建数据库目录（如果需要）
mkdir -p data

# 设置数据库路径（可选）
export DATABASE_URL="sqlite://./data/prompts.db?mode=rwc"
```

### 步骤 6: 构建和运行

#### 自动构建运行
点击 Replit 顶部的 "Run" 按钮，Replit 会自动：
1. 下载依赖
2. 编译项目
3. 启动服务器

#### 手动构建（如果需要）
在 Shell 中执行：
```bash
# 清理之前的构建
cargo clean

# 更新依赖
cargo update

# 构建项目
cargo build --release

# 运行项目
cargo run
```

### 步骤 7: 验证部署

1. **查看运行日志**：确认服务器启动成功
2. **访问 Web 界面**：点击 Replit 提供的 Web 预览链接
3. **测试 API**：使用内置的测试脚本

#### 运行测试脚本
```bash
# 确保服务器正在运行
chmod +x test_api.sh
./test_api.sh
```

## 🔧 常见问题解决

### 问题 1: 构建失败
```bash
# 解决方案 1: 更新 Rust
cargo update

# 解决方案 2: 清理构建缓存
cargo clean && cargo build

# 解决方案 3: 检查依赖
 cargo check
```

### 问题 2: 数据库连接错误
```bash
# 检查数据库文件权限
ls -la prompts.db

# 重新创建数据库
rm -f prompts.db
# 然后重新运行项目
```

### 问题 3: 端口冲突
```bash
# 查看端口使用情况
netstat -tlnp | grep 3000

# 终止占用进程
pkill -f "agent-prompt-web"
```

### 问题 4: 内存不足
```bash
# 使用 Release 模式构建（更省内存）
cargo build --release

# 减少并发连接数
# 在代码中修改 max_connections
```

## 🌐 访问您的应用

### 获取访问链接
1. 部署成功后，Replit 会提供一个访问链接
2. 格式通常是：`https://your-project-name.your-username.repl.co`
3. 点击 "Open in New Tab" 在新标签页打开

### 测试各项功能
1. **Web 界面**：访问主页，测试提示词管理功能
2. **API 接口**：使用以下端点测试
   - `GET /health` - 健康检查
   - `GET /api/prompts` - 获取所有提示词
   - `POST /api/prompts` - 创建新提示词

## 📊 性能优化建议

### 1. 数据库优化
```rust
// 在 main.rs 中添加连接池优化
let mut opt = ConnectOptions::new(db_url);
opt.max_connections(50)  // 减少最大连接数
    .min_connections(2)   // 减少最小连接数
    .connect_timeout(std::time::Duration::from_secs(5))
    .idle_timeout(std::time::Duration::from_secs(5));
```

### 2. 内存优化
```toml
# 在 Cargo.toml 中添加
[profile.release]
opt-level = "z"     # 优化大小
lto = true          # 启用链接时优化
codegen-units = 1   # 单代码生成单元
```

### 3. 静态资源优化
```bash
# 压缩 HTML/CSS/JS（如果存在）
# 确保静态文件路径正确
ls -la static/
```

## 🔄 持续部署

### 自动更新
1. 连接 GitHub 仓库到 Replit
2. 启用自动部署：每次推送代码到 GitHub 时自动更新
3. 在 Replit 设置中找到 "Git Integration"

### 手动更新
```bash
# 拉取最新代码
git pull origin main

# 重新构建
cargo build --release

# 重启服务
# 点击 Replit 的 "Restart" 按钮
```

## 📱 移动端访问

### 响应式设计
- 应用已针对移动设备优化
- 支持触摸操作
- 自适应不同屏幕尺寸

### PWA 支持（可选）
如需添加 PWA 功能，创建 `manifest.json`：
```json
{
  "name": "Agent Prompt Web",
  "short_name": "PromptWeb",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#ffffff",
  "theme_color": "#1a1a1a"
}
```

## 🔒 安全配置

### 基本安全措施
1. **环境变量**：敏感信息存储在 Replit Secrets 中
2. **输入验证**：所有 API 输入都已验证
3. **CORS 配置**：已配置跨域支持

### 生产环境建议
```rust
// 添加速率限制
// 添加认证机制
// 使用 HTTPS（Replit 自动提供）
```

## 📞 技术支持

### 获取帮助
1. **查看日志**：Replit Console 中的详细日志
2. **社区支持**：Replit Ask 社区
3. **GitHub Issues**：在项目仓库提交问题

### 常用命令速查
```bash
# 查看运行状态
ps aux | grep cargo

# 查看日志
tail -f ~/.pm2/logs/*

# 重启应用
cargo run

# 更新依赖
cargo update
```

## 🎉 恭喜！

您已成功将 Agent Prompt Web 部署到 Replit！现在您可以：

- ✅ 通过 Web 界面管理 Claude Code 提示词
- ✅ 使用 API 接口进行程序化操作
- ✅ 随时随地访问您的提示词库
- ✅ 与团队共享提示词资源

### 下一步建议
1. 添加更多提示词模板
2. 自定义界面主题
3. 集成更多功能
4. 分享给其他 Claude Code 用户

---

**祝使用愉快！** 🚀

如有问题，请查看项目 README 或在 GitHub 提交 Issue。

---

## 🔗 项目推送说明

如果您需要推送项目到GitHub，请查看：
- `PUSH_INSTRUCTIONS.md` - 推送说明和认证方法
- `MANUAL_PUSH.md` - 手动推送步骤

项目仓库地址：https://github.com/gyc567/agentPromptWeb.git