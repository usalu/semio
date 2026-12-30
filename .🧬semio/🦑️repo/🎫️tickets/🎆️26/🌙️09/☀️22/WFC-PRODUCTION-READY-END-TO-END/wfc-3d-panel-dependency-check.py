from pathlib import Path
import sys,tomllib
root=Path(sys.argv[1] if len(sys.argv)>1 else ".")
r=root/"✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
p=r/"📦️packages/🦀️rust/Cargo.toml"; m=tomllib.loads(p.read_text())
k="semio-s-artifact-wfc-3d-artifact-panel"
assert m["package"]["name"]=="semio-s-artifact-wfc-3d-wfc3d"
assert k in m["dependencies"],"compiled editor mirror requires its normal panel dependency"
dep=m["dependencies"][k]; q=(p.parent/dep["path"])/"Cargo.toml"
v=tomllib.loads(q.read_text());assert v["package"]["name"]==k
assert (q.parent/v["lib"]["path"]).is_file()
assert "semio-s-artifact-wfc-3d-wfc3d" not in v.get("dependencies",{})
mirror=(p.parent/"🪞️mirror/🦀️.rs").read_text();assert "pub use semio_s_artifact_wfc_3d_artifact_panel as artifact;" in mirror
print("normal mirror import resolves to the actual panel package; panel has no direct editor dependency")
