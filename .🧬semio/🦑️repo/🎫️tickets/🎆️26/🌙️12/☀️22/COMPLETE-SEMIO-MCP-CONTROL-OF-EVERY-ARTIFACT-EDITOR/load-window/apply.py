"""🪟️ Adds the host's load window to the store's text io. Needs head-v2, sparse-window and window-guest. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
text_io = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text"
library = text_io / "🦀️.rs"
text = library.read_text()
if "mod load_window" in text:
    print("applied already")
    raise SystemExit
anchor = "pub use head::{adopt_history_head,"
assert text.count(anchor) == 1, ("anchor", text.count(anchor))
text = text.replace(anchor, '#[path = "🪟️load-window/🦀️.rs"]\nmod load_window;\npub use load_window::load_window;\n' + anchor)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
(text_io / "🪟️load-window").mkdir(exist_ok=True)
(text_io / "🪟️load-window/🦀️.rs").write_text((pathlib.Path(__file__).parent / "load_window.rs").read_text())
library.write_text(text)
print("applied")
