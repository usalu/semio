"""🔔️ An answer receiver cannot dispatch the tick a settlement re-armed, so it leaves the window owing it instead of armed forever: `rearmed-tick-stays-owed.py <tree>...`; refuses a tree that differs."""
import sys

H = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/"
LATCH = H + "⏱️eval-session/🔒️window-tick-latch/🦀️.rs"
EVALUATION = H + "📥️evaluation/🦀️.rs"
PREVIEW = H + "📥️preview/🦀️.rs"
LAWS = H + "🧪️tests/🔬️unit/🔁️extension-bridge-and-chain-census-laws/🦀️.rs"
ANCHOR = "    /// 🔁️ Allows an owed, uncancelled continuation only within the caller’s time budget.\n"
OWING = '''    /// 🔔️ Settles one answer for a receiver that dispatches nothing: a tick that waited for the answer stays owed, so the
    /// run job or an inline continuation picks it up. An armed latch nobody dispatches is never owed again.
    pub fn {name}_owing(&mut self, {parameter}, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), ValueError> {{
        let (rearmed, progress) = self.{name}({argument}, grant)?;
        if rearmed {{
            let latch = self.window_tick_key_latch_mut({key}, grant)?;
            latch.armed = false;
            latch.unfinished = true;
        }}
        Ok((rearmed, progress))
    }}

'''
LAW = '''
#[test]
fn a_tick_that_waited_for_an_answer_stays_owed_after_a_receiver_settles_it() {
    let mut session = FlowEvalSession::new();
    prepare_fixture_window(&mut session);
    session.arm_window_tick("preview-1",FIXTURE_SESSION_GRANT).unwrap();
    session.begin_window_tick("preview-1",FIXTURE_SESSION_GRANT).unwrap();
    session.note_window_extensions_in_flight("preview-1", 1,FIXTURE_SESSION_GRANT).unwrap();
    session.note_window_tick_outcome("preview-1", false,FIXTURE_SESSION_GRANT).unwrap();
    assert!(!session.arm_window_tick("preview-1",FIXTURE_SESSION_GRANT).unwrap().0, "a tick during an answer in flight is recorded as owed");
    session.settle_window_extension_owing("preview-1",FIXTURE_SESSION_GRANT).unwrap();
    assert!(!session.window_tick_is_armed("preview-1"), "nobody dispatched it, so it is not armed");
    assert!(session.window_tick_owed("preview-1"), "the window owes exactly that tick");
    assert!(session.arm_window_tick("preview-1",FIXTURE_SESSION_GRANT).unwrap().0, "and the next dispatch runs it");
    session.retire_cold();
}
'''


def one(text, old, new, label):
    assert text.count(old) == 1, (label, text.count(old), old[:80])
    return text.replace(old, new)


writes = {}
for tree in sys.argv[1:]:
    def read(path):
        return open(f"{tree}/{path}", encoding="utf-8").read()
    latch = read(LATCH)
    assert "_owing(" not in latch, tree
    methods = OWING.format(name="settle_window_extension", parameter="window_id: &str", argument="window_id", key="FlowEvalWindowKey::cold(window_id)")
    evaluation = read(EVALUATION)
    if "session.settle_tick_key(key," in evaluation:
        methods += OWING.format(name="settle_tick_key", parameter="key: FlowEvalWindowKey", argument="key", key="key")
        evaluation = one(evaluation, "session.settle_tick_key(key,", "session.settle_tick_key_owing(key,", EVALUATION)
    else:
        evaluation = one(evaluation, "session.settle_window_extension(address.window_id,", "session.settle_window_extension_owing(address.window_id,", EVALUATION)
    writes[f"{tree}/{LATCH}"] = one(latch, ANCHOR, methods + ANCHOR, LATCH)
    writes[f"{tree}/{EVALUATION}"] = evaluation
    writes[f"{tree}/{PREVIEW}"] = one(read(PREVIEW), "session.settle_window_extension(window,", "session.settle_window_extension_owing(window,", PREVIEW)
    writes[f"{tree}/{LAWS}"] = read(LAWS) + LAW
for path, text in writes.items():
    open(path, "w", encoding="utf-8").write(text)
    print("wrote", path)
