# Sovereignty Turn Observability Contract v1.0

Status: DRAFT CONTRACT — runtime hook integration and canonical SCAR binding remain unverified.

## Purpose

Provide a user-viewable, evidence-oriented 5W1H record for each model turn and an event stream suitable for a live progress display. This contract is observability only. It does not grant authority to a model, alter policy decisions, or expose private chain-of-thought.

## 5W1H report

The Rust contract is defined in xai-grok-shell/src/observability.rs:

- Who: authenticated subject identifier, identity status, authorization profile, identity source.
- What: correlated request ID, action, result summary, operations.
- When: RFC3339 UTC timestamp, clock source, clock validation status.
- Where: SCAR record ID, retrieval URI, retrieval status.
- Why: bounded rationale summary, policy references, assumptions, decision.
- How: execution method, evidence references, verification method, output status, limitations.

A model-supplied user identity is never authoritative. Identity fields must be populated from authenticated runtime claims. A missing authenticated identity is represented as UNVERIFIED or ANONYMOUS.

## Model provenance

Each report identifies provider_id, model_id, model_version and version_source. Missing or blank versions normalize to the literal VERSION_UNAVAILABLE. Provider/model values must come from the runtime's selected provider configuration, not model-generated text.

## Event-driven progress

ProgressStage defines the ordered lifecycle:
REQUEST_RECEIVED → IDENTITY_AUTHORIZED → POLICY_EVALUATED → EXECUTION_STARTED → EXECUTION_FINISHED → OUTPUT_VERIFIED → SCAR_PERSISTED → REPORT_DELIVERED.

Each ProgressEvent carries request_id, stage, state, timestamp_utc, lifecycle_hook and optional detail. A lifecycle_hook value must identify the actual callback that emitted it. UI timers, estimated percentages, and model-authored progress statements are not valid sources. Failed, blocked and not-applicable stages remain explicit; they must not be presented as completed.

## SCAR decision record

ConsentDecisionRecord serializes a CONSENT_DECISION record containing request correlation, UTC timestamp, actor subject, decision, concise rationale, policy references and evidence references. The ScarAppender trait is the adapter contract to the canonical SCAR writer. A successful append must mean the canonical writer durably appended and acknowledged the receipt. Ordinary logs or an unverified local JSONL file are not an acceptable substitute.

## Verification semantics

Use VERIFIED, INFERRED, UNVERIFIED, CONTRADICTED and NOT_RUN. Do not calculate or display confidence percentages. A model assertion is not independent evidence of the event it describes. Evidence references and verification method must identify what was checked and by which independent mechanism.

## Explicit exclusions

- No chain-of-thought capture or disclosure.
- No confidence percentages.
- No model authority or policy override.
- No claim of identity verification without authenticated claims.
- No claim of SCAR persistence until the canonical SCAR appender returns a durable receipt.
- No progress completion without an event from the corresponding real lifecycle hook.

## Integration gate

This draft introduces the typed contract and serialization boundary. It does not yet prove that every production turn emits all eight stages, that the model provenance fields are populated from the active runtime selection, or that the canonical SCAR appender is wired. Those integrations must be completed and independently verified before this contract is treated as operational or the progress display is enabled as authoritative.
