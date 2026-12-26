"""🩹️ Test helpers that damage a saved log, behind the `testing` feature of the history crate (on with `protocol-laws` of spr), and the
history window names spr re-exports. Needs `sparse-window`. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
spr = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr"
history = spr / "📜️history/🦀️.rs"
manifest = spr / "📜️history/📦️packages/🦀️rust/Cargo.toml"
library = spr / "🦀️.rs"
package = spr / "📦️packages/🦀️rust/Cargo.toml"
texts = {path: path.read_text() for path in (history, manifest, library, package)}
if "mod damage" in texts[history]:
    print("applied already")
    raise SystemExit

def replace(path, old, new):
    assert texts[path].count(old) == 1, (path.parent.name, old[:60], texts[path].count(old))
    texts[path] = texts[path].replace(old, new)

replace(history, '#[path="🪟️window/🦀️.rs"]\n', '#[cfg(feature = "testing")]\n#[path="🩹️damage/🦀️.rs"]\npub mod damage;\n#[path="🪟️window/🦀️.rs"]\n')
replace(manifest, 'default = ["deflate"]\n', 'default = ["deflate"]\ntesting = []\n')
replace(library, "compacted_history, history_head,", "compacted_history, history_window, history_window_edits, history_window_tail, HistoryWindow, HistoryWindowError, history_head,")
replace(library, "//#region 🔖️Reexports\n", '//#region 🔖️Reexports\n#[cfg(feature = "protocol-laws")]\npub use crate::history::damage as history_damage;\n')
replace(package, 'protocol-laws = ["semio-os-pack/record-codec-laws", "dep:semio-framework-async"]', 'protocol-laws = ["semio-os-pack/record-codec-laws", "dep:semio-framework-async", "semio-os-history/testing"]')
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
(spr / "📜️history/🩹️damage").mkdir(exist_ok=True)
(spr / "📜️history/🩹️damage/🦀️.rs").write_text((pathlib.Path(__file__).parent / "damage.rs").read_text())
for path, text in texts.items():
    path.write_text(text)
print("applied")
