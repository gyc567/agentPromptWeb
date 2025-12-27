## ADDED Requirements
### Requirement: MCP 提示词提交与优化返回
系统 MUST 提供 `best_practice.submit` 工具，在单次调用内返回优化结果与状态。
#### Scenario: 正常提交返回
- **WHEN** 调用方提交 `content` 与元信息
- **THEN** 返回 `id`、`optimized_content`、`status=ok`，并包含 `raw_hash` 与 `model`
#### Scenario: 优化失败返回
- **WHEN** LLM 调用失败或超时
- **THEN** 返回 `status=failed` 与结构化错误信息，并记录 `trace_id`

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
