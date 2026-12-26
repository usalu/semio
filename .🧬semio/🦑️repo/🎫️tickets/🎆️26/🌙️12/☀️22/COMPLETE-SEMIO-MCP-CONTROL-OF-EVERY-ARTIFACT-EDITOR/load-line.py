"""📏️ One permanent gateway line per finished document load: the head in the stored log, what a load can take from it, and the units.
Rerunnable; `--check` only verifies the anchors."""
import pathlib, sys

path = pathlib.Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs")
text = path.read_text()
if "fn load_history_note" in text:
    print("applied already")
    raise SystemExit
edits = [
    ("""        let mut load = store::DocumentArchiveLoadHost::new(carrier);
""", """        let history = load_history_note(&carrier.parent_spr);
        let mut decoding = 0_u64;
        let mut load = store::DocumentArchiveLoadHost::new(carrier);
"""),
    ("""                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Ready) => return archive_load_ready(""", """                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Ready) => {
                    let total = last.map_or(0, |(_, _, total)| total);
                    eprintln!("[semio-os-mcp] load instance={instance} seconds={:.1} polls={polls} {history} units total={total} decoding~{decoding} rest~{}", started.elapsed().as_secs_f64(), total.saturating_sub(decoding));
                    return archive_load_ready("""),
    ("""                    last = Some((status.state, status.completed, status.total));
""", """                    last = Some((status.state, status.completed, status.total));
                    if matches!(status.state, store::DocumentArchiveLoadState::Running) {
                        decoding = status.completed;
                    }
"""),
    ("""#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_progress_note(""", """/// 📇️ What the stored log offers a load: its records, and the head a guest of this build takes by the same rule.
fn load_history_note(spr: &[u8]) -> String {
    let records = semio_framework_async::block_on(store::decode_history(spr, &store::DecodeOptions::default())).ok();
    let (edits, transitions) = records.map_or((0, 0), |history| (history.edits.len(), history.transitions.len()));
    let head = semio_framework_async::block_on(store::os_store::text_format::current_history_head(spr));
    let head = match head {
        Some(head) => format!("head=yes edit={} used=expected later-edits={}", head.edits, edits.saturating_sub(head.edits)),
        None => format!("head=no used=no reason=none-that-applies(absent,stale,followed-by-a-transition,other-fold-or-shape) later-edits={edits}"),
    };
    format!("{head} records edits={edits} transitions={transitions}")
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_progress_note("""),
]
for old, new in edits:
    assert text.count(old) == 1, (old[:70], text.count(old))
    text = text.replace(old, new)
lines = text.split("\n")
start = next(index for index, line in enumerate(lines) if "return archive_load_ready(" in line and line.strip() == "return archive_load_ready(" or "return archive_load_ready(stopped" in line)
assert lines[start].rstrip().endswith("self.settle_instance_cancellation(instance, fault)),"), lines[start]
lines[start] = lines[start].rstrip()[:-1] + ";\n                }"
text = "\n".join(lines)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
path.write_text(text)
print("applied")
