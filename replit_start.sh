#!/bin/bash

# Agent Prompt Web - Replit 专用启动脚本

echo "🚀 启动 Agent Prompt Web (Replit 版)..."

# 设置 Replit 环境变量
export RUST_LOG=${RUST_LOG:-info}
export PORT=${PORT:-3000}
export DATABASE_URL=${DATABASE_URL:-"sqlite://./prompts.db?mode=rwc"}

# 确保数据库目录存在
mkdir -p $(dirname "$DATABASE_URL" | sed 's/sqlite:\/\///')

# 检查是否首次运行
if [ ! -f "prompts.db" ]; then
    echo "📊 首次运行，初始化数据库..."
fi

# 构建项目
echo "📦 正在构建项目..."
if cargo build --release; then
    echo "✅ 构建成功！"
    echo "🎯 启动 Web 服务器..."
    echo ""
    echo "========================================="
    echo "   Agent Prompt Web 正在运行"
    echo "   访问: https://${REPL_SLUG}.${REPL_OWNER}.repl.co"
    echo "   本地: http://localhost:${PORT}"
    echo "========================================="
    echo ""
    
    # 运行应用
    ./target/release/agent-prompt-web
else
    echo "❌ 构建失败，尝试调试构建..."
    echo "🔍 检查依赖..."
    cargo check
    
    echo "🔧 尝试标准构建..."
    if cargo build; then
        echo "✅ 标准构建成功！"
        echo "🎯 启动 Web 服务器..."
        ./target/debug/agent-prompt-web
    else
        echo "❌ 构建失败，请检查错误信息"
        echo "💡 提示："
        echo "   1. 检查 Cargo.toml 依赖"
        echo "   2. 确保所有源文件存在"
        echo "   3. 查看上面的错误信息"
        exit 1
    fi
fi