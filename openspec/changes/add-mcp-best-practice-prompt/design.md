## Context
现有系统以 SQLite 存储提示词并提供 REST API，但缺少 MCP 工作流。新增 MCP 服务需要与现有存储层对齐，并在一次调用内完成“提交 -> 优化 -> 返回”。LLM 依赖会引入延迟、失败率与合规风险。

## Goals / Non-Goals
- Goals:
  - 以 MCP 工具形式提供提交与优化返回。
  - 持久化原始与优化内容及元信息。
  - 支持幂等与去重，确保结果一致。
  - 引入基础安全控制与可观测性。
- Non-Goals:
  - 不新增 UI 管理台。
  - 不引入训练/微调管道。
  - 不构建复杂多租户权限体系。

## Decisions
- Decision: MVP 采用同步优化调用，配置超时并在失败时返回 `status=failed`。异步模式作为后续扩展。
- Decision: 新增表 `best_practice_prompts`，记录原始/优化内容、模型信息与模板版本。
- Decision: 幂等优先使用 `idempotency_key`（结合 `source`），未提供时使用 `raw_hash` 去重。
- Decision: LLM 模板版本化写入 `llm_prompt_version` 以便审计与回溯。
- Decision: API key 认证为默认安全策略，内网部署可通过配置放行。

## Risks / Trade-offs
- SQLite 写锁在并发场景下可能成为瓶颈，需要评估队列或异步写入。
- LLM 延迟与失败率会直接影响 MCP 体验，需要超时与降级策略。
- 内容安全与隐私合规风险较高，需要明确脱敏与保留策略。
- 幂等/去重规则若不清晰，可能导致结果不一致或重复计费。
- 需要限流与成本控制以避免滥用。

## Migration Plan
1. 增加数据库表与索引（无数据回填）。
2. 部署 MCP 工具端点并灰度启用。
3. 观察 LLM 延迟、失败率与成本，调整超时与模板。
4. 若出现问题，可通过配置关闭 MCP 工具并回滚表迁移。

## Open Questions
- LLM 供应商/模型选择与配额策略。
- 是否需要异步优化模式（pending + 后续获取）。
- 数据保留期限、脱敏策略与删除流程。
- 限流策略与调用方配额设置。

## 接口草案 (MCP)
```json
{
  "tool": "best_practice.submit",
  "input_schema": {
    "type": "object",
    "required": ["content"],
    "properties": {
      "title": { "type": "string", "maxLength": 200 },
      "content": { "type": "string", "minLength": 10, "maxLength": 8000 },
      "language": { "type": "string", "description": "e.g. zh, en" },
      "category": { "type": "string" },
      "tags": { "type": "array", "items": { "type": "string" } },
      "source": { "type": "string", "description": "caller/app id" },
      "idempotency_key": { "type": "string" }
    }
  },
  "output_schema": {
    "type": "object",
    "required": ["id", "status"],
    "properties": {
      "id": { "type": "string" },
      "optimized_content": { "type": "string" },
      "status": { "type": "string", "enum": ["ok", "failed", "partial"] },
      "warnings": { "type": "array", "items": { "type": "string" } },
      "raw_hash": { "type": "string" },
      "model": { "type": "string" },
      "trace_id": { "type": "string" },
      "error": {
        "type": "object",
        "properties": {
          "code": { "type": "string" },
          "message": { "type": "string" }
        }
      }
    }
  }
}
```
