"""🔗️ The first edit of an applied chain follows `applied_seed`, not the genesis: the initializer's commit and five other places
still began a windowed chain at the identity digest, so an edit written after the window's start got another revision.
After chain-seed. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
EDITS = [
    ("🏗️initialization/🏃️runtime/📣️metadata/🦀️.rs", "let initial=self.revision.identity_digest;", "let initial=if redo{self.revision.identity_digest}else{self.revision.applied_seed};"),
    ("🏗️initialization/🏃️runtime/📥️lifted/🏪️store/🦀️.rs", "        let identity_digest = self.revision.identity_digest;\n        Self::push_revision_record(&mut self.revision.applied, identity_digest,", "        let applied_seed = self.revision.applied_seed;\n        Self::push_revision_record(&mut self.revision.applied, applied_seed,"),
    ("⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs", "revision_accumulator.applied.last().map_or(revision_accumulator.identity_digest,", "revision_accumulator.applied.last().map_or(revision_accumulator.applied_seed,"),
    ("⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs", "let previous = store.cursor.revision_accumulator.applied.last().map_or(store.cursor.revision_accumulator.identity_digest,", "let previous = store.cursor.revision_accumulator.applied.last().map_or(store.cursor.revision_accumulator.applied_seed,"),
    ("⚙️engine/🧳️bundle/🦀️.rs", "let previous = store.cursor.revision_accumulator.applied.last().map_or(store.cursor.revision_accumulator.identity_digest,", "let previous = store.cursor.revision_accumulator.applied.last().map_or(store.cursor.revision_accumulator.applied_seed,"),
    ("⚙️engine/🧳️bundle/📚️metadata/🦀️.rs", "revision.applied.last().map_or(revision.identity_digest,", "revision.applied.last().map_or(revision.applied_seed,"),
    ("📒️ledger/🏁️publication/📚️metadata/🦀️.rs", "revision.applied.last().map_or(revision.identity_digest,", "revision.applied.last().map_or(revision.applied_seed,"),
]
texts = {}
for relative, old, new in EDITS:
    path = store / relative
    text = texts.get(path, path.read_text())
    if new in text:
        continue
    assert text.count(old) >= 1, (relative, old[:90])
    texts[path] = text.replace(old, new)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied to", len(texts), "files")
