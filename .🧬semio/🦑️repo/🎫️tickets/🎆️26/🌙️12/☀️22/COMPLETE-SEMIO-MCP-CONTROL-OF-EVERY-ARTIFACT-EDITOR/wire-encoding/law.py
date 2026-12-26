"""🧪️ Installs the graph member law of the operation wire into the graph member crate of a tree: law.py <tree>. A second run writes
nothing. The law needs no dev-dependency, so `cargo test -p` runs it from any workspace that knows the crate."""
import pathlib, sys

artifact = pathlib.Path(sys.argv[1]) / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio"
here = pathlib.Path(__file__).parent
unit = artifact / "🧪️tests/🔬️unit/🦀️.rs"
text = unit.read_text()
start = text.find("\n/// 🔌️ A graph member's wire encodes what it receives")
if start >= 0:
    unit.write_text(text[:start].rstrip("\n") + "\n")
    (artifact / "🧪️tests/🧫️fixtures/graph-member-supersede/🔣️.json").unlink()
    (artifact / "🧪️tests/🧫️fixtures/graph-member-supersede").rmdir()
member = artifact / "🏅️standards/🔖️v1/🪆️subsets/🕸️graph/👥️member"
for path, source in ((member / "🧪️tests/🧫️fixtures/graph-member-supersede/🔣️.json", "graph-law.json"), (member / "🧪️tests/🔬️unit/🦀️.rs", "member-law.rs")):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text((here / source).read_text())
library = member / "🦀️.rs"
text = library.read_text()
if "mod tests;" not in text:
    library.write_text(text.rstrip("\n") + '\n\n#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n')
print("installed", max(len(str(path.resolve())) for path in (member / "🧪️tests").rglob("*")))
