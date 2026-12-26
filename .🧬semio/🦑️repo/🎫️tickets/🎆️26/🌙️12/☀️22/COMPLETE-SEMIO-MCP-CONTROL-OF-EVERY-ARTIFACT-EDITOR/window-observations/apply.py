"""👀️ The window equality law collects every difference of every case (state, revision, rows, redo, checkpoint, alternative,
ledgers, conflicts, history facts, the head each store would write) instead of stopping at the first. After history-facts.
`--check`, `--root <tree>`."""
import pathlib, re, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
law = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🪟️window-load/🦀️.rs"
text = law.read_text()
if "fn written(store: &HeadStore" in text:
    print("applied already")
    raise SystemExit

def replace(old, new, count=1):
    global text
    assert text.count(old) == count, (old[:90], text.count(old))
    text = text.replace(old, new)

start = text.index("    fn assert_alike(name: &str")
end = text.index("\n    }\n", start) + len("\n    }\n")
text = text[:start] + '''    fn written(store: &HeadStore, edits: u64, transitions: u64) -> String {
        use semio_os_store_text_io::text_format::HistoryHeadState;
        let head = store.history_head_state_at(edits, transitions).and_then(|state| HistoryHeadState::decode(&state));
        format!("{:?}", head.map(|head| (head.through, head.revision, head.position, head.snapshot)))
    }

    fn assert_alike(name: &str, when: &str, windowed: &mut HeadStore, whole: &mut HeadStore, omitted: usize) -> Vec<String> {
        let (edits, transitions) = (whole.envelope().vcs.edits.len() as u64, whole.envelope().transitions.len() as u64);
        let rows = |store: &HeadStore| {
            format!(
                "changes={:?} checkpoints={:?} alternatives={:?} conflicts={}",
                store.envelope().vcs.changes.iter().collect::<Vec<_>>(),
                store.envelope().vcs.checkpoints.iter().collect::<Vec<_>>(),
                store.envelope().vcs.alternatives.iter().collect::<Vec<_>>(),
                store.envelope().conflicts.len()
            )
        };
        let observations = [
            ("state", format!("{:?}", windowed.snapshot_ref().n), format!("{:?}", whole.snapshot_ref().n)),
            ("revision", format!("{:?}", windowed.0.content_revision()), format!("{:?}", whole.0.content_revision())),
            ("applied", format!("{:?}", ids(windowed)), format!("{:?}", ids(whole).get(omitted..).unwrap_or_default())),
            ("redo", format!("{:?}", windowed.redo_edit_ids().iter().collect::<Vec<_>>()), format!("{:?}", whole.redo_edit_ids().iter().collect::<Vec<_>>())),
            ("checkpoint", format!("{:?}", windowed.0.current_checkpoint_id()), format!("{:?}", whole.0.current_checkpoint_id())),
            ("alternative", format!("{:?}", windowed.envelope().active_alternative_id), format!("{:?}", whole.envelope().active_alternative_id)),
            ("ledgers", rows(windowed), rows(whole)),
            ("history facts", windowed.history_facts().to_string(), whole.history_facts().to_string()),
            ("written head", written(windowed, edits, transitions), written(whole, edits, transitions)),
        ];
        observations.into_iter().filter(|(_, left, right)| left != right).map(|(what, left, right)| format!("{name} {when}: {what}: window {left}, whole {right}")).collect()
    }
''' + text[end:]
text, calls = re.subn(r"\n(\s+)assert_alike\((name, [^;]*)\);", r"\n\1differences.extend(assert_alike(\2));", text)
assert calls == 4, calls
replace('assert_eq!(windowed.snapshot_ref().n, Some(value + next), "{name}: the next edit");', 'if windowed.snapshot_ref().n != Some(value + next) {\n            differences.push(format!("{name}: the next edit: {:?}", windowed.snapshot_ref().n));\n        }')
replace("async fn run(case: &serde_json::Value, next: i32) -> Result<(), String> {", "async fn run(case: &serde_json::Value, next: i32, differences: &mut Vec<String>) -> Result<(), String> {")
replace("match run(case, next).await {", "let mut differences = Vec::new();\n                let ran = run(case, next, &mut differences).await;\n                for difference in &differences {\n                    eprintln!(\"[window-law] DIFFERS {difference}\");\n                }\n                failures.append(&mut differences);\n                match ran {")
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
law.write_text(text)
print("applied")
