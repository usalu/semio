"""🪟 Export the app-facing native range transport through the existing plugin facade."""
from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile

out=Path(".cache/drcf")
name="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs"
with zipfile.ZipFile(sys.argv[1]) as archive:
    report=json.loads(archive.read("manifest.json"))
    candidates=[report["entries"][name],*[entry for entry in report["matches"] if entry["path"]==name]]
    latest=max(candidates,key=lambda entry:entry["hlc"])
    assert latest["operation"]=="put"
    assert sha256(Path(name).read_bytes()).hexdigest()==report["live"][name]
    base=latest["sha256"]
    source=archive.read(f"peer/{base}")
    assert sha256(source).hexdigest()==base
body=source.decode()
anchor="/// 🔢️ Cross-crate closure vocabulary"
assert body.count(anchor)==1
body=body.replace(anchor,'''pub use semio_plugin_decl_app::tool_contract::{
    ArtifactPreparedTreeRange,
    ArtifactQueryCompletion,
    ArtifactTreeRangeControl,
    ArtifactTreeRangeControlKind,
};

'''+anchor)
where=out/"tree"/name
where.parent.mkdir(parents=True,exist_ok=True)
with where.open("x") as f:
    f.write(body)
with (out/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-range-plugin-facade",lane="agent",title="Draw Range Plugin Facade",bases={name:base},deletes=[]),f,ensure_ascii=False,indent=2)
