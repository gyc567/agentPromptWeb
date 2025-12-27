#!/bin/bash

# Agent Prompt Web API 测试脚本

API_URL="http://localhost:3000/api"

# 颜色输出
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}====================${NC}"
echo -e "${BLUE}API 测试开始${NC}"
echo -e "${BLUE}====================${NC}"
echo ""

# 健康检查
echo -e "${GREEN}1. 健康检查${NC}"
curl -s ${API_URL}/health | jq .
echo ""

# 创建提示词
echo -e "${GREEN}2. 创建提示词${NC}"
curl -s -X POST ${API_URL}/prompts \
  -H "Content-Type: application/json" \
  -d '{
    "title": "代码审查",
    "content": "/review 请审查这段代码，关注:\n- 潜在bug\n- 性能问题\n- 代码风格\n- 安全漏洞",
    "category": "code-review",
    "tags": ["claude", "review", "code-quality"]
  }' | jq .
echo ""

# 创建另一个提示词
echo -e "${GREEN}3. 创建重构提示词${NC}"
curl -s -X POST ${API_URL}/prompts \
  -H "Content-Type: application/json" \
  -d '{
    "title": "重构建议",
    "content": "/refactor 请为这段代码提供重构建议，重点考虑:\n- 代码可读性\n- 可维护性\n- 设计模式\n- 性能优化",
    "category": "refactoring",
    "tags": ["claude", "refactor", "design"]
  }' | jq .
echo ""

# 获取所有提示词
echo -e "${GREEN}4. 获取所有提示词${NC}"
curl -s ${API_URL}/prompts | jq .
echo ""

# 搜索提示词
echo -e "${GREEN}5. 搜索包含\"review\"的提示词${NC}"
curl -s "${API_URL}/prompts/search?q=review" | jq .
echo ""

# 获取分类列表
echo -e "${GREEN}6. 获取分类统计${NC}"
curl -s ${API_URL}/categories | jq .
echo ""

# 按分类获取
echo -e "${GREEN}7. 获取 code-review 分类的提示词${NC}"
curl -s ${API_URL}/prompts/category/code-review | jq .
echo ""

echo -e "${BLUE}====================${NC}"
echo -e "${BLUE}API 测试完成${NC}"
echo -e "${BLUE}====================${NC}"
