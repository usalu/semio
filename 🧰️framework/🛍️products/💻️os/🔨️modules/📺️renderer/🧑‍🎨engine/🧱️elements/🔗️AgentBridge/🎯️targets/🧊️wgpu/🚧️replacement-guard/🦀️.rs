//! 🚧️ Holds back a whole-document replacement that an agent's dispatch causes until a human approved exactly that run.
//! The gate follows the cause, not the call: the dispatch, every follow-up it causes and every typed operation it starts
//! carry it, so a late completion or a picked file is still held, and what a person triggers never is. An approved run
//! applies one replacement; a held one is dropped, never applied later. Twin of React's
//! `🏛️ShellHost/🚧️agent-replacement-guard`, proven on the same fixture.

use std::collections::BTreeMap;

/// ⌛️ The life of an approval handle in the gateway.
pub const AGENT_REPLACEMENT_HOLD_MS: u64 = 10 * 60 * 1000;
const RETAINED: usize = 512;

#[derive(Clone, Debug)]
struct Cause {
    key: String,
    approved: bool,
    expects_load: bool,
    refused: bool,
    loaded: bool,
    failed: bool,
    open: u32,
    reported: Option<serde_json::Value>,
}

/// 🚧️ Every agent run this shell still attributes effects to.
#[derive(Clone, Debug, Default)]
pub struct ReplacementGuard {
    causes: BTreeMap<u64, Cause>,
    next: u64,
    current: Option<u64>,
    operations: BTreeMap<(String, u32, u64), (Option<u64>, bool)>,
    actions: BTreeMap<(String, String), u64>,
    requests: BTreeMap<u64, u64>,
    holds: BTreeMap<String, u64>,
}

fn retain<K: Ord, V>(map: &mut BTreeMap<K, V>, key: K, value: V) {
    map.insert(key, value);
    if map.len() > RETAINED { map.pop_first(); }
}

impl ReplacementGuard {
    /// 🎬️ Declares one agent run; `key` names verb, instance and arguments, `expects_load` says the preview announced a replacement.
    pub fn declare(&mut self, key: String, approved: bool, expects_load: bool) -> u64 {
        if approved { self.holds.remove(&key); }
        self.next += 1;
        retain(&mut self.causes, self.next, Cause { key, approved, expects_load, refused: false, loaded: false, failed: false, open: 0, reported: None });
        self.next
    }

    /// 🧭️ Makes `cause` the one the following effects belong to and answers the previous one, to be restored.
    pub fn enter(&mut self, cause: Option<u64>) -> Option<u64> {
        std::mem::replace(&mut self.current, cause)
    }

    /// 👀️ The run whose effects are being applied now.
    pub fn current(&self) -> Option<u64> { self.current }

    /// 🏗️ Attributes a started typed operation to the current cause, or names it a person's.
    pub fn note_operation(&mut self, plugin_id: &str, instance_id: u32, operation: u64) {
        let entry = (plugin_id.to_string(), instance_id, operation);
        let id = self.current.filter(|id| self.causes.contains_key(id));
        if self.operations.get(&entry).is_some_and(|(started, _)| *started == id) { return; }
        if let Some(cause) = id.and_then(|id| self.causes.get_mut(&id)) { cause.open += 1; }
        retain(&mut self.operations, entry, (id, false));
    }

    /// 🏁️ Ends one typed operation; its later effects stay attributed to the run that started it.
    pub fn settle_operation(&mut self, plugin_id: &str, instance_id: u32, operation: u64, failed: bool) {
        let Some((id, settled)) = self.operations.get_mut(&(plugin_id.to_string(), instance_id, operation)) else { return };
        if *settled { return; }
        *settled = true;
        if let Some(cause) = id.and_then(|id| self.causes.get_mut(&id)) {
            cause.open = cause.open.saturating_sub(1);
            cause.failed |= failed;
        }
    }

    /// 📰️ The run a publication belongs to: its named operation's; unnamed, an unsettled agent operation's, else the last operation's.
    pub fn publication_cause(&self, plugin_id: &str, instance_id: u32, operation: Option<u64>) -> Option<u64> {
        if let Some(operation) = operation { return self.operations.get(&(plugin_id.to_string(), instance_id, operation)).and_then(|(cause, _)| *cause); }
        let of_instance = || self.operations.iter().filter(move |((plugin, instance, _), _)| plugin == plugin_id && *instance == instance_id);
        of_instance().filter(|(_, (_, settled))| !*settled).filter_map(|(_, (cause, _))| *cause).last()
            .or_else(|| of_instance().last().and_then(|(_, (cause, _))| *cause))
    }

    /// 📂️ Keeps a run open while something of it, such as a file dialog or an extension, is still unanswered.
    pub fn open_work(&mut self, cause: u64) {
        if let Some(cause) = self.causes.get_mut(&cause) { cause.open += 1; }
    }

    /// 📪️ Answers one [`Self::open_work`].
    pub fn close_work(&mut self, cause: u64) {
        if let Some(cause) = self.causes.get_mut(&cause) { cause.open = cause.open.saturating_sub(1); }
    }

    /// 📎️ Binds the follow-up action a picker answers with to the current cause; a person's request of it unbinds it.
    pub fn follow_action(&mut self, controller_id: &str, action: &str) {
        if action.is_empty() { return; }
        let entry = (controller_id.to_string(), action.to_string());
        match self.current {
            Some(cause) => retain(&mut self.actions, entry, cause),
            None => { self.actions.remove(&entry); }
        }
    }

    /// 🔎️ The run a dispatched follow-up action belongs to.
    pub fn action_cause(&self, controller_id: &str, action: &str) -> Option<u64> {
        self.actions.get(&(controller_id.to_string(), action.to_string())).copied()
    }

    /// 🧩️ Binds an extension request to the current cause until it ran.
    pub fn follow_request(&mut self, request: u64) {
        let Some(cause) = self.current else { return };
        self.open_work(cause);
        retain(&mut self.requests, request, cause);
    }

    /// 📤️ Takes the run an extension request belongs to; the caller closes its work once it ran.
    pub fn take_request(&mut self, request: u64) -> Option<u64> { self.requests.remove(&request) }

    /// 🚧️ Whether an effect batch with these replacements is held; `origins` names, per replacement, the operation that carries it.
    /// A held run that was already reported final answers its transaction once, so the agent can still be told.
    pub fn refuses(&mut self, plugin_id: &str, instance_id: u32, origins: &[Option<u64>], now_ms: u64) -> (bool, Option<serde_json::Value>) {
        let attributed = origins.iter().find_map(|origin| match origin.and_then(|operation| self.operations.get(&(plugin_id.to_string(), instance_id, operation))) {
            Some((cause, _)) => *cause,
            None => self.current,
        });
        let Some(cause) = attributed.and_then(|id| self.causes.get_mut(&id)) else { return (false, None) };
        if cause.approved && !cause.loaded {
            cause.loaded = true;
            return (false, None);
        }
        cause.refused = true;
        self.holds.entry(cause.key.clone()).or_insert(now_ms + AGENT_REPLACEMENT_HOLD_MS);
        (true, cause.reported.take())
    }

    /// 🚧️ Whether this run was held.
    pub fn refused(&self, cause: u64) -> bool { self.causes.get(&cause).is_some_and(|cause| cause.refused) }

    /// 🧾️ What the shell may claim about a run.
    pub fn state(&self, cause: u64) -> &'static str {
        match self.causes.get(&cause) {
            Some(cause) if cause.refused => "held",
            Some(cause) if cause.loaded => "applied",
            Some(cause) if cause.failed => "refused",
            Some(cause) if cause.open > 0 || cause.expects_load => "running",
            _ => "applied",
        }
    }

    /// 📣️ Notes that the caller heard this transaction's final outcome, so a later hold is told apart.
    pub fn report_final(&mut self, cause: u64, txn_id: &str) { self.report(cause, serde_json::json!({"txnId":txn_id})); }

    /// 📢️ The same for a run that is no transaction: it is told by its verb.
    pub fn report_verb(&mut self, cause: u64, verb: &str) { self.report(cause, serde_json::json!({"verb":verb})); }

    fn report(&mut self, cause: u64, late: serde_json::Value) {
        if let Some(cause) = self.causes.get_mut(&cause) { cause.reported = Some(late); }
    }

    /// 🗣️ What the person is told when a replacement is held.
    pub fn held_text(&self, locale: semio_ui_locale::Locale) -> String {
        super::agent_label("Not loaded: an agent's action would replace the document and its history for good, and nobody approved that.", "Nicht geladen: Eine Aktion eines Agenten würde das Dokument samt Verlauf unwiderruflich ersetzen und wurde dafür nicht genehmigt.", locale)
    }

    /// 📅️ What the person is told when a held replacement was never approved.
    pub fn expired_text(&self, locale: semio_ui_locale::Locale) -> String {
        super::agent_label("The approval expired: the document was not replaced.", "Die Genehmigung ist abgelaufen: Das Dokument wurde nicht ersetzt.", locale)
    }

    /// ⌛️ Drops the holds nobody approved in time and says whether one expired.
    pub fn expire(&mut self, now_ms: u64) -> bool {
        let held = self.holds.len();
        self.holds.retain(|_, deadline| *deadline > now_ms);
        held != self.holds.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follow_ups_match_the_shared_corpus() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🧫️fixtures/🧵️follow-up.json")).unwrap();
        let mut guard = ReplacementGuard::default();
        for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
            let cause = guard.declare(case["name"].as_str().unwrap().into(), case["approved"].as_bool().unwrap(), case["expectsLoad"].as_bool().unwrap());
            let (own, person) = (2 * index as u64 + 1, 2 * index as u64 + 2);
            let seen: Vec<&str> = case["steps"].as_array().unwrap().iter().map(|step| {
                let load = |guard: &mut ReplacementGuard, running: Option<u64>, origin: Option<u64>| {
                    let previous = guard.enter(running);
                    let held = guard.refuses("plugin", 1, &[origin], 0).0;
                    guard.enter(previous);
                    if held { "dropped" } else { "loaded" }
                };
                match step.as_str().unwrap() {
                    "start" => { guard.enter(Some(cause)); guard.note_operation("plugin", 1, own); guard.enter(None); }
                    "person-start" => guard.note_operation("plugin", 1, person),
                    "settle" => guard.settle_operation("plugin", 1, own, false),
                    "fail" => guard.settle_operation("plugin", 1, own, true),
                    "open" => guard.open_work(cause),
                    "close" => guard.close_work(cause),
                    "load" => return load(&mut guard, Some(cause), None),
                    "late-load" => return load(&mut guard, None, Some(own)),
                    "person-load" => return load(&mut guard, Some(cause), Some(person)),
                    "direct" => return load(&mut guard, Some(cause), None),
                    "check" => {}
                    other => panic!("unknown step {other}"),
                }
                guard.state(cause)
            }).collect();
            let expected: Vec<&str> = case["seen"].as_array().unwrap().iter().map(|state| state.as_str().unwrap()).collect();
            assert_eq!(seen, expected, "{}", case["name"]);
        }
    }

    #[test]
    fn after_an_agent_verb_a_persons_load_passes_and_a_late_hold_is_told_once() {
        let mut guard = ReplacementGuard::default();
        let cause = guard.declare("load".into(), false, false);
        guard.enter(Some(cause));
        guard.note_operation("plugin", 1, 7);
        guard.enter(None);
        guard.report_verb(cause, "historyVerb");
        guard.note_operation("plugin", 1, 8);
        guard.settle_operation("plugin", 1, 7, false);
        assert_eq!(guard.publication_cause("plugin", 1, Some(8)), None);
        assert_eq!(guard.publication_cause("plugin", 1, None), None);
        assert_eq!(guard.refuses("plugin", 1, &[Some(8)], 0), (false, None));
        assert_eq!(guard.refuses("plugin", 2, &[Some(7)], 0), (false, None));
        assert_eq!(guard.refuses("plugin", 1, &[Some(7)], 0), (true, Some(serde_json::json!({"verb":"historyVerb"}))));
        assert_eq!(guard.refuses("plugin", 1, &[Some(7)], 0), (true, None));
        assert!(!guard.expire(AGENT_REPLACEMENT_HOLD_MS - 1));
        assert!(guard.expire(AGENT_REPLACEMENT_HOLD_MS));
    }
}
