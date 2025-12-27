# OpenSpec: MCP Best Practice Prompt Optimization Service

Status: Draft  
Owners: TBD  
Target Release: v0 (MVP)  
Scope: New MCP service that accepts user-submitted best-practice prompts, optimizes them via LLM, returns the result, and persists both versions.

## Problem
- User-submitted best-practice prompts vary in quality and format, reducing reuse and consistency.
- Current system stores prompts but does not provide an MCP workflow for submit -> optimize -> return.
- Lack of versioned, auditable optimized content hinders reuse and quality control.

## Goals
- Provide an MCP tool to submit prompts and return an optimized version in a single call.
- Persist raw and optimized content for later retrieval and audit.
- Perform validation, optimization, and response in one request.
- Reuse the existing SQLite storage where possible.

## Non-Goals
- No UI console or admin portal in MVP.
- No training or fine-tuning pipeline.
- No advanced multi-tenant permission model in MVP.

## User Flow
1. Client calls MCP tool with prompt content and metadata.
2. Service validates input and computes a dedupe hash.
3. Service calls LLM to optimize and normalize the prompt.
4. Service persists raw and optimized content and returns the optimized version.

## MCP Tools
- best_practice.submit: Submit prompt and return optimized version (MVP).
- best_practice.get: Retrieve raw/optimized content by id (MVP or optional).
- best_practice.search: Search by keywords/tags (post-MVP).

## Submit Tool Schema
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
    "required": ["id", "optimized_content", "status"],
    "properties": {
      "id": { "type": "string" },
      "optimized_content": { "type": "string" },
      "status": { "type": "string", "enum": ["ok", "failed", "partial"] },
      "warnings": { "type": "array", "items": { "type": "string" } },
      "raw_hash": { "type": "string" },
      "model": { "type": "string" }
    }
  }
}
```

## Data Model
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

## LLM Optimization
- Improve clarity, structure, and actionability without changing intent.
- Normalize instruction style and remove redundant phrasing.
- Detect sensitive content and apply redaction or refusal if needed.

## Validation and Dedupe
- Validate length, empty content, and basic formatting.
- Compute a hash of raw content for dedupe.
- If duplicate is found, return existing optimized content (optional).

## Security and Privacy
- Require API key (or local-only mode for intranet use).
- Log caller identity and trace ids.
- Configurable retention and deletion policy.

## Observability
- Metrics: submissions, success rate, LLM latency, cost estimates.
- Tracing: propagate trace_id across request and LLM call.

## Rollout Plan
- Phase 0: local/intranet trial with logging and metrics.
- Phase 1: low-traffic canary with dedupe and strict validation.
- Phase 2: full rollout.

## Acceptance Criteria
- Single call returns optimized prompt within configurable SLO (target <= 8s).
- Raw and optimized content are persisted and retrievable.
- Failures return structured errors with traceable ids.

## Open Questions
- LLM vendor/model selection and quota policy.
- Sync vs async optimization for long requests.
- Access control and rate limiting requirements.
