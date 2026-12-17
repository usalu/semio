from hashlib import sha256
from pathlib import Path
from difflib import unified_diff
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess
import sys

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-mounted-canvas-preparation-composed-dec13"
components={
    "wgpu-sixteen-stage-composed-dec13":"8e2d9d6d9068b50b87dd7623f918588e4e16b8218031208173e6970cf17672f9",
    "wgpu-canvas-prepaint-original-loan-dec13":"a852951ebe5e8a21ead8cada319ab9ebc7a51565e434ebcdfef1527bf8447961",
    "wgpu-canvas-compact-scope-original-turn-dec13":"6f3ed5ceeed39156b12f2a1290556c1562679b24ad56b9eb04add5c7d9c729ff",
    "wgpu-canvas-private-scene-prepare-dec13":"9817010f7157e3e06055cbf86fec1b977f5b3c155a429b836b634055022d6ed7",
    "wgpu-canvas-raster-source-pairs-dec13":"493567f6f019422d5cfb0e54c1497f939e6d63586b2328d59986787039d2458d",
    "wgpu-canvas-payload-reservation-dec13":"79d60b284659ddfa6c27c5d9cf437ffd10f56f68cdf6a6ff2e82aa140b20afc0",
    "wgpu-canvas-compact-painter-binding-dec13":"7c15063b7b481d2a663207fc53153d9d9b65edd3f2b3d37084caebe4dae286e8",
    "wgpu-canvas-typed-layers-dec13":"8fedda60eb1e17e83274c940786c1387940f3054e9df647ac607128310837747",
}
ancestors={
    "wgpu-document-producer-retirement-dec13":"60eb8d41a921b9fa8f11d4de4155df8f710fd396528ef10e24fc3e9d2787eef6",
    "wgpu-canvas-mounted-payload-install-dec13":"22170fe827417473d02a1c37bd797ed2fab37bad449237a3b2090261a2b997a1",
    "wgpu-canvas-immutable-record-sequence-dec13":"1c341408a5d713fe22ea36173d967a63fe3b02f82f308b443b3571db8ccfc3eb",
    "wgpu-group-scopes-dec13":"26fadea7a8b6da76e5bea98c296dcc4a8ddcb45a861b7ad09170a1d88814a5a5",
}
def digest(data):
    return sha256(data).hexdigest()

def verified_zip(stage):
    path=generated/(stage+".zip")
    assert digest(path.read_bytes())==({**ancestors,**components})[stage],stage
    return ZipFile(path)

bases={}
outputs={}
pending={}
merged=[]
for stage in components:
    with verified_zip(stage) as archive:
        assert archive.testzip() is None
        index=json.loads(archive.read("stage.json"))
        pending.update(index.get("pending_dependencies",{}))
        for path,base in index["bases"].items():
            data=archive.read("tree/"+path)
            assert len(path)<=256
            assert digest(data)==index.get("outputs",{}).get(path,digest(data))
            dependency=index.get("dependencies",{}).get(path)
            if dependency:
                with verified_zip(dependency["stage"]) as prior:
                    ancestor=prior.read("tree/"+path)
                assert digest(ancestor)==dependency["sha256"]
            if path in outputs:
                assert bases[path]==base and dependency,path
                if outputs[path]!=ancestor:
                    assert path.endswith("🖱️ui-engine/🦀️.rs") and stage=="wgpu-canvas-typed-layers-dec13"
                    assert outputs[path].startswith(ancestor)
                    assert outputs[path][len(ancestor):].count(b"pub mod canvas_raster_sources;")==1
                    anchor=b"pub mod canvas_record_sequence;\n\n"
                    addition='#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧺️typed-layers/🦀️.rs"]\npub mod canvas_typed_layers;\n\n'.encode()
                    assert ancestor.count(anchor)==outputs[path].count(anchor)==1
                    assert data==ancestor.replace(anchor,anchor+addition,1)
                    data=outputs[path].replace(anchor,anchor+addition,1)
                    merged.append(path)
            bases[path],outputs[path]=base,data

guard=json.loads((ticket/"canvas-layer-projection-subset-guard-dec13.json").read_text())
patch=(ticket/"canvas-layer-projection-subset-dec13.patch").read_bytes()
assert digest(patch)==guard["patch_sha256"]=="8252cdc341df559b6e514933f987c3abd80aa28c60f7d0db4fa830d72a77446e"
wire,=[p for p in guard["bases"] if p.endswith("✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs")]
state,=[p for p in guard["bases"] if p!=wire]
for path in (wire,state):
    assert bases[path]==guard["bases"][path]
    assert digest(outputs[path])==guard["peer_hashes"][path],path
projected=(ticket/"canvas-layer-projection-subset-dec13.rs").read_text()
assert digest(projected.encode())=="bbfb58c2697a0694271abd13faf96f3febc006a2fea8a98b8016009f469e7dfa"
wire_before=outputs[wire].decode()
wire_after=wire_before+"\nmod bounded_layer_projection {\n    use super::*;\n"+projected.split("\n",1)[1]+"\n}\npub use bounded_layer_projection::{CanvasLayerProjection, CanvasLayerProjectionStep};\n"
state_before=outputs[state].decode()
marker="    CanvasGradientStopJson, CanvasImageFieldJson, CanvasLayer, CanvasStrokeJson, CanvasTextFieldJson,\n"
assert state_before.count(marker)==1
state_after=state_before.replace(marker,marker+"    CanvasLayerProjection, CanvasLayerProjectionStep,\n")
reconstructed="".join("".join(unified_diff(before.splitlines(True),after.splitlines(True),fromfile="a/"+path,tofile="b/"+path))
    for path,before,after in [(wire,wire_before,wire_after),(state,state_before,state_after)])
assert reconstructed.encode()==patch
outputs[wire]=wire_after.encode()
outputs[state]=state_after.encode()

assert len(merged)==1

flags=set(sys.argv[1:])
assert flags <= {"--latest-lock", "--with-raster-sequence"}
latest_lock="--latest-lock" in flags
with_raster="--with-raster-sequence" in flags
assert not with_raster or latest_lock
if latest_lock:
    name="wgpu-mounted-canvas-preparation-latest-dec13"
    previous_digest=bases["Cargo.lock"]
    latest_digest="a380f387535bca1befb162f7355b8d1404a6b79c21156b6d6336f52ae5d21ca9"
    lock_capture=generated/"wgpu-mounted-canvas-preparation-composed-dec13-peer.zip"
    with ZipFile(lock_capture) as capture:
        previous=capture.read("peer/"+previous_digest)
        current=capture.read("peer/"+latest_digest)
    assert digest(previous)==previous_digest and digest(current)==latest_digest

    def with_renderer_edges(lock):
        edits=(
            ("semio-renderer-wgpu-ui-engine","semio-framework-pack-json",["semio-framework-value","semio-framework-value-native-owned"]),
            ("semio-renderer-wgpu-scene-canvas2d","semio-framework-job",["semio-framework-value"]),
        )
        for package,dependency,added in edits:
            prefix=f'[[package]]\nname = "{package}"\n'.encode()
            head,tail=lock.split(prefix)
            record,rest=tail.split(b"[[package]]",1)
            anchor=f' "{dependency}",\n'.encode()
            lines=[f' "{edge}",\n'.encode() for edge in added]
            assert record.count(anchor)==1 and all(line not in record for line in lines)
            lock=head+prefix+record.replace(anchor,anchor+b"".join(lines),1)+b"[[package]]"+rest
        return lock

    assert with_renderer_edges(previous)==outputs["Cargo.lock"]
    outputs["Cargo.lock"]=with_renderer_edges(current)
    bases["Cargo.lock"]=latest_digest

if with_raster:
    name="wgpu-mounted-canvas-raster-sequence-composed-dec13"
    stage="wgpu-canvas-raster-sequence-dec13"
    components[stage]="b4ac556fc0296d0b9b21beeeebd23b45537c722929c9fb3390b239ffa0981444"
    with verified_zip(stage) as archive:
        assert archive.testzip() is None
        index=json.loads(archive.read("stage.json"))
        assert index["requires"]["raster_pairs"]==components["wgpu-canvas-raster-source-pairs-dec13"]
        reuse="wgpu-canvas-reuse-record-parser-dec13"
        with verified_zip("wgpu-sixteen-stage-composed-dec13") as composed:
            reuse_digest=json.loads(composed.read("stage.json"))["components"][reuse]
        assert index["requires"]["record_parser_reuse"]==reuse_digest
        ancestors[reuse]=reuse_digest
        with verified_zip(reuse) as parser:
            parser_index=json.loads(parser.read("stage.json"))
            for path,base in parser_index["bases"].items():
                assert bases[path]==base and outputs[path]==parser.read("tree/"+path),path
        for path,base in index["bases"].items():
            data=archive.read("tree/"+path)
            assert len(path.encode("utf-16-le"))//2<=256
            dependency=index["dependencies"].get(path)
            if dependency:
                assert bases[path]==base and path.endswith("🖱️ui-engine/🦀️.rs")
                with verified_zip(dependency["stage"]) as prior:
                    ancestor=prior.read("tree/"+path)
                assert digest(ancestor)==dependency["sha256"]
                assert data.startswith(ancestor)
                addition=data[len(ancestor):]
                assert addition.count(b"#[path = ")==2
                assert addition.count(b"mod canvas_raster_source_")==2
                assert addition not in outputs[path]
                data=outputs[path]+addition
                merged.append(path)
            else:
                assert base is None and path not in outputs
            bases[path],outputs[path]=base,data

rust=[data.decode() for path,data in outputs.items() if path.endswith(".rs")]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(rust))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
    input=parsed,text=True,check=True)
manifest=dict(version=1,id=name,lane="agent",title="Compose Mounted Canvas Preparation",
    bases=bases,components=components,ancestors=ancestors,outputs={p:digest(data) for p,data in outputs.items()},
    merged=merged,projection_patch=digest(patch),pending_dependencies=pending,
    required=["mounted producer adoption and original source-lane ownership",*["adopt sorted raster sources before painting" if with_raster else "sort and retain raster sources before painting"],
              "native scoped raster worker schedule","linked WGPU and mounted product verification"])
entries={"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),
        **{"tree/"+p:data for p,data in outputs.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as archive:
    for p,data in sorted(entries.items()):
        archive.writestr(ZipInfo(p),data,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None
    assert all(archive.read(p)==d for p,d in entries.items())
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(json.dumps(dict(sha256=digest(destination.read_bytes()),paths=len(bases),parsed_rust=len(rust),merged=len(merged))))
