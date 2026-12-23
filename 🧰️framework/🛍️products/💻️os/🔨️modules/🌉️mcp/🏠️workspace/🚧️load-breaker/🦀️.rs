//! 🚧️ A document whose load keeps failing is refused at once for a while instead of occupying the gateway with the same load again.
use std::collections::BTreeMap;

/// 🔁️ The loads of one content that may fail, each on a fresh guest, before it is refused without another try.
pub const LOAD_ATTEMPTS: u32 = 3;
/// ⏳️ How long such a content is refused before one more try is allowed.
pub const LOAD_BLOCK_MILLISECONDS: u64 = 60_000;

/// 🧾️ Why a content is refused and for how many more milliseconds.
#[derive(Debug, PartialEq, Eq)]
pub struct Blocked {
    pub reason: String,
    pub retry_after_milliseconds: u64,
}

struct Failures {
    content: u64,
    attempts: u32,
    at: u64,
    reason: String,
}

/// 🚧️ The failed loads per document. Every time is a millisecond reading of the caller's clock.
#[derive(Default)]
pub struct LoadBreaker {
    failures: BTreeMap<String, Failures>,
}

impl LoadBreaker {
    /// 🚪️ Whether `content` of `document` may be loaded at `now`.
    pub fn admit(&self, document: &str, content: u64, now: u64) -> Result<(), Blocked> {
        let Some(failures) = self.failures.get(document).filter(|failures| failures.content == content && failures.attempts >= LOAD_ATTEMPTS) else { return Ok(()) };
        let waited = now.saturating_sub(failures.at);
        if waited >= LOAD_BLOCK_MILLISECONDS {
            return Ok(());
        }
        Err(Blocked { reason: failures.reason.clone(), retry_after_milliseconds: LOAD_BLOCK_MILLISECONDS - waited })
    }

    /// ❌️ Counts one failed load; other content of the document starts its own count.
    pub fn failed(&mut self, document: &str, content: u64, now: u64, reason: String) {
        let attempts = self.failures.get(document).filter(|failures| failures.content == content).map_or(1, |failures| failures.attempts.saturating_add(1));
        self.failures.insert(document.to_string(), Failures { content, attempts, at: now, reason });
    }

    /// ✅️ A load succeeded.
    pub fn succeeded(&mut self, document: &str) {
        self.failures.remove(document);
    }
}

#[cfg(test)]
mod tests {
    /// 🚧️ The shared cases: `failed` and `succeeded` record, `admit` answers the milliseconds still refused, or `null`.
    #[test]
    fn loads_are_admitted_as_the_shared_cases_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/loads.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let mut breaker = super::LoadBreaker::default();
            for (step, event) in case["events"].as_array().expect("events").iter().enumerate() {
                let (document, content, now) = (event[1].as_str().expect("document"), event[2].as_u64().expect("content"), event[3].as_u64().expect("time"));
                match event[0].as_str().expect("event") {
                    "failed" => breaker.failed(document, content, now, "reason".to_string()),
                    "succeeded" => breaker.succeeded(document),
                    "admit" => assert_eq!(breaker.admit(document, content, now).err().map(|blocked| blocked.retry_after_milliseconds), event[4].as_u64(), "{} step {step}", case["id"]),
                    other => panic!("unknown event {other}"),
                }
            }
        }
    }
}
