"""✏️ Stage sparse path edits using the same coordinate rules as committed movement."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"sparse-frame-source-peer-dec13.zip"
with ZipFile(source) as archive:
    manifest=json.loads(archive.read("manifest.json"))
    heads=dict(manifest["entries"])
    heads.update((row["path"],row) for row in sorted(manifest["matches"],key=lambda row:row["hlc"]))
    path,=(path for path in heads if path.endswith("/🧮️geometry/✏️editing/🦀️.rs"))
    base=heads[path]["sha256"]
    raw=archive.read("peer/"+base)
assert sha256(raw).hexdigest()==base
live=Path(path).read_bytes()
assert sha256(live).hexdigest()==manifest["live"][path]
body=raw.decode()
start=body.index("fn translate_owned_path_points(")
end=body.index("    for target in points {",start)
assert 'let mut masks=vec![0_u8;source.len()];' in body[start:end]
replacement='''fn path_point_masks(
    source: &[PathSegment],
    points: &[PathPointRef],
    delta: [f64; 2],
) -> Result<std::collections::BTreeMap<usize, u8>, &'static str> {
    if points.is_empty() { return Err("Select at least one path point"); }
    if !delta.iter().all(|value| value.is_finite()) { return Err("Invalid translation"); }
    let mut masks = std::collections::BTreeMap::new();
    for target in points {
        let segment = source.get(target.index).ok_or("Missing path node")?;
        let bit = match (segment, target.point) {
            (PathSegment::Close, _) => return Err("Select a path point"),
            (_, PathPoint::Anchor) => 1,
            (PathSegment::Quad { .. } | PathSegment::Cubic { .. }, PathPoint::Control1) => 2,
            (PathSegment::Cubic { .. }, PathPoint::Control2) => 4,
            _ => return Err("This node has no selected handle"),
        };
        let attached = match (segment, target.point) {
            (PathSegment::Quad { .. }, PathPoint::Anchor) => 2,
            (PathSegment::Cubic { .. }, PathPoint::Anchor) => 4,
            _ => 0,
        };
        *masks.entry(target.index).or_default() |= bit | attached;
        if target.point == PathPoint::Anchor
            && matches!(source.get(target.index + 1), Some(PathSegment::Quad { .. } | PathSegment::Cubic { .. }))
        {
            *masks.entry(target.index + 1).or_default() |= 2;
        }
    }
    Ok(masks)
}

fn shift_path_segment(segment: &mut PathSegment, mask: u8, delta: [f64; 2]) {
    let shift = |point: &mut [f64; 2], bit: u8| {
        if mask & bit != 0 { point[0] += delta[0]; point[1] += delta[1]; }
    };
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Arc { to, .. } => shift(to, 1),
        PathSegment::Quad { to, ctrl } => { shift(to, 1); shift(ctrl, 2); }
        PathSegment::Cubic { to, ctrl1, ctrl2 } => { shift(to, 1); shift(ctrl1, 2); shift(ctrl2, 4); }
        PathSegment::Close => {}
    }
}

fn translate_owned_path_points(
    mut source: Vec<PathSegment>, points: &[PathPointRef], delta: [f64; 2],
) -> Result<Vec<PathSegment>, &'static str> {
    for (index, mask) in path_point_masks(&source, points, delta)? {
        shift_path_segment(&mut source[index], mask, delta);
    }
    if !source.iter().all(semio_s_artifact_draw_drawing_model::valid_path_segment) {
        return Err("The edit exceeds finite coordinates");
    }
    Ok(source)
}

fn world_path_delta(matrix: [f64; 6], delta: [f64; 2]) -> Result<[f64; 2], &'static str> {
    let basis = super::inverse([matrix[0], matrix[1], matrix[2], matrix[3], 0.0, 0.0])
        .ok_or("Cannot move points through a singular transform")?;
    if !matrix.iter().chain(delta.iter()).all(|value| value.is_finite()) {
        return Err("Cannot move points by a nonfinite displacement");
    }
    Ok([basis[0] * delta[0] + basis[2] * delta[1], basis[1] * delta[0] + basis[3] * delta[1]])
}

fn validate_editable_path(source: &[PathSegment]) -> Result<(), &'static str> {
    let mut inside = false;
    let mut malformed = false;
    for segment in source {
        if !semio_s_artifact_draw_drawing_model::valid_path_segment(segment) {
            return Err("Invalid path geometry");
        }
        match segment {
            PathSegment::Move { .. } => inside = true,
            PathSegment::Close if inside => inside = false,
            _ => malformed |= !inside,
        }
    }
    if malformed { return Err("A contour must start with a move"); }
    Ok(())
}

/// 🌍️ Translate selected coordinates in document axes without applying the affine origin.
pub fn translate_world_path_points<'a>(
    source: impl IntoIterator<Item = &'a PathSegment>, points: &[PathPointRef],
    matrix: [f64; 6], delta: [f64; 2],
) -> Result<Vec<PathSegment>, &'static str> {
    let delta = world_path_delta(matrix, delta)?;
    let source: Vec<PathSegment> = source.into_iter().cloned().collect();
    validate_editable_path(&source)?;
    translate_owned_path_points(source, points, delta)
}

/// 📍️ Translate the same selected points and return only affected authored segment ordinals.
pub fn translate_world_path_segment_edits(
    source: &[PathSegment], points: &[PathPointRef], matrix: [f64; 6], delta: [f64; 2],
) -> Result<Vec<(usize, PathSegment)>, &'static str> {
    let delta = world_path_delta(matrix, delta)?;
    validate_editable_path(source)?;
    path_point_masks(source, points, delta)?.into_iter().map(|(index, mask)| {
        let mut segment = source[index].clone();
        shift_path_segment(&mut segment, mask, delta);
        if !semio_s_artifact_draw_drawing_model::valid_path_segment(&segment) {
            return Err("The edit exceeds finite coordinates");
        }
        Ok((index, segment))
    }).collect()
}
'''
end=body.index("\n}",body.index("pub fn translate_world_path_points",start))+3
assert 'contours(&source)?;' in body[start:end]
staged=body[:start]+replacement+body[end:]
stage={"id":"draw-sparse-path-edits-dec13","title":"Translate Draw Path Points Into Sparse Segment Edits","bases":{path:base},"deletes":[]}
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    archive.writestr(ZipInfo("stage.json"),json.dumps(stage,ensure_ascii=False),compress_type=ZIP_DEFLATED)
    archive.writestr(ZipInfo("tree/"+path),staged,compress_type=ZIP_DEFLATED)
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"geometry":sha256(staged.encode()).hexdigest(),"base":base}))
