"""🪟️ Adds the history window (sparse load input, fetch, save, the two errors) and its law to the history crate. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
history = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history"
library, laws = history / "🦀️.rs", history / "🧪️tests/🔬️unit/🦀️.rs"
here = pathlib.Path(__file__).parent
text, tests = library.read_text(), laws.read_text()
if "mod history_window" in text:
    print("applied already")
    raise SystemExit
mount = '#[path="🛬️decode/🗂️file/📚️frames/🦀️.rs"]\n'
include = 'include!("➕️history-tail/🦀️.rs");'
assert text.count(mount) == 1 and tests.count(include) == 1, ("anchors", text.count(mount), tests.count(include))
text = text.replace(mount, '#[path="🪟️window/🦀️.rs"]\nmod history_window;\npub use history_window::{history_window,history_window_edits,history_window_tail,HistoryWindow,HistoryWindowError};\n' + mount)
tests = tests.replace(include, include + '\ninclude!("🪟️window/🦀️.rs");')
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for target, source in ((history / "🪟️window/🦀️.rs", "window.rs"), (history / "🧪️tests/🔬️unit/🪟️window/🦀️.rs", "law.rs")):
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text((here / source).read_text())
library.write_text(text)
laws.write_text(tests)
print("applied")
