"""🧮️ The retained history decoder names the work one step may take, so the ladder's batch can ask it. Repairs a tree that
already holds `decode-batch`. `--root <tree>`, `--check`; files are replaced atomically."""
import os, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
modules = root / "🧰️framework/🛍️products/💻️os/🔨️modules"
history = modules / "📡️spr/📜️history/🦀️.rs"
ladder = modules / "🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
ANCHOR = "    /// 🩺️ One bounded line naming the decoder's frontier"
METHOD = """    /// 🧮️ The most work one decoder step may perform under `grant`.
    pub fn work_demand(grant: RetainedCloneGrant) -> u64 { RetainedHistorySourceDecode::work_demand(grant) }

"""
texts = {path: path.read_text() for path in (history, ladder)}
if "pub fn work_demand(grant: RetainedCloneGrant)" in texts[history]:
    print("applied already")
    raise SystemExit
assert texts[history].count(ANCHOR) == 1, ("history", texts[history].count(ANCHOR))
texts[history] = texts[history].replace(ANCHOR, METHOD + ANCHOR)
old = "protocol::RetainedHistorySourceDecode::work_demand(next)"
assert texts[ladder].count(old) == 1, ("ladder", texts[ladder].count(old))
texts[ladder] = texts[ladder].replace(old, "protocol::RetainedHistoryDecode::work_demand(next)")
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    temporary = path.with_name(path.name + ".work-demand")
    temporary.write_text(text)
    os.replace(temporary, path)
print("applied")
