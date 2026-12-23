//! ⚠️ Gateway-domain error type and its JSON-RPC/MCP-tool-result projections, shared by every [Design notes](README.md#source-notes-1).

use semio_framework_value::DslValue;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_value::ValueError;
use serde::Deserialize;
use serde::Serialize;

//#region 🔖️GatewayErrorCode

/// 🏷️ The twelve gateway failure codes every capability surface can raise — see this file's module
/// doc for the frozen source of truth.
// 🌱️ `rename_all = "SCREAMING_SNAKE_CASE"` has no `#[value(rename_all = …)]` equivalent (the derive
// only supports camelCase/kebab-case/lowercase/snake_case) — spelled out per-variant instead, same
// wire names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GatewayErrorCode {
    #[value(rename = "INPUT_INVALID")]
    InputInvalid,
    #[value(rename = "PRECONDITION_FAILED")]
    PreconditionFailed,
    #[value(rename = "REVISION_CONFLICT")]
    RevisionConflict,
    #[value(rename = "PERMISSION_DENIED")]
    PermissionDenied,
    #[value(rename = "APPROVAL_REQUIRED")]
    ApprovalRequired,
    #[value(rename = "PLUGIN_UNAVAILABLE")]
    PluginUnavailable,
    #[value(rename = "SIDE_EFFECT_REJECTED")]
    SideEffectRejected,
    #[value(rename = "CANCELLED")]
    Cancelled,
    #[value(rename = "COMPENSATION_FAILED")]
    CompensationFailed,
    #[value(rename = "NOT_FOUND")]
    NotFound,
    #[value(rename = "BUDGET_EXCEEDED")]
    BudgetExceeded,
    #[value(rename = "INTERNAL")]
    Internal,
}

impl GatewayErrorCode {
    /// 🏷️ The `SCREAMING_SNAKE_CASE` name this code carries on the wire.
    pub fn wire_name(self) -> String {
        serde_json::to_value(self).ok().and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default()
    }

    /// 🔢️ The nearest-fit JSON-RPC 2.0 standard error code for this gateway code when it surfaces as [Design notes](README.md#source-notes-53).
    pub fn json_rpc_code(self) -> i64 {
        match self {
            GatewayErrorCode::InputInvalid | GatewayErrorCode::NotFound | GatewayErrorCode::PreconditionFailed | GatewayErrorCode::RevisionConflict => -32602,
            GatewayErrorCode::PermissionDenied
            | GatewayErrorCode::ApprovalRequired
            | GatewayErrorCode::PluginUnavailable
            | GatewayErrorCode::SideEffectRejected
            | GatewayErrorCode::Cancelled
            | GatewayErrorCode::CompensationFailed
            | GatewayErrorCode::BudgetExceeded
            | GatewayErrorCode::Internal => -32603,
        }
    }
}

impl GatewayErrorCode {
    /// 🗣️ What this code means and what to do about it, in English and German — what every projected error carries when
    /// the site that raised it says nothing more specific.
    pub fn sentences(self) -> [(&'static str, &'static str); 2] {
        match self {
            Self::InputInvalid => [
                ("The call's arguments are not accepted.", "Die Argumente des Aufrufs werden nicht angenommen."),
                ("Correct the arguments the message names and call again.", "Die in der Meldung genannten Argumente berichtigen und erneut aufrufen."),
            ],
            Self::PreconditionFailed => [
                ("The call is not possible in the current state.", "Der Aufruf ist im jetzigen Zustand nicht möglich."),
                ("Read the current state, make the change the message names and call again.", "Den jetzigen Stand lesen, die in der Meldung genannte Voraussetzung herstellen und erneut aufrufen."),
            ],
            Self::RevisionConflict => [
                ("The artifact changed since it was read.", "Das Artefakt wurde seit dem Lesen geändert."),
                ("Read the artifact again and repeat the call against the new revision.", "Das Artefakt erneut lesen und den Aufruf auf die neue Revision bezogen wiederholen."),
            ],
            Self::PermissionDenied => [
                ("This principal may not do this.", "Dieser Akteur darf das nicht."),
                ("Ask the person who starts the gateway to grant the scope the message names with --scopes.", "Die Person, die das Gateway startet, um die in der Meldung genannte Berechtigung per --scopes bitten."),
            ],
            Self::ApprovalRequired => [
                ("A person has to approve this and nobody could be asked.", "Ein Mensch muss das freigeben, und niemand konnte gefragt werden."),
                ("Attach a Semio shell or a client with elicitation, then repeat the call.", "Eine Semio-Shell oder einen Client mit elicitation anbinden und den Aufruf wiederholen."),
            ],
            Self::PluginUnavailable => [
                ("Something this call needs is not available.", "Etwas, das dieser Aufruf braucht, ist nicht verfügbar."),
                ("Provide what the message names and call again.", "Das in der Meldung Genannte bereitstellen und erneut aufrufen."),
            ],
            Self::SideEffectRejected => [
                ("The change was refused.", "Die Änderung wurde abgelehnt."),
                ("Read the reason in the message, adjust the call and try again.", "Den Grund in der Meldung lesen, den Aufruf anpassen und erneut versuchen."),
            ],
            Self::Cancelled => [
                ("The call was cancelled.", "Der Aufruf wurde abgebrochen."),
                ("Repeat the call if it is still wanted.", "Den Aufruf wiederholen, falls er noch gewünscht ist."),
            ],
            Self::CompensationFailed => [
                ("A failed change could not be fully taken back.", "Eine fehlgeschlagene Änderung konnte nicht vollständig zurückgenommen werden."),
                ("Read the history of every artifact the call touched and undo what remains.", "Den Verlauf aller betroffenen Artefakte lesen und Verbliebenes rückgängig machen."),
            ],
            Self::NotFound => [
                ("What the call names does not exist.", "Das im Aufruf Genannte gibt es nicht."),
                ("List or search for the id and call again with one that exists.", "Die Kennung auflisten oder suchen und mit einer vorhandenen erneut aufrufen."),
            ],
            Self::BudgetExceeded => [
                ("The call needs more than its budget.", "Der Aufruf braucht mehr, als sein Budget erlaubt."),
                ("Narrow the call or repeat it later.", "Den Aufruf eingrenzen oder später wiederholen."),
            ],
            Self::Internal => [
                ("The gateway failed.", "Das Gateway ist gescheitert."),
                ("Repeat the call; if it fails again, report it with the message.", "Den Aufruf wiederholen; scheitert er erneut, mit der Meldung melden."),
            ],
        }
    }
}

//#endregion 🔖️GatewayErrorCode

//#region 🔖️GatewayError

/// 🌉️ `serde_json::Value` ↔ `DslValue` bridge for `GatewayError::details`, built on `🌱️value/🦀️.rs`'s
/// own infallible `From<&DslValue>`/`From<&serde_json::Value>` impls — a wire-shape-preserving
/// round-trip, never lossy.
fn json_value_to_dsl(value: &serde_json::Value) -> DslValue {
    DslValue::from(value)
}

/// 🌉️ See [`json_value_to_dsl`] — the `FromValue` direction, infallible.
fn dsl_to_json_value(value: DslValue) -> Result<serde_json::Value, ValueError> {
    Ok(serde_json::Value::from(value))
}

/// 🚧️ The one error shape every gateway operation returns internally, before a call site decides
/// whether it becomes a JSON-RPC protocol error or a tool-result `isError:true` payload. Implements
/// `std::error::Error` so it composes with `?` in ordinary fallible Rust code, not
/// only at the JSON-RPC/tool-result boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema, ToValue, FromValue)]
pub struct GatewayError {
    pub code: GatewayErrorCode,
    pub message: String,
    #[serde(default)]
    #[value(default, serialize_with = "json_value_to_dsl", deserialize_with = "dsl_to_json_value")]
    pub details: serde_json::Value,
    pub retryable: bool,
}

impl std::fmt::Display for GatewayError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for GatewayError {}

impl GatewayError {
    /// 🆕️ A fresh, non-retryable error with empty `details`.
    pub fn new(code: GatewayErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into(), details: serde_json::Value::Null, retryable: false }
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = details;
        self
    }

    /// 🧩️ Adds call context to the details this error already carries: existing keys (a typed cause such as `missingModel`) are kept, absent ones are filled, non-object details stay untouched.
    pub fn with_context(mut self, context: serde_json::Value) -> Self {
        self.details = match (std::mem::take(&mut self.details), context) {
            (serde_json::Value::Null, context) => context,
            (serde_json::Value::Object(mut own), serde_json::Value::Object(extra)) => {
                for (key, value) in extra {
                    own.entry(key).or_insert(value);
                }
                serde_json::Value::Object(own)
            }
            (own, _) => own,
        };
        self
    }

    pub fn retryable(mut self) -> Self {
        self.retryable = true;
        self
    }

    /// 🌍️ Says what happened and what to do in both languages, more specifically than the code alone does.
    pub fn described(self, summary: (&str, &str), remedy: (&str, &str)) -> Self {
        let mut described = self.with_context(serde_json::json!({ "summary": { "en": summary.0, "de": summary.1 } }));
        described = described.with_context(serde_json::json!({ "remedy": { "en": remedy.0, "de": remedy.1 } }));
        described
    }

    /// 🗣️ The details as a caller sees them: a site that wrote its own `summary` keeps them as they are; every other error
    /// gets a `summary` and, unless it brought one, a `remedy`, each in English and German.
    fn localized_details(&self) -> serde_json::Value {
        if self.details.get("summary").is_some() {
            return self.details.clone();
        }
        let [(summary_en, summary_de), (remedy_en, remedy_de)] = self.code.sentences();
        self.clone().described((summary_en, summary_de), (remedy_en, remedy_de)).details
    }

    /// 🧾️ Structured payload for an MCP `CallToolResult{isError:true, structuredContent: ..}` — a
    /// TOOL-execution failure, never turned into a JSON-RPC error response (`protocol`'s dispatcher
    /// is the single call site that makes this choice; see its own module doc).
    pub fn to_tool_error_payload(&self) -> serde_json::Value {
        serde_json::json!({ "code": self.code, "message": self.message, "details": self.localized_details(), "retryable": self.retryable })
    }

    /// 🧾️ `(json_rpc_code, message, data)` for a JSON-RPC error response — used only when a
    /// `GatewayError` represents a PROTOCOL failure (malformed request, unknown method/capability id
    /// resolved before any tool body ran).
    pub fn to_json_rpc_parts(&self) -> (i64, String, serde_json::Value) {
        (self.code.json_rpc_code(), self.message.clone(), serde_json::json!({ "gatewayCode": self.code, "details": self.localized_details(), "retryable": self.retryable }))
    }
}

//#endregion 🔖️GatewayError

//#region 🧪️Tests
//#endregion 🧪️Tests
