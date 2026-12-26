"""🚫️ A store loaded from a window refuses every read that would answer from its window alone: the `files` part (it printed a
truncated history) and any past state. Part of the guest half, so that the gateway can open by window later without new plugins.
`--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs"
text = path.read_text()
refusal = "if self.stores.store.history_windowed() => return Err(store::VcsError::HistoryWindowed.into_fault()),\n"
if f'"files" {refusal}' in text:
    print("applied already")
    raise SystemExit
for anchor, guard in (('            "files" => {\n', f'            "files" {refusal}'), ("                Some(at) => {\n                    if let Some(checkpoint_id)", f"                Some(_) {refusal}")):
    assert text.count(anchor) == 1, (anchor[:60], text.count(anchor))
    text = text.replace(anchor, guard + anchor)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
path.write_text(text)
print("applied")
