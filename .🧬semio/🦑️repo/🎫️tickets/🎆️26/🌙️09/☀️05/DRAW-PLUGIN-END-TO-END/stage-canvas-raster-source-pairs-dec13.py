from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-raster-source-pairs-dec13"
parent=generated/"wgpu-sixteen-stage-composed-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="8e2d9d6d9068b50b87dd7623f918588e4e16b8218031208173e6970cf17672f9"
with ZipFile(parent) as archive:
    index=json.loads(archive.read("stage.json"))
    root,cursor=[next(p for p in index["bases"] if p.endswith(suffix)) for suffix in (
        "🖱️ui-engine/🦀️.rs","🧮️canvas-layer-records/🦀️.rs")]
    original={p:archive.read("tree/"+p) for p in (root,cursor)}

def replace(text,old,new):
    assert text.count(old)==1,(old,text.count(old))
    return text.replace(old,new,1)

interpreter=Path(cursor).parent.parent
pairs=str(interpreter/"🖼️canvas-raster-sources/🦀️.rs")
assert not Path(pairs).exists()
source=original[cursor].decode().replace("layer objects","records")
source=replace(source,"    LayerArray,\n    SnapshotPage,",
    "    LayerArray,\n    RasterSourceArray,\n    SnapshotPage,")
anchor="#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct CanvasRecordSpan"
source=replace(source,anchor,'''impl CanvasRecordLayout {
    fn has_outer_array(self) -> bool { self != Self::SnapshotPage }
    fn record_open(self) -> u8 { if self == Self::RasterSourceArray { b'[' } else { b'{' } }
}

'''+anchor)
source=source.replace("Phase::Object","Phase::Record")
source=replace(source,"    Object,","    Record,")
source=replace(source,"u8::from(layout == CanvasRecordLayout::LayerArray)","u8::from(layout.has_outer_array())")
source=replace(source,"CanvasRecordLayout::LayerArray => Phase::ArrayOpen,",
    "CanvasRecordLayout::LayerArray | CanvasRecordLayout::RasterSourceArray => Phase::ArrayOpen,")
source=replace(source,"self.layout == CanvasRecordLayout::LayerArray && byte == b']'","self.layout.has_outer_array() && byte == b']'")
source=replace(source,"Phase::ItemOrEnd | Phase::RequiredItem if byte == b'{'","Phase::ItemOrEnd | Phase::RequiredItem if byte == self.layout.record_open()")
source=replace(source,"                self.arrays = 0;","                self.arrays = u128::from(byte == b'[');")
source=replace(source,"CanvasRecordLayout::LayerArray => Phase::ArraySeparator,",
    "CanvasRecordLayout::LayerArray | CanvasRecordLayout::RasterSourceArray => Phase::ArraySeparator,")

root_source=original[root].decode()+'''
#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖼️canvas-raster-sources/🦀️.rs"]
pub mod canvas_raster_sources;
'''
pairs_source="//! 📥 Immutable Canvas asset/source tuples from the retained raster lane.\n"+(ticket/"canvas-raster-source-pair-dec13.rs").read_text()
sources={root:root_source,cursor:source,pairs:pairs_source}
bases={p:index["bases"][p] for p in (root,cursor)}
bases[pairs]=None
stage=dict(version=1,id=name,lane="agent",title="Decode and Transfer Retained Canvas Raster Source Pairs",bases=bases,
    dependencies={p:dict(stage=parent.stem,sha256=sha256(data).hexdigest()) for p,data in original.items()})
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
    **{"tree/"+p:text.encode() for p,text in sources.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as archive:
    for p,data in sorted(entries.items()):
        archive.writestr(ZipInfo(p),data,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(sha256(destination.read_bytes()).hexdigest())
