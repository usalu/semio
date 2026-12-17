from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-fifteen-stage-composed-dec13"
components={
    "wgpu-twelve-stage-composed-dec13":"d309c6a9c9b72b4486274a651600863646cd6e05f9898e734f39708b2c39813e",
    "wgpu-canvas-mounted-payload-install-dec13":"22170fe827417473d02a1c37bd797ed2fab37bad449237a3b2090261a2b997a1",
    "wgpu-canvas-immutable-record-sequence-dec13":"1c341408a5d713fe22ea36173d967a63fe3b02f82f308b443b3571db8ccfc3eb",
    "wgpu-canvas-reuse-record-parser-dec13":"e4f3b226616692b05a632f724a234f1ef23b3542f4d92b834c650da945ccccf1",
}
with_document_retirement=sys.argv[1:]==["--with-document-retirement"]
assert not sys.argv[1:] or with_document_retirement
count="Fifteen"
if with_document_retirement:
    name="wgpu-sixteen-stage-composed-dec13"
    count="Sixteen"
    components["wgpu-document-producer-retirement-dec13"]="60eb8d41a921b9fa8f11d4de4155df8f710fd396528ef10e24fc3e9d2787eef6"

bases={}
outputs={}
owners={}
overlap=0
for component,digest in components.items():
    path=generated/(component+".zip")
    assert sha256(path.read_bytes()).hexdigest()==digest
    with ZipFile(path) as stage:
        assert stage.testzip() is None
        index=json.loads(stage.read("stage.json"))
        for path,base in index["bases"].items():
            data=stage.read("tree/"+path)
            if path in outputs:
                overlap+=1
                assert base==bases[path]
                assert index["dependencies"][path]==dict(stage=owners[path],sha256=sha256(outputs[path]).hexdigest())
            bases[path],outputs[path],owners[path]=base,data,component

assert len(bases)==94 and overlap==7+4*int(with_document_retirement)
def source(suffix):
    match,=[data.decode() for path,data in outputs.items() if path.endswith(suffix)]
    return match

assert "install_mounted_canvas_payload" in source("scene-interaction/🦀️.rs")
assert "pub fn install_from" in source("🎁️frame-output/🦀️.rs")
assert "pub mod canvas_record_sequence;" in source("🖱️ui-engine/🦀️.rs")
assert "fn restart_completed(" in source("🧮️parser-and-grammar-cursor/🦀️.rs")
assert "grammar.restart(span, effect)" in source("📚️canvas-record-sequence/🦀️.rs")

rust=[data.decode() for path,data in outputs.items() if path.endswith(".rs")]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(rust))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
    input=parsed,text=True,check=True)
manifest=dict(version=1,id=name,lane="agent",title=f"Compose {count} Guarded WGPU Stages",bases=bases,components=components,
    outputs={p:sha256(data).hexdigest() for p,data in outputs.items()},
    required=["mounted producer and its original turn or cancellation path","complete typed Canvas extraction","scoped raster storage providers","linked renderer validation"])
entries={"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),
         **{"tree/"+p:data for p,data in outputs.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as archive:
    for path,data in sorted(entries.items()):
        archive.writestr(ZipInfo(path),data,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None
    assert all(archive.read(path)==data for path,data in entries.items())
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(json.dumps(dict(sha256=sha256(destination.read_bytes()).hexdigest(),paths=len(bases),parsed_rust=len(rust),overlap=overlap)))
