## Why
当前系统仅保存提示词，缺少面向 MCP 的“提交 -> 优化 -> 返回”闭环，导致最佳实践提示词质量不一、难以复用、缺少审计与版本化结果。需要通过 MCP 服务规范化并优化用户提交内容。

## What Changes
- 新增 MCP 工具 `best_practice.submit`，一次调用完成提交与优化返回。
- 引入输入校验、幂等与去重（`idempotency_key` + `raw_hash`）。
- 调用 LLM 优化提示词，记录 `llm_model` 与 `llm_prompt_version`。
- 持久化原始与优化内容及元信息到 SQLite。
- 返回结构化响应（`id`, `optimized_content`, `status`, `warnings`, `raw_hash`, `model`）。
- 增加基础安全控制与可观测性（API key、`trace_id`、指标与日志）。

## Impact
- Affected specs: `specs/mcp-best-practice-prompt`
- Affected code: `src/api.rs`, `src/service.rs`, `src/model.rs`, `src/main.rs`, `prompts.db`
- Dependencies: LLM provider, secrets 管理, 日志/指标管道
