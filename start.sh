#!/bin/bash

# Agent Prompt Web 启动脚本

echo "🚀 启动 Agent Prompt Web..."

# 检查是否安装了 cargo
if ! command -v cargo &> /dev/null; then
    echo "❌ 错误: 未找到 cargo (Rust 工具链)"
    echo "请先安装 Rust: https://www.rust-lang.org/tools/install"
    exit 1
fi

# 构建并运行
echo "📦 正在构建项目..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✅ 构建成功！"
    echo "🎯 启动 Web 服务器..."
    echo ""
    echo "========================================="
    echo "   Agent Prompt Web 正在运行"
    echo "   访问: http://localhost:3000"
    echo "   API:  http://localhost:3000/api"
    echo "========================================="
    echo ""
    ./target/release/agent-prompt-web
else
    echo "❌ 构建失败，请检查错误信息"
    exit 1
fi
