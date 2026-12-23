//! 📇️ When the gateway asks a guest for a history head that is due: only between commands, after a quiet moment, never inside an acknowledged save.
use std::collections::BTreeMap;

/// ⏱️ The least time without a command before a head is built.
pub const HEAD_QUIET_MILLISECONDS: u64 = 200;
/// ⚖️ How many times its expected build time a document stays quiet before its head is built.
pub const HEAD_QUIET_PER_BUILD: u64 = 10;
/// 🚦️ Past this many edits without a head, a quiet of [`HEAD_PRESSED_QUIET_PER_BUILD`] build times is enough, so steady traffic gets one too.
pub const HEAD_PRESSED_LATER_EDITS: u64 = 32;
/// 🚦️ The quiet, in expected build times, once a head is pressed.
pub const HEAD_PRESSED_QUIET_PER_BUILD: u64 = 2;
/// 📏️ The build rate assumed until a document's first head was measured: about one second per megabyte of its stored pair.
pub const HEAD_BUILD_NANOSECONDS_PER_BYTE: u64 = 1_000;
/// 🧍️ The longest expected build while a document is open; a longer one waits for the close.
pub const HEAD_OPEN_LIMIT_MILLISECONDS: u64 = 2_000;
/// 🚪️ The longest a closing gateway spends on one due head.
pub const HEAD_CLOSE_LIMIT_MILLISECONDS: u64 = 5_000;

#[derive(Clone)]
struct Due<T> {
    head: T,
    bytes: u64,
    later_edits: u64,
}

/// 📇️ The heads that are due, what building each document's head took, the heads a guest could not build and whether a command is running.
/// Every time is a millisecond reading of the caller's clock.
pub struct HeadSchedule<T: Clone + PartialEq> {
    due: BTreeMap<String, Due<T>>,
    measured: BTreeMap<String, u64>,
    refused: BTreeMap<String, T>,
    commands: usize,
    quiet_since: u64,
}

impl<T: Clone + PartialEq> Default for HeadSchedule<T> {
    fn default() -> Self {
        Self { due: BTreeMap::new(), measured: BTreeMap::new(), refused: BTreeMap::new(), commands: 0, quiet_since: 0 }
    }
}

impl<T: Clone + PartialEq> HeadSchedule<T> {
    /// ▶️ A command waits for or holds the guest.
    pub fn enter(&mut self) {
        self.commands += 1;
    }

    /// ⏹️ A command ended at `now`.
    pub fn leave(&mut self, now: u64) {
        self.commands = self.commands.saturating_sub(1);
        self.quiet_since = now;
    }

    /// 🙋️ Whether a command wants the guest.
    pub fn busy(&self) -> bool {
        self.commands > 0
    }

    /// 📝️ Records the head due for `document`, whose stored pair holds `bytes` and `later_edits` edits past its last head. A head the guest
    /// could not build for this same content is not asked again, and one expected to take more than half of the guest's `call_limit` counts as
    /// too large for one step: running out inside the build would trap the guest.
    pub fn record(&mut self, document: String, head: T, bytes: u64, later_edits: u64, call_limit: u64) {
        if self.expected(&document, bytes) > call_limit / 2 {
            self.refuse(&document, &head);
        } else if self.refused.get(&document) != Some(&head) {
            self.due.insert(document, Due { head, bytes, later_edits });
        }
    }

    fn expected(&self, document: &str, bytes: u64) -> u64 {
        self.measured.get(document).copied().unwrap_or_else(|| bytes.saturating_mul(HEAD_BUILD_NANOSECONDS_PER_BYTE) / 1_000_000)
    }

    fn quiet_needed(&self, document: &str, due: &Due<T>) -> u64 {
        let expected = self.expected(document, due.bytes);
        if due.later_edits > HEAD_PRESSED_LATER_EDITS {
            expected.saturating_mul(HEAD_PRESSED_QUIET_PER_BUILD)
        } else {
            expected.saturating_mul(HEAD_QUIET_PER_BUILD).max(HEAD_QUIET_MILLISECONDS)
        }
    }

    /// ⏭️ The head to build at `now`; it stays due until it is settled or refused.
    pub fn next(&self, now: u64) -> Option<(String, T)> {
        if self.busy() {
            return None;
        }
        let quiet = now.saturating_sub(self.quiet_since);
        self.due.iter().find(|(document, due)| self.expected(document, due.bytes) <= HEAD_OPEN_LIMIT_MILLISECONDS && quiet >= self.quiet_needed(document, due)).map(|(document, due)| (document.clone(), due.head.clone()))
    }

    /// 🚪️ The heads a closing gateway builds at once, whatever the quiet: those expected within [`HEAD_CLOSE_LIMIT_MILLISECONDS`].
    pub fn closing(&self) -> Vec<(String, T)> {
        self.due.iter().filter(|(document, due)| self.expected(document, due.bytes) <= HEAD_CLOSE_LIMIT_MILLISECONDS).map(|(document, due)| (document.clone(), due.head.clone())).collect()
    }

    /// ✅️ The head was written after a build of `took` milliseconds, or the history moved past it; a newer due head of the document stays.
    pub fn settle(&mut self, document: &str, head: &T, took: Option<u64>) {
        if let Some(took) = took {
            self.measured.insert(document.to_string(), took);
        }
        if self.due.get(document).is_some_and(|due| due.head == *head) {
            self.due.remove(document);
        }
    }

    /// ⛔️ The guest could not build `head` in one step: remembered for this content.
    pub fn refuse(&mut self, document: &str, head: &T) {
        self.refused.insert(document.to_string(), head.clone());
        self.settle(document, head, None);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn heads_are_built_as_the_shared_cases_say() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/schedule.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let mut schedule = super::HeadSchedule::<u64>::default();
            for (step, event) in case["events"].as_array().expect("events").iter().enumerate() {
                let number = |at: usize| event[at].as_u64().expect("number");
                match event[0].as_str().expect("event") {
                    "enter" => schedule.enter(),
                    "leave" => schedule.leave(number(1)),
                    "record" => schedule.record("doc".to_string(), number(1), number(2), number(3), event[4].as_u64().unwrap_or(u64::MAX)),
                    "settle" => schedule.settle("doc", &number(1), event[2].as_u64()),
                    "refuse" => schedule.refuse("doc", &number(1)),
                    "next" => assert_eq!(schedule.next(number(1)).map(|(_, head)| head), event[2].as_u64(), "{} step {step}", case["id"]),
                    "closing" => assert_eq!(schedule.closing().first().map(|(_, head)| *head), event[1].as_u64(), "{} step {step}", case["id"]),
                    other => panic!("unknown event {other}"),
                }
            }
        }
    }
}
