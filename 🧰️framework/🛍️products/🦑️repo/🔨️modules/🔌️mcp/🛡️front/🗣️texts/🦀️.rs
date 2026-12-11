//! 🗣️ Every text the front says on its own, in every language and with no default one: the typed faults a client receives and the progress line of a waiting request.

use crate::scan::quote;

/// ⚠️ The closed set of faults the front reports itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    BackendUnavailable,
    BackendLost,
    WaitExpired,
    Malformed,
}

impl Fault {
    pub const fn kind(self) -> &'static str {
        match self {
            Fault::BackendUnavailable => "backend-unavailable",
            Fault::BackendLost => "backend-lost",
            Fault::WaitExpired => "backend-wait-expired",
            Fault::Malformed => "malformed-message",
        }
    }

    pub const fn code(self) -> i64 {
        match self {
            Fault::BackendUnavailable => -32001,
            Fault::BackendLost => -32003,
            Fault::WaitExpired => -32004,
            Fault::Malformed => -32700,
        }
    }

    pub const fn retryable(self) -> bool { !matches!(self, Fault::Malformed) }

    pub const fn english(self) -> &'static str {
        match self {
            Fault::BackendUnavailable => "The backend could not be started. The front keeps retrying and reconnects on its own once the backend works again.",
            Fault::BackendLost => "The backend stopped while this request was running. The request may or may not have taken effect; the front has already started a new backend, so check the result and retry.",
            Fault::WaitExpired => "The backend did not become ready within the wait bound. The front keeps retrying and reconnects on its own; retry the request.",
            Fault::Malformed => "The message is not a JSON-RPC object.",
        }
    }

    pub const fn german(self) -> &'static str {
        match self {
            Fault::BackendUnavailable => "Das Backend konnte nicht gestartet werden. Die Vorderseite versucht es weiter und verbindet sich von selbst wieder, sobald das Backend funktioniert.",
            Fault::BackendLost => "Das Backend wurde beendet, während diese Anfrage lief. Die Anfrage kann gewirkt haben oder nicht; die Vorderseite hat bereits ein neues Backend gestartet, prüfe das Ergebnis und wiederhole.",
            Fault::WaitExpired => "Das Backend wurde innerhalb der Wartegrenze nicht bereit. Die Vorderseite versucht es weiter und verbindet sich von selbst wieder; wiederhole die Anfrage.",
            Fault::Malformed => "Die Nachricht ist kein JSON-RPC-Objekt.",
        }
    }

    pub const fn remedy_english(self) -> &'static str {
        match self {
            Fault::Malformed => "Send one JSON-RPC object per line.",
            _ => "Check the backend with `repo mcp --front-health`; if the repo installation is missing or broken run `repo run repo-mcp:install`.",
        }
    }

    pub const fn remedy_german(self) -> &'static str {
        match self {
            Fault::Malformed => "Sende ein JSON-RPC-Objekt pro Zeile.",
            _ => "Prüfe das Backend mit `repo mcp --front-health`; fehlt die Repo-Installation oder ist sie defekt, führe `repo run repo-mcp:install` aus.",
        }
    }
}

/// 📮️ The JSON-RPC error response of one fault; `id` is the raw id token of the failed request (`null` when it has none) and `detail` the bounded cause.
pub fn fault_response(id: &str, fault: Fault, detail: &str) -> String {
    let en = fault.english();
    let de = fault.german();
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":{},\"message\":{},\"data\":{{\"kind\":{},\"retryable\":{},\"en\":{},\"de\":{},\"remedy\":{{\"en\":{},\"de\":{}}},\"detail\":{}}}}}}}",
        fault.code(), quote(&format!("{en} / {de}")), quote(fault.kind()), fault.retryable(), quote(en), quote(de),
        quote(fault.remedy_english()), quote(fault.remedy_german()), quote(detail),
    )
}

/// ⏳️ The progress line of a request that waits for the backend.
pub fn waiting_message(elapsed_ms: u64, bound_ms: u64, detail: &str) -> String {
    let (seconds, bound) = (elapsed_ms / 1000, bound_ms / 1000);
    let tail = if detail.is_empty() { String::new() } else { format!(": {detail}") };
    format!("Waiting for the backend ({seconds} s of {bound} s) / Warte auf das Backend ({seconds} s von {bound} s){tail}")
}
