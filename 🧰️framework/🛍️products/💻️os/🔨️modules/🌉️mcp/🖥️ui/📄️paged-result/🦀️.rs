//! 📄️ A result too large for one MCP answer is replaced by its summary and read in pages from `semio://result/{sha256}/{page}`.

use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// 📏️ The most one member of an answer may serialize to before it is paged.
pub const RESULT_INLINE_BYTES: usize = 1 << 18;
/// 📑️ The size of one page; a page ends on a character boundary, so it may differ by at most three bytes.
pub const RESULT_PAGE_BYTES: usize = 1 << 18;
/// 🗄️ The bytes of paged results one gateway process keeps; the oldest go first, the newest is always kept.
pub const RESULT_STORE_BYTES: usize = 1 << 29;
/// 🔗️ The resource prefix of a paged result.
pub const RESULT_RESOURCE_PREFIX: &str = "semio://result/";

/// 🗂️ Paged results, each readable only by the session that was handed its summary.
pub struct PagedResults {
    inline_bytes: usize,
    page_bytes: usize,
    store_bytes: usize,
    entries: Mutex<VecDeque<PagedResult>>,
}

struct PagedResult {
    owner: String,
    sha256: String,
    text: Arc<str>,
}

impl PagedResults {
    pub fn new(inline_bytes: usize, page_bytes: usize, store_bytes: usize) -> Self {
        Self { inline_bytes, page_bytes: page_bytes.max(4), store_bytes, entries: Mutex::new(VecDeque::new()) }
    }

    /// ✂️ Replaces every member of the answer object that is larger than the inline limit by its summary. An untrusted
    /// envelope keeps its provenance and pages only what is inside it.
    pub fn page_members(&self, owner: &str, answer: &mut serde_json::Value) {
        let Some(members) = answer.as_object_mut() else { return };
        for value in members.values_mut() {
            let enveloped = ["schema", "provenance", "content"].iter().all(|field| value.get(field).is_some());
            let Some(value) = (if enveloped { value.get_mut("content") } else { Some(value) }) else { continue };
            let text = value.to_string();
            if text.len() > self.inline_bytes {
                *value = self.retain(owner, value, text);
            }
        }
    }

    fn retain(&self, owner: &str, value: &serde_json::Value, text: String) -> serde_json::Value {
        let mut hash = framework_hash::Sha256::new();
        hash.update(text.as_bytes());
        let sha256 = framework_hash::hex_lower(&hash.finalize());
        let shape = match value {
            serde_json::Value::Array(items) => serde_json::json!({ "type": "array", "length": items.len() }),
            serde_json::Value::Object(members) => serde_json::json!({ "type": "object", "length": members.len() }),
            serde_json::Value::String(string) => serde_json::json!({ "type": "string", "length": string.len() }),
            _ => serde_json::json!({ "type": "scalar" }),
        };
        let summary = serde_json::json!({ "paged": true, "resource": format!("{RESULT_RESOURCE_PREFIX}{sha256}/{{page}}"), "sha256": sha256, "totalBytes": text.len(), "pageBytes": self.page_bytes, "pageCount": text.len().div_ceil(self.page_bytes), "shape": shape });
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|entry| entry.owner != owner || entry.sha256 != sha256);
        entries.push_back(PagedResult { owner: owner.to_string(), sha256, text: text.into() });
        let mut held: usize = entries.iter().map(|entry| entry.text.len()).sum();
        while held > self.store_bytes && entries.len() > 1 {
            held -= entries.pop_front().map_or(0, |entry| entry.text.len());
        }
        summary
    }

    /// 📖️ Page `page` (from 0) of the result `rest` names as `{sha256}/{page}`; the pages in order are the whole JSON text.
    pub fn read(&self, owner: &str, rest: &str) -> Result<String, GatewayError> {
        let gone = || GatewayError::new(GatewayErrorCode::NotFound, format!("no paged result at `{RESULT_RESOURCE_PREFIX}{rest}`; read the answer again — Kein seitenweises Ergebnis unter dieser Adresse; die Antwort erneut abrufen"));
        let (sha256, page) = rest.split_once('/').ok_or_else(gone)?;
        let page: usize = page.parse().map_err(|_| gone())?;
        let text = self.entries.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|entry| entry.owner == owner && entry.sha256 == sha256).map(|entry| Arc::clone(&entry.text)).ok_or_else(gone)?;
        if page >= text.len().div_ceil(self.page_bytes) {
            return Err(gone());
        }
        let boundary = |mut at: usize| {
            at = at.min(text.len());
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            at
        };
        Ok(text[boundary(page * self.page_bytes)..boundary((page + 1).saturating_mul(self.page_bytes))].to_string())
    }
}

/// 🌍️ The paged results of this gateway process.
pub fn paged_results() -> &'static PagedResults {
    static RESULTS: OnceLock<PagedResults> = OnceLock::new();
    RESULTS.get_or_init(|| PagedResults::new(RESULT_INLINE_BYTES, RESULT_PAGE_BYTES, RESULT_STORE_BYTES))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
