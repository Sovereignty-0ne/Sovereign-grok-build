//! Typed, evidence-oriented per-turn observability contract.
//!
//! Records concise decision summaries, policy references and evidence
//! references. It does not capture model chain-of-thought or grant authority
//! to a model. Runtime integrations must emit progress from concrete
//! lifecycle callbacks, never from UI timers or model-generated text.
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const OBSERVABILITY_SCHEMA: &str = "sovereignty.turn-observability/1.0";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus { Verified, Inferred, Unverified, Contradicted, NotRun }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IdentityStatus { Verified, Unverified, Anonymous }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Who {
    /// Stable subject identifier from authenticated session claims, not model text.
    pub subject_id: Option<String>,
    pub identity_status: IdentityStatus,
    pub authorization_profile: Option<String>,
    pub identity_source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct What {
    pub request_id: String,
    pub action: String,
    pub result_summary: String,
    pub operations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct When {
    pub timestamp_utc: String,
    pub clock_source: String,
    pub clock_status: VerificationStatus,
}
impl When {
    pub fn now(clock_source: impl Into<String>, clock_status: VerificationStatus) -> Self {
        Self { timestamp_utc: Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true),
            clock_source: clock_source.into(), clock_status }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Where {
    pub record_id: Option<String>,
    pub retrieval_uri: Option<String>,
    pub retrieval_status: VerificationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Why {
    /// Bounded, user-viewable rationale summary; never private chain-of-thought.
    pub rationale_summary: String,
    pub policy_refs: Vec<String>,
    pub assumptions: Vec<String>,
    pub decision: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct How {
    pub execution_method: String,
    pub evidence_refs: Vec<String>,
    pub verification_method: Option<String>,
    pub output_status: VerificationStatus,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProvenance {
    pub provider_id: String,
    pub model_id: String,
    /// Runtime-supplied version or the literal VERSION_UNAVAILABLE.
    pub model_version: String,
    pub version_source: Option<String>,
}
impl ModelProvenance {
    pub fn new(provider_id: impl Into<String>, model_id: impl Into<String>,
        model_version: Option<&str>, version_source: Option<String>) -> Self {
        Self { provider_id: provider_id.into(), model_id: model_id.into(),
            model_version: model_version.filter(|v| !v.trim().is_empty())
                .unwrap_or("VERSION_UNAVAILABLE").to_owned(), version_source }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProgressStage {
    RequestReceived, IdentityAuthorized, PolicyEvaluated, ExecutionStarted,
    ExecutionFinished, OutputVerified, ScarPersisted, ReportDelivered,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StageState { Started, Completed, Failed, Blocked, NotApplicable }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgressEvent {
    pub request_id: String,
    pub stage: ProgressStage,
    pub state: StageState,
    pub timestamp_utc: String,
    /// Name of the concrete runtime callback that emitted this event.
    pub lifecycle_hook: String,
    pub detail: Option<String>,
}
impl ProgressEvent {
    pub fn from_hook(request_id: impl Into<String>, stage: ProgressStage,
        state: StageState, lifecycle_hook: impl Into<String>, detail: Option<String>) -> Self {
        Self { request_id: request_id.into(), stage, state,
            timestamp_utc: Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true),
            lifecycle_hook: lifecycle_hook.into(), detail }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TurnReport {
    pub schema: String,
    pub who: Who,
    pub what: What,
    pub when: When,
    #[serde(rename = "where")]
    pub where_: Where,
    pub why: Why,
    pub how: How,
    pub model: ModelProvenance,
    pub progress: Vec<ProgressEvent>,
}
impl TurnReport {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.schema != OBSERVABILITY_SCHEMA { return Err(ContractError::InvalidSchema); }
        if self.what.request_id.trim().is_empty() { return Err(ContractError::MissingRequestId); }
        if self.model.provider_id.trim().is_empty() || self.model.model_id.trim().is_empty() {
            return Err(ContractError::MissingModelIdentity);
        }
        if self.model.model_version.trim().is_empty() { return Err(ContractError::MissingModelVersion); }
        if DateTime::parse_from_rfc3339(&self.when.timestamp_utc).is_err() {
            return Err(ContractError::InvalidTimestamp);
        }
        if self.progress.iter().any(|event| event.request_id != self.what.request_id
            || event.lifecycle_hook.trim().is_empty()) {
            return Err(ContractError::InvalidProgressEvent);
        }
        Ok(())
    }
}

/// Typed record handed to the canonical SCAR integration. This contains a
/// concise explanation, not a chain-of-thought transcript.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConsentDecisionRecord {
    pub record_type: String,
    pub request_id: String,
    pub timestamp_utc: String,
    pub actor_subject_id: Option<String>,
    pub decision: String,
    pub rationale_summary: String,
    pub policy_refs: Vec<String>,
    pub evidence_refs: Vec<String>,
}
impl ConsentDecisionRecord {
    pub fn from_report(report: &TurnReport) -> Self {
        Self { record_type: "CONSENT_DECISION".to_owned(),
            request_id: report.what.request_id.clone(),
            timestamp_utc: report.when.timestamp_utc.clone(),
            actor_subject_id: report.who.subject_id.clone(),
            decision: report.why.decision.clone(),
            rationale_summary: report.why.rationale_summary.clone(),
            policy_refs: report.why.policy_refs.clone(),
            evidence_refs: report.how.evidence_refs.clone() }
    }
}

/// Adapter boundary to the canonical SCAR writer. Success must mean the
/// canonical writer durably appended and acknowledged the receipt.
pub trait ScarAppender: Send + Sync {
    fn append_consent_decision(&self, record: &ConsentDecisionRecord) -> Result<String, ContractError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractError {
    InvalidSchema, MissingRequestId, MissingModelIdentity, MissingModelVersion,
    InvalidTimestamp, InvalidProgressEvent, ScarAppendUnavailable, ScarAppendFailed(String),
}
impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSchema => write!(f, "unsupported observability schema"),
            Self::MissingRequestId => write!(f, "request_id is required"),
            Self::MissingModelIdentity => write!(f, "provider_id and model_id are required"),
            Self::MissingModelVersion => write!(f, "model_version is required; use VERSION_UNAVAILABLE"),
            Self::InvalidTimestamp => write!(f, "timestamp_utc must be RFC3339"),
            Self::InvalidProgressEvent => write!(f, "progress event is uncorrelated or lacks a lifecycle hook"),
            Self::ScarAppendUnavailable => write!(f, "canonical SCAR appender is unavailable"),
            Self::ScarAppendFailed(reason) => write!(f, "canonical SCAR append failed: {reason}"),
        }
    }
}
impl std::error::Error for ContractError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_model_version_uses_explicit_fallback() {
        let p = ModelProvenance::new("provider", "model", None, None);
        assert_eq!(p.model_version, "VERSION_UNAVAILABLE");
    }
    #[test]
    fn empty_model_version_uses_explicit_fallback() {
        let p = ModelProvenance::new("provider", "model", Some("  "), None);
        assert_eq!(p.model_version, "VERSION_UNAVAILABLE");
    }
    #[test]
    fn consent_decision_record_is_summary_only() {
        let record = ConsentDecisionRecord { record_type: "CONSENT_DECISION".into(),
            request_id: "req-1".into(), timestamp_utc: "2026-12-24T00:00:00Z".into(),
            actor_subject_id: Some("owner-1".into()), decision: "ALLOW".into(),
            rationale_summary: "Owner authorization matched the requested scope.".into(),
            policy_refs: vec!["policy://owner-consent".into()],
            evidence_refs: vec!["sha256:example".into()] };
        let json = serde_json::to_string(&record).unwrap();
        assert!(json.contains("CONSENT_DECISION"));
        assert!(!json.contains("chain_of_thought"));
    }
}
