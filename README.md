# Agent Prompt Web

一个用于保存和管理 Claude Code 常用提示词的 Web 应用程序，使用 Rust + Axum 框架构建。

## 功能特性

- **提示词管理**
  - 创建、编辑、删除提示词
  - 支持分类和标签系统
  - 收藏夹功能
  - 全文搜索

- **数据存储**
  - 使用 SQLite 数据库
  - 轻量级，无需额外配置

- **API 接口**
  - RESTful API 设计
  - OpenAPI 兼容
  - CORS 支持

- **现代 Web 技术**
  - Rust + Axum 高性能框架
  - Tokio 异步运行时
  - SeaORM 数据库交互

## 快速开始

### 前置要求

- Rust 1.70 或更高版本
- SQLite3 (通常系统已内置)

### 安装和运行

1. 克隆或创建项目:

```bash
cd agentPromptWeb
```

2. 启动应用程序:

```bash
cargo run
```

应用程序将在 `http://localhost:3000` 上运行。

## API 文档

### 核心端点

#### 健康检查

```http
GET /health
```

#### 提示词操作

**获取所有提示词**
```http
GET /api/prompts
```

**获取单个提示词**
```http
GET /api/prompts/:id
```

**创建提示词**
```http
POST /api/prompts
Content-Type: application/json

{
  "title": "代码审查",
  "content": "/review 请审查这段代码，关注...",
  "category": "code-review",
  "tags": ["claude", "review"]
}
```

**更新提示词**
```http
PUT /api/prompts/:id
Content-Type: application/json

{
  "title": "更新后的标题",
  "tags": ["new-tag"]
}
```

**删除提示词**
```http
DELETE /api/prompts/:id
```

#### 搜索和过滤

**搜索提示词**
```http
GET /api/prompts/search?q=review&category=code&favorite_only=true
```

**按分类获取**
```http
GET /api/prompts/category/:category
```

**获取所有分类**
```http
GET /api/categories
```

### 数据模型

#### Prompt (提示词)

```json
{
  "id": 1,
  "title": "代码审查",
  "content": "/review 请审查这段代码...",
  "category": "code-review",
  "tags": ["claude", "review"],
  "is_favorite": true,
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T12:00:00Z"
}
```

#### Category (分类统计)

```json
{
  "name": "code-review",
  "count": 5,
  "tags": ["claude", "review", "security"]
}
```

## 提示词使用建议

### Claude Code 常用提示词示例:

1. **代码审查**
```
/review 请审查这段代码，关注潜在问题、性能优化和代码风格
```

2. **添加注释**
```
/comment 为这段代码添加详细的注释说明
```

3. **重构建议**
```
/refactor 请提供重构建议，改善代码结构和可读性
```

4. **测试生成**
```
/test 为这个函数生成完整的单元测试
```

5. **性能优化**
```
/optimize 分析这段代码的性能瓶颈并提供优化建议
```

## 开发指南

### 项目结构

```
agentPromptWeb/
├── src/
│   ├── main.rs      # 主程序入口
│   ├── api.rs       # API 路由处理
│   ├── service.rs   # 业务逻辑层
│   ├── model.rs     # 数据模型
│   └── error.rs     # 错误处理
├── static/          # 静态文件
├── Cargo.toml       # 依赖配置
└── .env            # 环境变量
```

### 添加新功能

1. 在 `model.rs` 中定义数据模型
2. 在 `service.rs` 中实现业务逻辑
3. 在 `api.rs` 中添加路由处理器
4. 更新 `main.rs` 注册新路由

## 配置文件

编辑 `.env` 文件:

```env
DATABASE_URL=sqlite://./prompts.db?mode=rwc
RUST_LOG=info
PORT=3000
```

## 许可证

MIT

## 贡献

欢迎提交 Issue 和 Pull Request！
