from pathlib import Path
import runpy, difflib, hashlib, json
T = Path(__file__).parent
G = T / "🗑️generated"
release = G / "ifc-bcf-ordinary-release.patch"
expected = json.loads((G / "ifc-bcf-ordinary-release-manifest.json").read_text())
sha_bytes = lambda b: hashlib.sha256(b).hexdigest()
raw = release.read_bytes()
if sha_bytes(raw) != expected["patchSha256"]: raise ValueError("ordinary patch digest drift")
marker = b"diff --git a/"
position = raw.rfind(marker)
if position < 0 or b"GIT binary patch" not in raw[position:]: raise ValueError("missing guarded binary delta")
binary = raw[position:]
env = runpy.run_path(str(T / "ifc-bcf-controlled-stage.py"))
changes, r = env["changes"], env["r"]
if (G / "ifc-bcf-controlled-draft.patch").read_bytes() != raw[:position]: raise ValueError("ordinary source patch drift")
p = r / "🧪️tests/🔭️schema4/🦀️.rs"
fixture = (T / "ifc-bcf-candidate-owner-fixture.rs").read_text()
anchor = "#[test]\nfn the_house_exports_to_ifc4_without_skipping_anything()"
if changes[p].count(anchor) != 1 or fixture in changes[p]: raise ValueError("fixture anchor drift")
changes[p] = changes[p].replace(anchor, fixture + "\n" + anchor)
hashes, patch = {}, []
for path, after in changes.items():
    before = path.read_text()
    hashes[str(path)] = {"pre": sha_bytes(before.encode()), "post": sha_bytes(after.encode())}
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile="a/" + str(path), tofile="b/" + str(path)))
combined = "".join(patch).encode() + binary
(G / "ifc-bcf-candidate-owner.patch").write_bytes(combined)
(G / "ifc-bcf-candidate-owner-hashes.json").write_text(json.dumps(hashes, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"sourceFiles": len(changes), "patchSha256": sha_bytes(combined), "fixturePre": hashes[str(p)]["pre"], "fixturePost": hashes[str(p)]["post"], "binaryPre": expected["fixture"]["preSha256"], "binaryPredicted": expected["fixture"]["predictedSha256"]}, ensure_ascii=False))
