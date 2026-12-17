"""↩️ Stage sparse change detection for inverse node edits over persisted geometry."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-point-drag-performance-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="d8b80f47a8fce06a98fd46640b3f9a1e432f1c196ec874758c41396e03528ee1"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}

def replace(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)

geometry,=(path for path in entries if "/🧮️geometry/✏️editing/" in path)
old=entries[geometry].decode()
primitive="""    fn path_len(&self) -> usize { self.len() }
    fn path_segment(&self, index: usize) -> Option<&PathSegment> { self.get(index) }
"""
text=old
for target in ("[PathSegment]","Vec<PathSegment>","std::borrow::Cow<'_, [PathSegment]>"):
    start=f"impl PathGeometrySource for {target} {{\n"
    text=replace(text,start+primitive,start+primitive+"    fn path_segments(&self) -> impl Iterator<Item = &PathSegment> { self.iter() }\n")
start="impl<const N: usize> PathGeometrySource for semio_framework_value_persistent::list::PagedList<PathSegment, N> {\n"
text=replace(text,start+primitive,start+primitive+"    fn path_segments(&self) -> impl Iterator<Item = &PathSegment> { self.iter() }\n")
start=text.index("fn path_point_masks(")
head,helpers=text[:start],text[start:]
helpers=replace(helpers,"    source: &[PathSegment],\n","    source: &(impl PathGeometrySource + ?Sized),\n")
helpers=replace(helpers,"source.get(target.index)", "source.path_segment(target.index)")
helpers=replace(helpers,"source.get(target.index + 1)", "source.path_segment(target.index + 1)")
helpers=replace(helpers,"fn validate_editable_path(source: &[PathSegment])", "fn validate_editable_path(source: &(impl PathGeometrySource + ?Sized))")
helpers=replace(helpers,"    for segment in source {","    for segment in source.path_segments() {")
helpers=replace(helpers,"    source: &[PathSegment], points: &[PathPointRef], matrix:", "    source: &(impl PathGeometrySource + ?Sized), points: &[PathPointRef], matrix:")
helpers=replace(helpers,"let mut segment = source[index].clone();","let mut segment = source.path_segment(index).ok_or(\"Missing path node\")?.clone();")
entries[geometry]=(head+helpers).encode()

inverse,=(path for path in entries if "/📍️drag-path-points/↩️inverse/" in path)
text=entries[inverse].decode()
text=replace(text,"translate_world_path_points;","translate_world_path_segment_edits;")
text=replace(text,"let Ok(segments) = translate_world_path_points(","let Ok(segments) = translate_world_path_segment_edits(")
text=replace(text,"if !segments.iter().eq(path.segments.iter()) {","if segments.iter().any(|(index, segment)| path.segments.get(*index) != Some(segment)) {")
entries[inverse]=text.encode()

stage=json.loads(entries["stage.json"])
stage["id"]="draw-point-drag-sparse-inverse-dec13"
stage["title"]="Reuse Path Pages for Sparse Node Drag Undo Detection"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"]),
    "geometry":sha256(entries[geometry]).hexdigest(),"inverse":sha256(entries[inverse]).hexdigest()}))
