//! 🗽️ Natural OBJ snapshot codecs shared by editor admission and composition.

#[path = "🧱️mtl/🦀️.rs"]
mod mtl;
pub use mtl::{face_materials, parse_mtl, write_mtl, ObjMaterial, ObjMaterialLibrary, ObjTextureMap};

//#region 🔖️Codec
//#region 🔖️IndexResolution
use crate::schema::snapshot::{ObjFace, ObjFaceVertex, ObjGroup, ObjNormal, ObjObject, ObjSmoothingRange, ObjTexCoord, ObjUnknownStatement, ObjUsemtlRange, ObjVertex};
use crate::schema::snapshot::ObjSnapshot;
use crate::STDIO_OBJ_DOCUMENT_SCHEMA;
use std::collections::HashMap;

/// 🔢 Resolves a raw OBJ index (1-based positive, or negative = relative to the
/// current end of the list at parse time) against `current_len` — the OBJ spec's
/// own negative-index rule.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn resolve_index(current_len: usize, raw: i64) -> Result<u32, String> {
    if raw > 0 {
        Ok((raw - 1) as u32)
    } else if raw < 0 {
        let idx = current_len as i64 + raw;
        if idx < 0 {
            return Err(format!("negative index {raw} out of range (list has {current_len} entries)"));
        }
        Ok(idx as u32)
    } else {
        Err("obj index 0 is not valid (indices are 1-based)".into())
    }
}

/// 🧩 Parses one `f` face-vertex token (`v`, `v/vt`, `v//vn`, `v/vt/vn`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_face_vertex(token: &str, vertex_count: usize, texcoord_count: usize, normal_count: usize) -> Result<ObjFaceVertex, String> {
    let mut parts = token.split('/');
    let v_raw: i64 = parts.next().ok_or("empty face token")?.parse().map_err(|e| format!("face vertex index: {e}"))?;
    let vertex = resolve_index(vertex_count, v_raw)?;
    let vt_raw = parts.next().unwrap_or("");
    let texcoord = if vt_raw.is_empty() { None } else { Some(resolve_index(texcoord_count, vt_raw.parse().map_err(|e| format!("face texcoord index: {e}"))?)?) };
    let vn_raw = parts.next().unwrap_or("");
    let normal = if vn_raw.is_empty() { None } else { Some(resolve_index(normal_count, vn_raw.parse().map_err(|e| format!("face normal index: {e}"))?)?) };
    Ok(ObjFaceVertex { vertex, texcoord, normal })
}
//#endregion 🔖️IndexResolution

//#region 🔖️Decode
/// 📥 Parses a real Wavefront OBJ text body: `v`/`vt`/`vn` (incl. optional `w`), `f` (v, v/vt,
/// v//vn, v/vt/vn, negative-relative indices, n-gons), `o`/`g` (multi-name)/`usemtl`/`mtllib`/`s`,
/// with every comment and unrecognized statement retained in `unknown_statements`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_obj(text: &str) -> Result<ObjSnapshot, String> {
    let mut vertices = Vec::new();
    let mut texcoords = Vec::new();
    let mut normals = Vec::new();
    let mut faces: Vec<ObjFace> = Vec::new();
    let mut groups: Vec<ObjGroup> = Vec::new();
    let mut group_index: HashMap<String, usize> = HashMap::new();
    let mut objects: Vec<ObjObject> = Vec::new();
    let mut object_index: HashMap<String, usize> = HashMap::new();
    let mut mtllib: Option<String> = None;
    let mut usemtl: Vec<ObjUsemtlRange> = Vec::new();
    let mut smoothing_groups: Vec<ObjSmoothingRange> = Vec::new();
    let mut unknown_statements: Vec<ObjUnknownStatement> = Vec::new();

    let mut cur_active_groups: Vec<String> = Vec::new();
    let mut cur_active_object: Option<String> = None;
    let mut cur_material: Option<String> = None;
    let mut cur_smoothing: Option<u32> = None;
    let mut have_smoothing = false;

    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (line_index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            unknown_statements.push(ObjUnknownStatement { line_index: line_index as u64, raw: line.to_string() });
            continue;
        }
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let mut parts = line.split('#').next().unwrap_or_default().split_whitespace().skip(1);
                let x: f64 = parts.next().ok_or("v x")?.parse().map_err(|e| format!("{e}"))?;
                let y: f64 = parts.next().ok_or("v y")?.parse().map_err(|e| format!("{e}"))?;
                let z: f64 = parts.next().ok_or("v z")?.parse().map_err(|e| format!("{e}"))?;
                let rest = parts.take_while(|part| !part.starts_with('#')).take(4).map(str::parse::<f64>).collect::<Result<Vec<_>, _>>().map_err(|e| format!("{e}"))?;
                let (w, color) = match rest.as_slice() {
                    [] => (None, None),
                    [w] => (Some(*w), None),
                    [r, g, b] if [r, g, b].iter().all(|v| v.is_finite() && (0.0..=1.0).contains(*v)) => (None, Some([*r, *g, *b])),
                    _ => return Err("v needs xyz, xyzw, or xyz and RGB in [0,1]".into()),
                };
                vertices.push(ObjVertex { x, y, z, w, color });
            }
            Some("vt") => {
                let u: f64 = parts.next().ok_or("vt u")?.parse().map_err(|e| format!("{e}"))?;
                let v: f64 = parts.next().unwrap_or("0").parse().map_err(|e| format!("{e}"))?;
                let w = parts.next().map(str::parse::<f64>).transpose().map_err(|e| format!("{e}"))?;
                texcoords.push(ObjTexCoord { u, v, w });
            }
            Some("vn") => {
                let x: f64 = parts.next().ok_or("vn x")?.parse().map_err(|e| format!("{e}"))?;
                let y: f64 = parts.next().ok_or("vn y")?.parse().map_err(|e| format!("{e}"))?;
                let z: f64 = parts.next().ok_or("vn z")?.parse().map_err(|e| format!("{e}"))?;
                normals.push(ObjNormal { x, y, z });
            }
            Some("f") => {
                let mut face_vertices = Vec::new();
                for token in parts {
                    face_vertices.push(parse_face_vertex(token, vertices.len(), texcoords.len(), normals.len())?);
                }
                if face_vertices.len() < 3 {
                    return Err(format!("face has fewer than 3 vertices: {line}"));
                }
                let face_index = faces.len() as u64;
                faces.push(ObjFace { vertices: face_vertices });
                for name in &cur_active_groups {
                    let gi = if let Some(&gi) = group_index.get(name) {
                        gi
                    } else {
                        groups.push(ObjGroup { name: name.clone(), faces: Vec::new() });
                        let gi = groups.len() - 1;
                        group_index.insert(name.clone(), gi);
                        gi
                    };
                    groups[gi].faces.push(face_index);
                }
                if let Some(name) = &cur_active_object {
                    let oi = if let Some(&oi) = object_index.get(name) {
                        oi
                    } else {
                        objects.push(ObjObject { name: name.clone(), faces: Vec::new() });
                        let oi = objects.len() - 1;
                        object_index.insert(name.clone(), oi);
                        oi
                    };
                    objects[oi].faces.push(face_index);
                }
            }
            Some("o") => {
                cur_active_object = parts.next().map(|s| s.to_string());
            }
            Some("g") => {
                cur_active_groups = parts.map(|s| s.to_string()).collect();
            }
            Some("usemtl") => {
                let name = parts.next().map(|s| s.to_string());
                if name != cur_material {
                    if let Some(m) = &name {
                        usemtl.push(ObjUsemtlRange { face_index_from: faces.len() as u64, material: m.clone() });
                    }
                    cur_material = name;
                }
            }
            Some("mtllib") => {
                let rest: Vec<&str> = parts.collect();
                if !rest.is_empty() {
                    mtllib = Some(rest.join(" "));
                }
            }
            Some("s") => {
                let next = match parts.next() {
                    Some("off") | None => None,
                    Some(v) => v.parse::<u32>().ok(),
                };
                if !have_smoothing || next != cur_smoothing {
                    smoothing_groups.push(ObjSmoothingRange { face_index_from: faces.len() as u64, group: next });
                    cur_smoothing = next;
                    have_smoothing = true;
                }
            }
            _ => {
                unknown_statements.push(ObjUnknownStatement { line_index: line_index as u64, raw: line.to_string() });
            }
        }
    }

    Ok(ObjSnapshot { schema: STDIO_OBJ_DOCUMENT_SCHEMA.into(), vertices, texcoords, normals, faces, groups, objects, mtllib, usemtl, smoothing_groups, unknown_statements })
}
//#endregion 🔖️Decode

//#region 🔖️Encode
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn write_face_vertex<W: std::fmt::Write>(out: &mut W, fv: &ObjFaceVertex) -> std::fmt::Result {
    let vertex = fv.vertex.checked_add(1).ok_or(std::fmt::Error)?;
    let texcoord = fv.texcoord.map(|value| value.checked_add(1).ok_or(std::fmt::Error)).transpose()?;
    let normal = fv.normal.map(|value| value.checked_add(1).ok_or(std::fmt::Error)).transpose()?;
    match (texcoord, normal) {
        (Some(vt), Some(vn)) => write!(out, "{}/{}/{}", vertex, vt, vn),
        (Some(vt), None) => write!(out, "{}/{}", vertex, vt),
        (None, Some(vn)) => write!(out, "{}//{}", vertex, vn),
        (None, None) => write!(out, "{}", vertex),
    }
}

/// 🧩️ One bounded canonical record used by a retained triangle exporter.
pub enum ObjRecord<'a> {
    Vertex(&'a ObjVertex),
    TexCoord(&'a ObjTexCoord),
    Normal(&'a ObjNormal),
    Object(&'a str),
    Triangle(&'a [ObjFaceVertex; 3]),
}

fn write_obj_vertex<W: std::fmt::Write>(out: &mut W, v: &ObjVertex) -> std::fmt::Result {
    if v.color.is_some_and(|color| color.iter().any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))) { return Err(std::fmt::Error); }
    match (v.w, v.color) { (None, Some([r, g, b])) => writeln!(out, "v {} {} {} {} {} {}", v.x, v.y, v.z, r, g, b), (Some(w), None) => writeln!(out, "v {} {} {} {}", v.x, v.y, v.z, w), (None, None) => writeln!(out, "v {} {} {}", v.x, v.y, v.z), (Some(_), Some(_)) => Err(std::fmt::Error) }
}
fn write_obj_texcoord<W: std::fmt::Write>(out: &mut W, v: &ObjTexCoord) -> std::fmt::Result {
    match v.w { Some(w) => writeln!(out, "vt {} {} {}", v.u, v.v, w), None => writeln!(out, "vt {} {}", v.u, v.v) }
}
fn write_obj_normal<W: std::fmt::Write>(out: &mut W, v: &ObjNormal) -> std::fmt::Result { writeln!(out, "vn {} {} {}", v.x, v.y, v.z) }
fn format_obj_record<W: std::fmt::Write>(out: &mut W, record: &ObjRecord<'_>) -> std::fmt::Result {
    match record {
        ObjRecord::Vertex(v) => write_obj_vertex(out, v),
        ObjRecord::TexCoord(v) => write_obj_texcoord(out, v),
        ObjRecord::Normal(v) => write_obj_normal(out, v),
        ObjRecord::Object(name) => writeln!(out, "o {}", name),
        ObjRecord::Triangle(vertices) => {
            out.write_char('f')?;
            for vertex in vertices.iter() { out.write_char(' ')?; write_face_vertex(out, vertex)?; }
            out.write_char('\n')
        }
    }
}
struct ObjCount(usize);
impl std::fmt::Write for ObjCount {
    fn write_str(&mut self, text: &str) -> std::fmt::Result { self.0 = self.0.checked_add(text.len()).ok_or(std::fmt::Error)?; Ok(()) }
}
struct ObjSlice<'a> { bytes: &'a mut [u8], offset: usize }
impl std::fmt::Write for ObjSlice<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.offset.checked_add(text.len()).ok_or(std::fmt::Error)?;
        let destination = self.bytes.get_mut(self.offset..end).ok_or(std::fmt::Error)?;
        destination.copy_from_slice(text.as_bytes()); self.offset = end; Ok(())
    }
}
/// 📏️ Measures the exact canonical spelling without allocating.
pub fn obj_record_size(record: &ObjRecord<'_>) -> Option<usize> { let mut out = ObjCount(0); format_obj_record(&mut out, record).ok()?; Some(out.0) }
/// 📤️ Writes one complete record only when the original buffer is large enough.
pub fn write_obj_record(record: &ObjRecord<'_>, output: &mut [u8]) -> Option<usize> {
    let size = obj_record_size(record)?; if output.len() < size { return None; }
    let mut out = ObjSlice { bytes: output, offset: 0 }; format_obj_record(&mut out, record).ok()?; Some(out.offset)
}

/// 📏️ Accumulates a fixed record count and exact output bytes before sink admission.
pub struct ObjRecordMeasure { expected:usize, seen:usize, bytes:usize }
semio_framework_value::artifact_retire_leaf!(ObjRecordMeasure);
impl ObjRecordMeasure {
    /// 🌱️ Starts a fixed-count measurement without allocation.
    pub fn new(expected:usize)->Self{Self{expected,seen:0,bytes:0}}
    /// ✅️ Reports whether all records have been measured.
    pub fn ready(&self)->bool{self.seen==self.expected}
    /// 📦️ Returns the exact byte count only after the full source has been measured.
    pub fn output_bytes(&self)->Option<usize>{self.ready().then_some(self.bytes)}
    /// 📐️ Quotes one bounded record measurement.
    pub fn demand(&self,record:&ObjRecord<'_>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        let record_demand=ObjRecordWriter::new().demand(record)?;
        let copy_bytes=record_demand.copy_bytes.checked_add(2*std::mem::size_of::<Self>()).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ measurement demand overflow"))?;
        Ok(semio_framework_value::RetirementDemand{copy_bytes,depth:1,..Default::default()})
    }
    /// ▶️ Measures one original record only after its full grant is available.
    pub fn step(&mut self,record:&ObjRecord<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        let demand=self.demand(record)?;let grant=effect.grant();
        if self.ready() || grant.maximum_items==0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand) || !effect.performed(1)?{return Ok(Default::default())}
        let bytes=obj_record_size(record).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ record size overflow"))?;
        self.bytes=self.bytes.checked_add(bytes).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ document size overflow"))?;self.seen+=1;
        Ok(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
}

const OBJ_RECORD_BYTES:usize=2048;
const OBJ_RECORD_PAGE_BYTES:usize=16;
/// 🪡️ Retains one canonical record and appends it to the same original UTF-8 sink in bounded pages.
pub struct ObjRecordStream { bytes:[u8;OBJ_RECORD_BYTES], length:usize, offset:usize, sink:Option<(usize,usize,usize)>, cancelled:bool }
semio_framework_value::artifact_retire_leaf!(ObjRecordStream);
impl ObjRecordStream {
    /// 🌱️ Starts an empty fixed-storage record stream.
    pub fn new()->Self{Self{bytes:[0;OBJ_RECORD_BYTES],length:0,offset:0,sink:None,cancelled:false}}
    /// ✅️ Reports whether the current retained record is fully emitted.
    pub fn record_complete(&self)->bool{self.offset==self.length}
    /// 📏️ Quotes the fixed source copy for one new record.
    pub fn start_demand(&self,record:&ObjRecord<'_>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        let source=ObjRecordWriter::new().demand(record)?;let size=obj_record_size(record).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ record size overflow"))?;
        if size>OBJ_RECORD_BYTES{return Err(semio_framework_value::ValueError::invariant("OBJ record exceeds fixed storage"))}
        Ok(semio_framework_value::RetirementDemand{copy_bytes:source.copy_bytes.checked_add(4*std::mem::size_of::<usize>()).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ stream start demand overflow"))?,depth:1,..Default::default()})
    }
    /// 📥️ Captures one complete record without changing the sink.
    pub fn start(&mut self,record:&ObjRecord<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        if self.cancelled || !self.record_complete(){return Err(semio_framework_value::ValueError::invariant("OBJ stream cannot accept a record"))}
        let demand=self.start_demand(record)?;let grant=effect.grant();if grant.maximum_items==0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand) || !effect.performed(1)?{return Ok(Default::default())}
        self.length=write_obj_record(record,&mut self.bytes).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ fixed record could not be written"))?;self.offset=0;
        Ok(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
    fn sink_identity(&self,sink:&semio_framework_value::RetainedUtf8Buffer)->Result<(usize,usize,usize),semio_framework_value::ValueError>{
        let text=sink.original().ok_or_else(||semio_framework_value::ValueError::invariant("OBJ original output is not reserved"))?;let current=(text.as_ptr() as usize,sink.capacity(),sink.len());
        if self.sink.is_some_and(|held|held!=current){return Err(semio_framework_value::ValueError::invariant("OBJ original output changed"))}Ok(current)
    }
    /// 📐️ Quotes the next UTF-8 page and retained cursor update.
    pub fn emit_demand(&self,sink:&semio_framework_value::RetainedUtf8Buffer)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        self.sink_identity(sink)?;if self.cancelled || self.record_complete(){return Ok(Default::default())}
        let text=std::str::from_utf8(&self.bytes[..self.length]).map_err(|_|semio_framework_value::ValueError::invariant("OBJ record is not UTF8"))?;let mut demand=sink.append_demand(text,self.offset)?;
        demand.copy_bytes=demand.copy_bytes.checked_add(2*std::mem::size_of::<usize>()).ok_or_else(||semio_framework_value::ValueError::invariant("OBJ page demand overflow"))?;Ok(demand)
    }
    /// 📤️ Appends at most one fixed-size page to the same retained sink.
    pub fn emit(&mut self,sink:&mut semio_framework_value::RetainedUtf8Buffer,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        if self.cancelled || self.record_complete(){return Ok(Default::default())}let identity=self.sink_identity(sink)?;let demand=self.emit_demand(sink)?;let grant=effect.grant();
        if grant.maximum_items==0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand) || !effect.performed(1)?{return Ok(Default::default())}
        let text=std::str::from_utf8(&self.bytes[..self.length]).map_err(|_|semio_framework_value::ValueError::invariant("OBJ record is not UTF8"))?;let extra=2*std::mem::size_of::<usize>();let first=text[self.offset..].chars().next().map_or(0,char::len_utf8);let fixed=demand.copy_bytes-extra-first;
        let limited=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:(grant.maximum_copy_bytes-extra).min(fixed+OBJ_RECORD_PAGE_BYTES),..grant};
        let append=sink.append(text,self.offset,limited)?;self.offset=append.end_byte;self.sink=Some((identity.0,identity.1,sink.len()));let mut progress=append.progress;progress.copied_bytes+=extra;Ok(progress)
    }
    /// 📏️ Quotes a cancellation that leaves the output untouched.
    pub fn cancel_demand(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<bool>(),depth:1,..Default::default()}}
    /// 🛑️ Cancels only after admission.
    pub fn cancel(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        let demand=self.cancel_demand();let grant=effect.grant();if self.cancelled || grant.maximum_items==0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand) || !effect.performed(1)?{return Ok(Default::default())}self.cancelled=true;Ok(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
}

/// 🧵️ A single fixed OBJ record remains pending until its original turn is funded.
pub struct ObjRecordWriter { terminal: bool }
semio_framework_value::artifact_retire_leaf!(ObjRecordWriter);
impl ObjRecordWriter {
    /// 🌱️ Creates an empty record turn.
    pub fn new() -> Self { Self { terminal: false } }
    /// ✅️ Reports completion or cancellation.
    pub fn is_terminal(&self) -> bool { self.terminal }
    /// 📏️ Quotes the exact output and retained cursor bytes.
    pub fn demand(&self, record: &ObjRecord<'_>) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if matches!(record, ObjRecord::Object(name) if name.len() > 256) { return Err(semio_framework_value::ValueError::invariant("OBJ object name exceeds fixed record bound")); }
        let bytes = obj_record_size(record).ok_or_else(|| semio_framework_value::ValueError::invariant("OBJ record size overflow"))?;
        let copy_bytes = bytes.checked_add(2 * std::mem::size_of::<Self>()).ok_or_else(|| semio_framework_value::ValueError::invariant("OBJ record demand overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, depth:1, ..Default::default() })
    }
    /// ▶️ Emits one whole canonical record only after its original grant admits it.
    pub fn step(&mut self, record: &ObjRecord<'_>, output: &mut [u8], effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.demand(record)?; let grant = effect.grant();
        if self.terminal || output.len() < obj_record_size(record).unwrap() || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        write_obj_record(record, output).ok_or_else(|| semio_framework_value::ValueError::invariant("OBJ admitted record could not be written"))?; self.terminal = true;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items:1, copied_bytes:demand.copy_bytes, ..Default::default() })
    }
    /// 📐️ Quotes cancellation without touching the output.
    pub fn cancel_demand(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes:2 * std::mem::size_of::<Self>(), depth:1, ..Default::default() } }
    /// 🛑️ Cancels only after admission.
    pub fn cancel(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.cancel_demand(); let grant = effect.grant();
        if self.terminal || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        self.terminal = true; Ok(semio_framework_value::RetainedCloneProgress { copied_items:1, copied_bytes:demand.copy_bytes, ..Default::default() })
    }
}

/// 📤 Writes a real Wavefront OBJ 3.0 text body per this module's documented normal form.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_obj(snap: &ObjSnapshot) -> Result<String, String> {
    if snap.vertices.iter().any(|vertex| vertex.color.is_some() && vertex.w.is_some() || vertex.color.is_some_and(|color| color.iter().any(|value| !value.is_finite() || !(0.0..=1.0).contains(value)))) {
        return Err("OBJ vertex color requires finite RGB in [0,1] and no weight".into());
    }
    let mut out = String::new();
    if let Some(lib) = &snap.mtllib {
        out.push_str(&format!("mtllib {lib}\n"));
    }
    for v in &snap.vertices { write_obj_vertex(&mut out, v).expect("writing to String cannot fail"); }
    for vt in &snap.texcoords { write_obj_texcoord(&mut out, vt).expect("writing to String cannot fail"); }
    for vn in &snap.normals { write_obj_normal(&mut out, vn).expect("writing to String cannot fail"); }

    let mut owners: HashMap<u64, &str> = HashMap::new();
    for object in &snap.objects {
        for &face in &object.faces {
            owners.entry(face).or_insert(object.name.as_str());
        }
    }
    let object_at = |i: usize| -> Option<&str> { owners.get(&(i as u64)).copied() };
    let groups_at = |i: usize| -> Vec<&str> { snap.groups.iter().filter(|g| g.faces.contains(&(i as u64))).map(|g| g.name.as_str()).collect() };
    let material_at = |i: usize| -> Option<&str> { snap.usemtl.iter().rev().find(|r| r.face_index_from <= i as u64).map(|r| r.material.as_str()) };
    let smoothing_at = |i: usize| -> Option<Option<u32>> { snap.smoothing_groups.iter().rev().find(|r| r.face_index_from <= i as u64).map(|r| r.group) };

    let mut prev_object: Option<&str> = None;
    let mut prev_groups: Vec<&str> = Vec::new();
    let mut prev_material: Option<&str> = None;
    let mut prev_smoothing_emitted = false;
    let mut prev_smoothing: Option<u32> = None;
    let mut started = false;

    for (i, face) in snap.faces.iter().enumerate() {
        let object = object_at(i);
        if !started || object != prev_object {
            match object {
                Some(name) => out.push_str(&format!("o {name}\n")),
                None => {
                    if prev_object.is_some() {
                        out.push_str("o\n");
                    }
                }
            }
            prev_object = object;
        }
        let groups = groups_at(i);
        if !started || groups != prev_groups {
            if groups.is_empty() {
                if !prev_groups.is_empty() {
                    out.push_str("g\n");
                }
            } else {
                out.push_str(&format!("g {}\n", groups.join(" ")));
            }
            prev_groups = groups;
        }
        let material = material_at(i);
        if !started || material != prev_material {
            if let Some(m) = material {
                out.push_str(&format!("usemtl {m}\n"));
            }
            prev_material = material;
        }
        if let Some(s) = smoothing_at(i) {
            if !prev_smoothing_emitted || s != prev_smoothing {
                match s {
                    Some(n) => out.push_str(&format!("s {n}\n")),
                    None => out.push_str("s off\n"),
                }
                prev_smoothing = s;
                prev_smoothing_emitted = true;
            }
        }
        started = true;

        out.push('f');
        for fv in &face.vertices {
            out.push(' ');
            write_face_vertex(&mut out, fv).expect("writing to String cannot fail");
        }
        out.push('\n');
    }

    for u in &snap.unknown_statements {
        out.push_str(&u.raw);
        out.push('\n');
    }
    Ok(out)
}
//#endregion 🔖️Encode
//#endregion 🔖️Codec

#[cfg(test)]
#[path = "🧪️tests/🔬️records/🦀️.rs"]
mod incremental_record_laws;
