from pathlib import Path
import difflib, hashlib, json
T = Path(__file__).parent
p = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs")
old = p.read_text()
fixture = (T / "ifc-bcf-live-owner-fixture.rs").read_text()
anchor = "#[test]\nfn the_house_exports_to_ifc4_without_skipping_anything()"
if old.count(anchor) != 1 or fixture in old: raise ValueError("source anchor drift or fixture already present")
new = old.replace(anchor, fixture + "\n" + anchor)
changes = {p: new}
sha = lambda s: hashlib.sha256(s.encode()).hexdigest()
g = T / "🗑️generated"
g.mkdir(exist_ok=True)
(g / "ifc-bcf-live-owner.patch").write_text("".join(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile="a/" + str(p), tofile="b/" + str(p))))
(g / "ifc-bcf-live-owner-hashes.json").write_text(json.dumps({str(p): {"pre": sha(old), "post": sha(new)}}, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"pre": sha(old), "post": sha(new), "patch": hashlib.sha256((g / "ifc-bcf-live-owner.patch").read_bytes()).hexdigest()}, ensure_ascii=False))
