from pathlib import Path
import difflib
ticket=Path(__file__).parent
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host")
entry=base/"🦀️.rs"
source=entry.read_text()
anchor='#[path = "📮️requests/🦀️.rs"]\npub mod requests;\n'
assert source.count(anchor)==1
modified=source.replace(anchor,anchor+'#[path = "🔐️registry-seal.rs"]\nmod registry_seal;\n')
new=base/"🔐️registry-seal.rs"
assert not new.exists()
def patch(path, before, after):
 return "".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
out=patch(entry,source,modified)+patch(new,"",(ticket/"cold-registry-funded.rs").read_text())
(ticket/"cold-registry-funded.DRAFT.patch").write_text(out)
print("Private funded seal draft staged; not connected or safe to apply.")
