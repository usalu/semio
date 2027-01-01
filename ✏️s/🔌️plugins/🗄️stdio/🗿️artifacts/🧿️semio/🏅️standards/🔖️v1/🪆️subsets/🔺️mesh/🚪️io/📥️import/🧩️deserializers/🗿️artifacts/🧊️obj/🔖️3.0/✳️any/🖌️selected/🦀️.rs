//! 🖌️ Explicit selected OBJ resource graphs and material-aware mesh scenes.

use std::collections::{BTreeMap, BTreeSet};
use semio_framework_geometry::{Point, triangulation::triangulate};
use semio_framework_hash::Sha256;
use semio_s_artifact_stdio_obj::standards::v3_0::subsets::any::io::decode_obj;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba, SemioUv};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTexture, SemioTopology};

/// 📄️ A selected literal path and its already bounded bytes.
pub struct ObjSelectedFile<'a> { pub path: &'a str, pub bytes: &'a [u8] }
/// 🏷️ The selected source's role in the original graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjSourceRole { Obj, Mtl, Texture }
/// 📎️ Exact original source bytes with their portable path and content digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjSource { pub path: String, pub role: ObjSourceRole, pub sha256: [u8; 32], pub bytes: Vec<u8> }
/// 🎬️ Material-aware converted mesh and its exact original source roster.
pub struct ObjSelectedScene { pub mesh: SemioMeshSnapshot, pub sources: Vec<ObjSource>, pub emissive: BTreeMap<String, [f32; 3]> }

#[derive(Default)]
struct Material { color: [f32; 3], alpha: f32, texture: Option<String>, emissive: Option<[f32; 3]>, seen: BTreeSet<String> }
impl Material { fn new() -> Self { Self { color: [1.0; 3], alpha: 1.0, ..Default::default() } } }

fn path(value: &str) -> Result<(), String> {
    if value.is_empty() || value.encode_utf16().count() > 256 || !unicode_normalization::is_nfc(value) || value.starts_with('/') || value.chars().any(|c| c.is_control() || "\\:*?\"<>|".contains(c)) { return Err("malformed:path".into()); }
    for part in value.split('/') {
        let stem = part.split('.').next().unwrap_or_default().to_ascii_lowercase();
        let reserved = matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && matches!(stem.as_bytes()[3], b'1'..=b'9'));
        if part.is_empty() || part == "." || part == ".." || (part.ends_with('.') || part.ends_with(' ')) || reserved { return Err("malformed:path".into()); }
    }
    Ok(())
}
fn relative(base: &str, reference: &str) -> Result<String, String> {
    path(reference)?;
    let prefix = base.rsplit_once('/').map_or("", |(head, _)| head);
    let name = if prefix.is_empty() { reference.to_owned() } else { format!("{prefix}/{reference}") };
    path(&name)?;
    Ok(name)
}
fn tick(control: &mut impl FnMut(usize, usize) -> bool, done: usize, total: usize) -> Result<(), String> {
    if control(done.min(total), total) { Ok(()) } else { Err("cancelled".into()) }
}
fn statements(bytes: &[u8], control: &mut impl FnMut(usize, usize) -> bool, base: usize, total: usize) -> Result<Vec<(String, String)>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "malformed:utf8")?.strip_prefix('\u{feff}').unwrap_or(std::str::from_utf8(bytes).map_err(|_| "malformed:utf8")?);
    if text.contains('\0') { return Err("malformed:nul".into()); }
    let mut held = String::new();
    let mut out = Vec::new();
    let mut read = 0;
    for raw in text.lines() {
        read += raw.len() + 1;
        tick(control, base + read.min(bytes.len()), total)?;
        if let Some(prefix) = raw.strip_suffix('\\') { held.push_str(prefix); held.push(' '); continue; }
        held.push_str(raw);
        let line = held.split('#').next().unwrap_or_default().trim();
        if !line.is_empty() {
            let (keyword, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(key, rest)| (key, rest.trim()));
            out.push((keyword.to_owned(), rest.to_owned()));
        }
        held.clear();
    }
    if !held.trim().is_empty() && !held.trim_start().starts_with('#') { return Err("malformed:continuation".into()); }
    Ok(out)
}
fn scalar(value: &str, minimum: f64, maximum: f64) -> Result<f64, String> {
    let value: f64 = value.parse().map_err(|_| "malformed:number")?;
    if !value.is_finite() || !(minimum..=maximum).contains(&value) { return Err("malformed:number".into()); }
    Ok(value)
}
fn unit(value: &str) -> Result<f32, String> { Ok(scalar(value, 0.0, 1.0)? as f32) }
fn rgb(value: &str) -> Result<[f32; 3], String> {
    let parts: Vec<_> = value.split_whitespace().collect();
    if parts.len() != 3 { return Err("malformed:color".into()); }
    Ok([unit(parts[0])?, unit(parts[1])?, unit(parts[2])?])
}
fn srgb(value: f32) -> f32 { if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) } }

/// 📥️ Validates the selected graph before returning a scene and exact source roster. The callback receives byte progress and may cancel.
pub fn import_obj_selected(files: &[ObjSelectedFile<'_>], maximum_bytes: usize, control: &mut impl FnMut(usize, usize) -> bool) -> Result<ObjSelectedScene, String> {
    if files.is_empty() || files.len() > 64 || maximum_bytes > 8 * 1024 * 1024 { return Err("too-large".into()); }
    let mut total = 0usize;
    let mut selected = BTreeMap::new();
    let mut primary = None;
    for (index, file) in files.iter().enumerate() {
        path(file.path)?;
        total = total.checked_add(file.path.len()).and_then(|n| n.checked_add(file.bytes.len())).ok_or("too-large")?;
        if total > maximum_bytes { return Err("too-large".into()); }
        if selected.insert(file.path, index).is_some() { return Err("malformed:duplicate-path".into()); }
        if file.path.to_ascii_lowercase().ends_with(".obj") && primary.replace(index).is_some() { return Err("malformed:multiple-obj".into()); }
    }
    tick(control, 0, total)?;
    let primary = primary.ok_or("malformed:missing-obj")?;
    let obj = statements(files[primary].bytes, control, 0, total)?;
    let mut lib = None;
    let mut face_materials = Vec::new();
    let mut used_names = BTreeSet::new();
    let mut face_names = Vec::new();
    let mut material = None;
    let mut object = String::new();
    let mut group = String::new();
    let mut normalized = String::new();
    for (key, value) in &obj {
        match key.as_str() {
            "mtllib" => { if value.is_empty() || lib.is_some() { return Err("malformed:mtllib".into()); } lib = Some(relative(files[primary].path, value)?); }
            "usemtl" => { if value.is_empty() { return Err("malformed:usemtl".into()); } used_names.insert(value.clone()); material = Some(value.clone()); }
            "o" => { object.clone_from(value); group.clear(); }
            "g" => group.clone_from(value),
            "l" | "p" => return Err("unsupported:primitive".into()),
            "f" => { face_materials.push(material.clone()); face_names.push(if group.is_empty() || group == "default" || group == "off" { object.clone() } else { group.clone() }); }
            _ => {}
        }
        normalized.push_str(key); if !value.is_empty() { normalized.push(' '); normalized.push_str(value); } normalized.push('\n');
    }
    let snapshot = decode_obj(&normalized)?;
    if snapshot.faces.is_empty() || snapshot.faces.len() != face_materials.len() { return Err("malformed:faces".into()); }
    let mut used = BTreeSet::from([primary]);
    let mut material_map = BTreeMap::<String, Material>::new();
    if let Some(library) = &lib {
        if !library.to_ascii_lowercase().ends_with(".mtl") { return Err("malformed:mtllib".into()); }
        let index = *selected.get(library.as_str()).ok_or("external:mtllib")?;
        used.insert(index);
        let mtl = statements(files[index].bytes, control, files[primary].bytes.len(), total)?;
        let mut current: Option<String> = None;
        for (key, value) in mtl {
            if key == "newmtl" {
                if value.is_empty() || material_map.insert(value.clone(), Material::new()).is_some() { return Err("malformed:material".into()); }
                current = Some(value); continue;
            }
            let mat = current.as_ref().and_then(|name| material_map.get_mut(name)).ok_or("malformed:material")?;
            if !matches!(key.as_str(), "Kd" | "Ka" | "Ks" | "Ke" | "Tf" | "Ns" | "Ni" | "illum" | "d" | "Tr" | "map_Kd") { return Err("unsupported:mtl".into()); }
            let field = if key == "Tr" { "d" } else { key.as_str() };
            if !mat.seen.insert(field.to_owned()) { return Err("malformed:duplicate-property".into()); }
            match key.as_str() {
                "Kd" => mat.color = rgb(&value)?,
                "Ke" => mat.emissive = Some(rgb(&value)?),
                "Ka" | "Ks" | "Tf" => { rgb(&value)?; }
                "Ns" => { scalar(&value, 0.0, 1000.0)?; }
                "Ni" => { scalar(&value, 0.001, 10.0)?; }
                "illum" => {
                    if value.is_empty() || !value.bytes().all(|n| n.is_ascii_digit()) { return Err("malformed:illum".into()); }
                    let trimmed = value.trim_start_matches('0');
                    if trimmed.len() > 2 || trimmed.len() == 2 && trimmed > "10" { return Err("malformed:illum".into()); }
                }
                "d" | "Tr" => { let n = unit(&value)?; mat.alpha = if key == "Tr" { 1.0 - n } else { n }; }
                "map_Kd" => {
                    if value.is_empty() || value.starts_with('-') { return Err("unsupported:map".into()); }
                    let name = relative(library, &value)?;
                    let image = *selected.get(name.as_str()).ok_or("external:image")?;
                    let bytes = files[image].bytes;
                    let lower = name.to_ascii_lowercase();
                    if !(lower.ends_with(".png") && bytes.starts_with(b"\x89PNG\r\n\x1a\n") || (lower.ends_with(".jpg") || lower.ends_with(".jpeg")) && bytes.starts_with(&[255,216,255])) { return Err("malformed:image".into()); }
                    used.insert(image); mat.texture = Some(name);
                }
                _ => unreachable!(),
            }
        }
    }
    for name in &used_names { if !material_map.contains_key(name) { return Err("external:material".into()); } }
    if used.len() != files.len() { return Err("malformed:unreferenced".into()); }
    let mut mesh = SemioMeshSnapshot::default();
    let mut emissive = BTreeMap::new();
    if face_materials.iter().any(Option::is_none) { mesh.materials.push(SemioMaterial { id: String::new(), base_color: SemioRgba { r:0.8, g:0.8, b:0.8, a:1.0 }, metallic:0.0, roughness:1.0, ..Default::default() }); }
    for (name, value) in &material_map {
        if let Some(color) = value.emissive { emissive.insert(name.clone(), color.map(srgb)); }
        mesh.materials.push(SemioMaterial { id: name.clone(), base_color: SemioRgba { r: srgb(value.color[0]), g: srgb(value.color[1]), b: srgb(value.color[2]), a: value.alpha }, metallic: 0.0, roughness: 1.0, base_color_texture: value.texture.clone(), ..Default::default() });
    }
    let role = |index: usize| if index == primary { 0 } else if Some(files[index].path) == lib.as_deref() { 1 } else { 2 };
    let mut ordered: Vec<usize> = (0..files.len()).collect();
    ordered.sort_by(|a, b| role(*a).cmp(&role(*b)).then_with(|| files[*a].path.as_bytes().cmp(files[*b].path.as_bytes())));
    for &index in &ordered {
        let file = &files[index];
        if role(index) == 2 { mesh.textures.push(SemioTexture { id: file.path.to_owned(), mime: if file.path.to_ascii_lowercase().ends_with(".png") { "image/png" } else { "image/jpeg" }.into(), bytes: file.bytes.to_vec() }); }
    }
    let mut output_budget = total;
    let mut mesh_indices = BTreeMap::<String, usize>::new();
    for (index, face) in snapshot.faces.iter().enumerate() {
        tick(control, total, total)?;
        let name = if face_names[index].is_empty() { "mesh-0" } else { &face_names[index] };
        let mesh_index = match mesh_indices.get(name) { Some(i) => *i, None => { let i = mesh.meshes.len(); mesh.meshes.push(SemioMesh { id: name.to_owned(), primitives: Vec::new() }); mesh_indices.insert(name.to_owned(), i); i } };
        let target = &mut mesh.meshes[mesh_index];
        let material_id = Some(face_materials[index].clone().unwrap_or_default());
        if target.primitives.last().is_none_or(|p| p.material_id != material_id) { target.primitives.push(SemioPrimitive { id: format!("primitive-{index}"), topology: SemioTopology::Triangles, material_id, ..Default::default() }); }
        let textured = face_materials[index].as_ref().and_then(|name| material_map.get(name)).is_some_and(|m| m.texture.is_some());
        let primitive = mesh.meshes[mesh_index].primitives.last_mut().unwrap();
        let mut points = Vec::new();
        for vertex in &face.vertices {
            let p = snapshot.vertices.get(vertex.vertex as usize).ok_or("malformed:vertex")?;
            if ![p.x,p.y,p.z].iter().all(|n| n.is_finite() && (*n as f32).is_finite()) { return Err("malformed:vertex".into()); }
            points.push([p.x,p.y,p.z]);
        }
        let triangles = triangulate_face(&points)?;
        output_budget = output_budget.checked_add(triangles.len().checked_mul(3 * 64).ok_or("too-large")?).ok_or("too-large")?;
        if output_budget > maximum_bytes { return Err("too-large".into()); }
        let all_uv = face.vertices.iter().all(|v| v.texcoord.is_some());
        let all_normal = face.vertices.iter().all(|v| v.normal.is_some());
        if textured && !all_uv { return Err("malformed:texture-uv".into()); }
        if face.vertices.iter().any(|v| v.texcoord.is_some()) != all_uv || face.vertices.iter().any(|v| v.normal.is_some()) != all_normal { return Err("malformed:attributes".into()); }
        if !primitive.positions.is_empty() && (primitive.uvs.is_empty() == all_uv || primitive.normals.is_empty() == all_normal) { return Err("malformed:attributes".into()); }
        for triangle in triangles { for vertex in triangle {
            let corner = &face.vertices[vertex]; let p = points[vertex];
            let color = snapshot.vertices[corner.vertex as usize].color;
            let white = SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
            if color.is_some() && primitive.colors.is_empty() { primitive.colors.resize(primitive.positions.len(), white); }
            if !primitive.colors.is_empty() || color.is_some() {
                primitive.colors.push(color.map(|rgb| SemioRgba { r: srgb(rgb[0] as f32), g: srgb(rgb[1] as f32), b: srgb(rgb[2] as f32), a: 1.0 }).unwrap_or(white));
            }
            primitive.positions.push(SemioPoint3 { x: p[0], y: p[1], z: p[2] });
            if let Some(i) = corner.texcoord { let uv = snapshot.texcoords.get(i as usize).ok_or("malformed:uv")?; if !uv.u.is_finite() || !uv.v.is_finite() || !(uv.u as f32).is_finite() || !(uv.v as f32).is_finite() { return Err("malformed:uv".into()); } primitive.uvs.push(SemioUv { u: uv.u, v: if textured { 1.0 - uv.v } else { uv.v } }); }
            if let Some(i) = corner.normal { let n = snapshot.normals.get(i as usize).ok_or("malformed:normal")?; if ![n.x,n.y,n.z].iter().all(|v| v.is_finite()) { return Err("malformed:normal".into()); } let length = (n.x*n.x + n.y*n.y + n.z*n.z).sqrt(); if !length.is_finite() || length == 0.0 { return Err("malformed:normal".into()); } primitive.normals.push(SemioPoint3 { x:n.x/length, y:n.y/length, z:n.z/length }); }
        }}
    }
    let sources = ordered.into_iter().map(|index| { let file = &files[index]; ObjSource { path: file.path.to_owned(), role: match role(index) { 0 => ObjSourceRole::Obj, 1 => ObjSourceRole::Mtl, _ => ObjSourceRole::Texture }, sha256: Sha256::digest(file.bytes), bytes: file.bytes.to_vec() } }).collect();
    Ok(ObjSelectedScene { mesh, sources, emissive })
}

fn triangulate_face(points: &[[f64; 3]]) -> Result<Vec<[usize; 3]>, String> {
    if points.len() < 3 { return Err("malformed:face".into()); }
    if points.len() > 128 { return Err("too-large:face".into()); }
    if points.len() == 3 { return Ok(vec![[0,1,2]]); }
    let mut normal = [0.0; 3];
    for i in 0..points.len() { let a = points[i]; let b = points[(i+1)%points.len()]; normal[0] += (a[1]-b[1])*(a[2]+b[2]); normal[1] += (a[2]-b[2])*(a[0]+b[0]); normal[2] += (a[0]-b[0])*(a[1]+b[1]); }
    let axis = (0..3).max_by(|a,b| normal[*a].abs().total_cmp(&normal[*b].abs())).unwrap();
    let ring: Vec<Point> = points.iter().map(|p| match axis { 0 => Point::new(p[1],p[2]), 1 => Point::new(p[2],p[0]), _ => Point::new(p[0],p[1]) }).collect();
    let result = triangulate(&ring, &[]);
    if result.refusal.is_some() { return Err("malformed:polygon".into()); }
    let reverse = normal[axis] < 0.0;
    Ok(result.triangles.into_iter().map(|[a,b,c]| if reverse { [a as usize,c as usize,b as usize] } else { [a as usize,b as usize,c as usize] }).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
