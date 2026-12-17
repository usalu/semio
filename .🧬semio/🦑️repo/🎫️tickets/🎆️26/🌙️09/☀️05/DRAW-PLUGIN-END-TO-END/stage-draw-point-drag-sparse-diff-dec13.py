"""🩹 Stage one-pass path replacement materialization from sparse Draw edits."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-mounted-static-path-cache-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="d6b9fba114ed910b5ac7d4e587315e611bee624f5de76f0bd30e9251f02e72f1"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}

path,=(path for path in entries if "/📍️drag-path-points/🔺️diff/" in path)
old=entries[path].decode()
before="""                    match translate_world_path_points(&path.segments, &group.points, matrix, [payload.dx, payload.dy]) {
                        Ok(segments) => {
                            applies = true;
                            if !segments.iter().eq(path.segments.iter()) {
                                patched.push((id.to_string_owner(), segments));
                            }
                        }
"""
after="""                    match translate_world_path_segment_edits(&path.segments, &group.points, matrix, [payload.dx, payload.dy]) {
                        Ok(edits) => {
                            applies = true;
                            if edits.iter().any(|(index, segment)| path.segments.get(*index) != Some(segment)) {
                                let mut edits = edits.into_iter().peekable();
                                let segments = path.segments.iter().enumerate().map(move |(index, segment)| {
                                    if edits.peek().is_some_and(|(next, _)| *next == index) {
                                        edits.next().expect("peeked path edit").1
                                    } else {
                                        segment.clone()
                                    }
                                });
                                patched.push((id.to_string_owner(), segments));
                            }
                        }
"""
assert old.count(before)==1 and old.count("::editing::translate_world_path_points;")==1
text=old.replace("::editing::translate_world_path_points;","::editing::translate_world_path_segment_edits;").replace(before,after)
entries[path]=text.encode()
stage=json.loads(entries["stage.json"])
stage["id"]="draw-point-drag-sparse-diff-dec13"
stage["title"]="Materialize Draw Path Replacements Directly From Sparse Edits"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"]),
    "diff":sha256(entries[path]).hexdigest()}))
