from pathlib import Path
import tomllib
root=Path("🌎️hub")
workspace=tomllib.loads((root/"Cargo.toml").read_text())
manifest_path=root/"🏗️bootstrap/🪞️pair-blobs/📨️routes/📦️packages/🦀️rust/Cargo.toml"
manifest=tomllib.loads(manifest_path.read_text())
lock=tomllib.loads((root/"Cargo.lock").read_text())
packages={p["name"]:p for p in lock["package"] if p["name"].startswith("semio-hub-")}
name="semio-hub-pair-blob-routes"
assert manifest["package"]["name"]==name
assert str(manifest_path.parent.relative_to(root)) in workspace["workspace"]["members"]
assert name in workspace["workspace"]["dependencies"]
expected={"axum","semio-hub-ledgers","semio-hub-lag-rebootstrap","semio-hub-state","semio-hub-session-routes","semio-hub-runtime","semio-hub-directory","semio-os-kernel","semio-os-kernel-db","tokio"}
actual={v.get("package",k) if isinstance(v,dict) else k for k,v in manifest["dependencies"].items()}
assert actual==expected,(actual,expected)
assert set(packages[name]["dependencies"])==expected
assert name in packages["semio-hub-routes"]["dependencies"]
routes=(root/"🏗️bootstrap/🛣️routes/🦀️.rs").read_text()
assert "use semio_hub_pair_blob_routes::{get_active_checkpoint_pair, get_document_status, put_blob, get_blob, head_blob};" in routes
source=(root/"🏗️bootstrap/📨️document-routes/🦀️.rs").read_text()
assert "pair_blobs" not in source
assert (root/"🏗️bootstrap/🪞️pair-blobs/📨️routes/🦀️.rs").stat().st_size==10544
print("pair/blob direct handlers, manifest and lock closure verified")
