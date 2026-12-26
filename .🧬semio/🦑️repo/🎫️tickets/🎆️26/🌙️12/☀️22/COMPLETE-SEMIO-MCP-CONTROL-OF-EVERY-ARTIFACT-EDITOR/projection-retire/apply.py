"""🧹️ Projecting a history over an envelope that already holds its change, checkpoint and alternative ledgers retires them first:
a replayed open and the check-in replay project twice and dropped full ledgers (panic at history-ledger Drop) for any history
with a checkpoint. Writes the law too (`--law-only` writes the law alone). `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
suite = store / "🧪️tests/🧪️supersede-replay"
folder, library = suite / "🧹️projection-twice", suite / "🦀️.rs"
path = store / "🚪️io/📝️text/🗒️text-files-parsed-document-and-ops-log/🦀️.rs"
here = pathlib.Path(__file__).parent
writes = {folder / "🦀️.rs": (here / "law.rs").read_text(), folder / "🔣️.json": (here / "law.json").read_text()}
include, anchor = 'include!("🧹️projection-twice/🦀️.rs");', 'include!("📇️history-head/🦀️.rs");'
text = library.read_text()
if include not in text:
    assert text.count(anchor) == 1, "the suite has no history-head laws"
    writes[library] = text.replace(anchor, anchor + "\n" + include)
text = path.read_text()
old = "    envelope.vcs.changes = ArtifactHistoryLedger::try_from_preflighted(changes)"
retire = "".join(f"    while envelope.vcs.{name}.pop().is_some() {{}}\n" for name in ("changes", "checkpoints", "alternatives"))
if "--law-only" not in sys.argv and retire not in text:
    assert text.count(old) == 1, text.count(old)
    writes[path] = text.replace(old, retire + old)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
folder.mkdir(exist_ok=True)
for target, content in writes.items():
    target.write_text(content)
print("applied")
