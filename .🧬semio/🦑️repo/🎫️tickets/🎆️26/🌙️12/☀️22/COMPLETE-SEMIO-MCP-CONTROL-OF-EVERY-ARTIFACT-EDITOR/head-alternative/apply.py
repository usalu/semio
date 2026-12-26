"""📇️ Opening by head validates the history after the head's position, checkpoints and alternatives are in the envelope, so a
document viewed on an alternative opens. `--check`, `--root <tree>`."""
import os, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs"
text = path.read_text()
old = """    validate_durable_history(envelope).await?;
    applied.extend(later.iter().cloned());
    adopt_history_head(envelope, position, applied)?;
"""
new = """    applied.extend(later.iter().cloned());
    adopt_history_head(envelope, position, applied)?;
    validate_durable_history(envelope).await?;
"""
suite = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay"
library = suite / "🦀️.rs"
tests = library.read_text()
include = 'include!("📇️history-head/🦀️.rs");'
law_include = 'include!("📇️head-alternative/🦀️.rs");'
if new in text and law_include in tests:
    print("applied already")
    raise SystemExit
assert new in text or text.count(old) == 1, ("anchor", text.count(old))
assert law_include in tests or tests.count(include) == 1, ("law anchor", tests.count(include))
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
temporary = path.with_name(path.name + ".alternative")
temporary.write_text(text.replace(old, new))
os.replace(temporary, path)
(suite / "📇️head-alternative").mkdir(exist_ok=True)
(suite / "📇️head-alternative/🦀️.rs").write_text((pathlib.Path(__file__).parent / "law.rs").read_text())
if law_include not in tests:
    library.write_text(tests.replace(include, include + "\n" + law_include))
print("applied")
