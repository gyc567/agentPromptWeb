## Why
当前系统仅保存提示词，缺少面向 MCP 的“提交 -> 优化 -> 返回”闭环，导致最佳实践提示词质量不一、难以复用、缺少审计与版本化结果。需要一个 MCP 服务把用户提交内容规范化、优化并持久化。

## What Changes
- 新增 MCP 工具 `best_practice.submit`，一次调用完成提交与优化返回。
- 引入输入校验、幂等与去重（`idempotency_key` + `raw_hash`）。
- 调用 LLM 优化提示词，记录 `llm_model` 与 `llm_prompt_version`。
- 持久化原始与优化内容及元信息到 SQLite。
- 返回结构化响应（`id`, `optimized_content`, `status`, `warnings`, `raw_hash`, `model`）。
- 增加基础安全控制与可观测性（API key、`trace_id`、指标与日志）。

## Impact
- Affected specs: 新增 capability `mcp-best-practice-prompt`。
- Affected code: `src/api.rs`, `src/service.rs`, `src/model.rs`, `src/main.rs`, `prompts.db` (schema migration)。
- Dependencies: LLM provider 与密钥管理；日志/指标管道。

## ADDED Requirements
### Requirement: MCP 提示词提交与优化返回
系统 MUST 提供 `best_practice.submit` 工具，在单次调用内返回优化结果与状态。
#### Scenario: 正常提交返回
- **WHEN** 调用方提交 `content` 与元信息
- **THEN** 返回 `id`、`optimized_content`、`status=ok`，并包含 `raw_hash` 与 `model`
#### Scenario: 优化失败返回
- **WHEN** LLM 调用失败或超时
- **THEN** 返回 `status=failed` 与结构化错误信息，并记录可追踪的 `trace_id`

### Requirement: 输入校验与幂等去重
系统 MUST 校验输入合法性并支持幂等与去重。
#### Scenario: 输入不合法
- **WHEN** `content` 为空或超出长度限制
- **THEN** 拒绝请求并返回 `status=failed` 与原因
#### Scenario: 幂等命中
- **WHEN** 提交相同 `idempotency_key` 或 `raw_hash`
- **THEN** 返回已有记录，不重复触发 LLM

### Requirement: LLM 优化与安全处理
系统 MUST 使用可配置模板优化提示词，并对敏感内容进行处理。
#### Scenario: 正常优化
- **WHEN** 提交内容可安全处理
- **THEN** 返回结构化、清晰的优化提示词并记录模板版本
#### Scenario: 敏感内容
- **WHEN** 检测到敏感或不合规内容
- **THEN** 执行脱敏或拒绝，并在 `warnings` 中说明

### Requirement: 原始与优化内容持久化
系统 MUST 持久化原始内容、优化内容与元信息。
#### Scenario: 成功持久化
- **WHEN** 优化完成
- **THEN** 保存 `raw_content`、`optimized_content`、标签、分类、模型与时间戳
#### Scenario: 失败持久化
- **WHEN** 优化失败
- **THEN** 保存 `raw_content` 与 `status=failed`，并记录 `error_message`

### Requirement: 安全与访问控制
系统 MUST 支持 API key 认证或内网模式控制访问。
#### Scenario: 认证失败
- **WHEN** 缺少或无效 API key
- **THEN** 返回 401 并拒绝处理

### Requirement: 可观测性
系统 MUST 记录关键指标与日志，并支持请求追踪。
#### Scenario: 请求可追踪
- **WHEN** 处理任意请求
- **THEN** 记录 `trace_id`、请求耗时与 LLM 延迟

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

## 数据模型 (SQLite)
Table: best_practice_prompts
- id
- title
- raw_content
- optimized_content
- language
- category
- tags_json
- source
- status
- raw_hash
- llm_model
- llm_prompt_version
- error_message
- created_at
- updated_at

## 运行目标
- 响应时延 SLO: 可配置，目标 <= 8s。
- 最大输入长度: 8000 字符（可配置）。

## 风险与权衡
- SQLite 在高并发下可能出现写锁争用，需要评估异步化或队列。
- LLM 延迟与失败率影响 MCP 体验，必须有超时与降级策略。
- 内容安全与隐私合规风险，需要明确脱敏与保留策略。
- 幂等与去重规则需严格定义，否则会导致结果不一致。
- 需要限流与成本控制，避免被滥用。

## Open Questions
- LLM 供应商/模型选择与配额策略。
- 是否需要异步优化模式（返回 pending + 后续获取）。
- 是否需要 `best_practice.get` 与 `best_practice.search` 的后续扩展路径。
