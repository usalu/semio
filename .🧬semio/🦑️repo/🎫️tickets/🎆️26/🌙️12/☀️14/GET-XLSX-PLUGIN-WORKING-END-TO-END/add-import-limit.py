"""📏️ Declares the per-action import extent the dispatcher asks every app for: trait defaults and the editor bridge. Usage: add-import-limit.py <root>"""
import os, sys

base = os.path.join(sys.argv[1], "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration")
doc = "    /// 📏️ The most bytes one staged file import of `action` may reassemble; an app raises or lowers it per action.\n"
default = "{\n        semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES\n    }\n"
edits = [
    ("🧩️app/🎛️artifact-app-trait/🦀️.rs", "    /// 📋️ The `MediaType` this app copies fragments as and accepts pastes of by default", doc + "    fn import_maximum_bytes(_action: &str) -> usize " + default),
    ("🪟️surface/✏️artifact-editor-trait/🦀️.rs", "    fn clipboard_media_type() -> Option<MediaType> {", doc + "    fn import_maximum_bytes(_action: &str) -> usize " + default),
    ("🪟️surface/🖊️editor-app/🦀️.rs", "    async fn clipboard_media_type() -> Option<MediaType> {", "    fn import_maximum_bytes(action: &str) -> usize {\n        E::import_maximum_bytes(action)\n    }\n"),
]
for path, anchor, text in edits:
    target = os.path.join(base, path)
    with open(target, encoding="utf-8") as handle:
        source = handle.read()
    if "fn import_maximum_bytes" in source:
        print("present", path)
        continue
    if source.count(anchor) != 1:
        sys.exit(f"anchor {source.count(anchor)}x in {path}")
    os.chmod(target, 0o644)
    temporary = target + ".new"
    with open(temporary, "w", encoding="utf-8") as handle:
        handle.write(source.replace(anchor, text + anchor))
    os.replace(temporary, target)
    print("added", path)
