# 🚀 5分钟快速部署到 Replit

## 超简步骤（适合有经验的用户）

### 1. 创建项目
- 登录 [Replit](https://replit.com)
- 点击 "Create Repl"
- 选择 "Rust" 语言
- 命名项目（如：agent-prompt-web）

### 2. 上传文件
上传以下文件到 Replit：
```
src/
├── main.rs
├── api.rs
├── service.rs
├── model.rs
└── error.rs
static/
└── index.html
Cargo.toml
.env
start.sh
test_api.sh
```

### 3. 配置环境变量
在 Replit Secrets 中添加：
```
DATABASE_URL=sqlite://./prompts.db?mode=rwc
RUST_LOG=info
PORT=3000
```

### 4. 运行
点击 "Run" 按钮，等待构建完成。

### 5. 访问
点击 Replit 提供的 Web 链接即可访问。

---

## 🎯 一键测试
部署成功后运行：
```bash
chmod +x test_api.sh
./test_api.sh
```

## 📱 访问地址
`https://your-project-name.your-username.repl.co`

---

**完成！** ✅ 总共5步，新手也能轻松部署。