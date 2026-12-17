from hashlib import sha256
import json
from pathlib import Path
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-immutable-record-sequence-dec13"
parent=generated/"wgpu-twelve-stage-composed-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="d309c6a9c9b72b4486274a651600863646cd6e05f9898e734f39708b2c39813e"
with ZipFile(parent) as z:
    index=json.loads(z.read("stage.json"))
    root,manifest,cur=[next(p for p in index["bases"] if p.endswith(suffix)) for suffix in (
        "🖱️ui-engine/🦀️.rs", "🖱️ui-engine/📦️packages/🦀️rust/Cargo.toml", "🧮️canvas-layer-records/🦀️.rs")]
    paths=[root,manifest,"Cargo.lock"]
    original={p:z.read("tree/"+p) for p in paths}

def replace(text, old, new):
    assert text.count(old)==1, (old,text.count(old))
    return text.replace(old,new,1)

interpreter=Path(cur).parent.parent
grammar=str(interpreter/"🧮️canvas-record-grammar/🦀️.rs")
sequence=str(interpreter/"📚️canvas-record-sequence/🦀️.rs")
assert not Path(grammar).exists() and not Path(sequence).exists()
root_content=original[root].decode()
before='pub mod canvas_layer_records;'
after=before+'''
#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧮️canvas-record-grammar/🦀️.rs"]
mod canvas_record_grammar;
#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📚️canvas-record-sequence/🦀️.rs"]
pub mod canvas_record_sequence;'''
root_content=replace(root_content,before,after)
package=original[manifest].decode()
edge="semio-framework-value-native-owned"
package=replace(package,"semio-framework-value = { workspace = true }",
    "semio-framework-value = { workspace = true }\n"+edge+" = { workspace = true }")
lock=original["Cargo.lock"].decode()
section='[[package]]\nname = "semio-renderer-wgpu-ui-engine"\n'
head, tail=lock.split(section)
record, rest=tail.split("[[package]]",1)
record=replace(record,' "semio-framework-value",\n',' "semio-framework-value",\n "'+edge+'",\n')
lock=head+section+record+"[[package]]"+rest
locked=tomllib.loads(lock)["package"]
assert edge in next(p for p in locked if p["name"]=="semio-renderer-wgpu-ui-engine")["dependencies"]
assert sum(p["name"]==edge for p in locked)==1

bridge=(ticket/"canvas-borrowed-record-grammar-dec13.rs").read_bytes()
assert sha256(bridge).hexdigest()=="c10f481a54a517f34fd108ec247acf9cd8a0c0ccd2e2a1dae86349320f074685"
bridge=replace(bridge.decode(),"crate::canvas_record_cursor::","crate::canvas_layer_records::")
anchor="    pub fn parser_position"
bridge=replace(bridge,anchor,'''    pub fn retains_value(&self) -> bool { self.value.is_some() }
    pub fn retains_error(&self) -> bool { self.error.is_some() }

'''+anchor)
stream=replace((ticket/"canvas-record-sequence-dec13.rs").read_text(),
    "crate::canvas_record_cursor::","crate::canvas_layer_records::")
sources={root:root_content,manifest:package,"Cargo.lock":lock,grammar:bridge,sequence:stream}
bases={p:index["bases"][p] for p in paths}
bases.update({grammar:None,sequence:None})
stage=dict(version=1,id=name,lane="agent",title="Decode an Immutable Canvas Record Sequence",bases=bases,
    dependencies={p:dict(stage=parent.stem,sha256=sha256(original[p]).hexdigest()) for p in paths})
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
         **{"tree/"+p:data.encode() for p,data in sources.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as z:
    for key,value in sorted(entries.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as z:
    assert z.testzip() is None
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(sha256(destination.read_bytes()).hexdigest())
