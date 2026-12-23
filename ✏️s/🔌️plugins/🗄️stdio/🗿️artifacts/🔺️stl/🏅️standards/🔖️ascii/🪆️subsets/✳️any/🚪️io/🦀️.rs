//! 🚪️ IO stdio.stl (ascii/✳️any) — registration now flows through the `s.stdio.stl`
//! `ArtifactDeclaration` (`crate::declaration`), not per-leaf register().
use crate::schema::snapshot::StlTriangle;
use crate::{StlSnapshot, STDIO_STL_DOCUMENT_SCHEMA};

//#region 🔖️Codec
//#region 🔖️Ascii
/// 📥 Parses `solid <name>`/`facet normal`/`outer loop`/`vertex`×3/`endloop`/`endfacet`/
/// `endsolid` ASCII STL. The facet normal is persisted exactly as written (real STL files often
/// carry a degenerate `facet normal 0 0 0` and rely on downstream tooling to recompute it — this
/// codec doesn't silently rewrite that on decode, matching the recipe's "nothing fabricated"
/// rule; `<StlTriangle as PartialEq>` sees whatever the file actually said).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_stl_ascii(text: &str) -> Result<StlSnapshot, String> {
    if !text.trim_start().starts_with("solid") {
        return Err("stl ascii: missing 'solid' header".into());
    }
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("");
    let solid_name = header.trim().strip_prefix("solid").unwrap_or("").trim().to_string();

    let mut triangles = Vec::new();
    let mut normal: [f64; 3] = [0.0; 3];
    let mut verts: [Option<[f64; 3]>; 3] = [None, None, None];
    let mut slot = 0usize;
    let mut in_loop = false;
    let mut ended = false;
    for line in lines {
        let line = line.trim();
        ended |= line.starts_with("endsolid");
        if let Some(rest) = line.strip_prefix("facet normal") {
            let coords: Vec<f64> = rest.split_whitespace().map(|s| s.parse::<f64>().map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
            if coords.len() < 3 {
                return Err("stl ascii: facet normal needs 3 coords".into());
            }
            normal = [coords[0], coords[1], coords[2]];
        } else if line.starts_with("outer loop") {
            in_loop = true;
            slot = 0;
            verts = [None, None, None];
        } else if line.starts_with("endloop") {
            if slot != 3 {
                return Err(format!("stl ascii: facet had {slot} vertices, expected 3"));
            }
            let vertices = [verts[0].unwrap(), verts[1].unwrap(), verts[2].unwrap()];
            triangles.push(StlTriangle { normal, vertices });
            in_loop = false;
        } else if in_loop && line.starts_with("vertex") {
            let coords: Vec<f64> = line.trim_start_matches("vertex").split_whitespace().map(|s| s.parse::<f64>().map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
            if coords.len() < 3 {
                return Err("stl ascii: vertex needs 3 coords".into());
            }
            if slot >= 3 {
                return Err("stl ascii: more than 3 vertices in one facet".into());
            }
            verts[slot] = Some([coords[0], coords[1], coords[2]]);
            slot += 1;
        }
    }
    if !ended || in_loop {
        return Err("stl ascii: the file ends before 'endsolid'".into());
    }
    Ok(StlSnapshot { schema: STDIO_STL_DOCUMENT_SCHEMA.into(), solid_name, triangles })
}

const STL_ASCII_HEADER: &str = "solid ";
const STL_ASCII_FOOTER: &str = "endsolid ";

struct StlAsciiCount(usize);

impl std::fmt::Write for StlAsciiCount {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0 = self.0.checked_add(text.len()).ok_or(std::fmt::Error)?;
        Ok(())
    }
}

struct StlAsciiBuffer<'a> { bytes: &'a mut [u8], position: usize }

impl std::fmt::Write for StlAsciiBuffer<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.position.checked_add(text.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.position..end).ok_or(std::fmt::Error)?.copy_from_slice(text.as_bytes());
        self.position = end;
        Ok(())
    }
}

fn format_stl_ascii_facet(out: &mut impl std::fmt::Write, facet: &StlTriangle) -> std::fmt::Result {
    let [nx, ny, nz] = facet.normal;
    writeln!(out, "  facet normal {nx} {ny} {nz}")?;
    out.write_str("    outer loop\n")?;
    for [x, y, z] in facet.vertices {
        writeln!(out, "      vertex {x} {y} {z}")?;
    }
    out.write_str("    endloop\n  endfacet\n")
}

/// 📏 Quotes the exact ASCII bytes for one facet without allocating.
pub fn stl_ascii_facet_size(facet: &StlTriangle) -> Option<usize> {
    let mut counter = StlAsciiCount(0);
    format_stl_ascii_facet(&mut counter, facet).ok()?;
    Some(counter.0)
}

/// ✍️ Writes one complete quoted facet, leaving a short destination unchanged.
pub fn write_stl_ascii_facet(facet: &StlTriangle, destination: &mut [u8]) -> Option<usize> {
    let size = stl_ascii_facet_size(facet)?;
    if destination.len() < size { return None; }
    let mut out = StlAsciiBuffer { bytes: destination, position: 0 };
    format_stl_ascii_facet(&mut out, facet).ok()?;
    Some(out.position)
}

/// 🧾 Owns one facet until its paid emission or cancellation.
pub struct StlAsciiFacetWriter {
    facet: StlTriangle,
    terminal: bool,
}
semio_framework_value::artifact_retire_struct!(StlAsciiFacetWriter { facet, terminal });

impl StlAsciiFacetWriter {
    pub fn new(facet: StlTriangle) -> Self { Self { facet, terminal: false } }

    pub fn is_terminal(&self) -> bool { self.terminal }

    pub fn demand(&self) -> semio_framework_value::RetirementDemand {
        let copy_bytes = stl_ascii_facet_size(&self.facet).expect("a facet's bounded formatting fits usize") + std::mem::size_of::<StlTriangle>();
        semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
    }

    pub fn step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, destination: &mut [u8]) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.demand();
        let grant = effect.grant();
        let length = stl_ascii_facet_size(&self.facet).expect("a facet's bounded formatting fits usize");
        if self.terminal
            || destination.len() < length
            || grant.maximum_items == 0
            || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand)
            || !effect.performed(1)?
        {
            return Ok(Default::default());
        }
        write_stl_ascii_facet(&self.facet, destination).ok_or_else(|| semio_framework_value::ValueError::invariant("quoted STL facet did not fit"))?;
        self.terminal = true;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub fn cancel_demand(&self) -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() }
    }

    pub fn cancel(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.cancel_demand();
        let grant = effect.grant();
        if self.terminal || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? {
            return Ok(Default::default());
        }
        self.terminal = true;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

/// 📐 Measures one immutable STL document by a paid turn per facet.
pub struct StlAsciiMeasure<'a> { source: &'a StlSnapshot, index: usize, bytes: usize }

impl<'a> StlAsciiMeasure<'a> {
    pub fn new(source: &'a StlSnapshot) -> Result<Self, semio_framework_value::ValueError> {
        let bytes = source.solid_name.len().checked_mul(2).and_then(|n| n.checked_add(STL_ASCII_HEADER.len() + STL_ASCII_FOOTER.len() + 2)).ok_or_else(|| semio_framework_value::ValueError::invariant("STL name length overflow"))?;
        Ok(Self { source, index: 0, bytes })
    }
    pub fn ready(&self) -> bool { self.index == self.source.triangles.len() }
    pub fn output_bytes(&self) -> Option<usize> { self.ready().then_some(self.bytes) }
    pub fn demand(&self) -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<StlTriangle>(), depth: 1, ..Default::default() }
    }
    pub fn step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.demand();
        let grant = effect.grant();
        if self.ready() || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        let size = stl_ascii_facet_size(&self.source.triangles[self.index]).ok_or_else(|| semio_framework_value::ValueError::invariant("STL facet size overflow"))?;
        self.bytes = self.bytes.checked_add(size).ok_or_else(|| semio_framework_value::ValueError::invariant("STL document size overflow"))?;
        self.index += 1;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    pub fn begin<'sink>(self, sink: &'sink mut semio_framework_value::RetainedUtf8Buffer) -> Result<StlAsciiStream<'a, 'sink>, semio_framework_value::ValueError> {
        if !self.ready() || sink.capacity() != self.bytes || sink.original().is_none() || sink.len() != 0 { return Err(semio_framework_value::ValueError::invariant("STL output is not the measured empty reserved buffer")); }
        Ok(StlAsciiStream { source: self.source, sink, part: 0, offset: 0, cancelled: false })
    }
}

fn stl_ascii_piece<'a>(source: &'a StlSnapshot, part: usize, scratch: &'a mut [u8; 8192]) -> Result<(&'a str, usize), semio_framework_value::ValueError> {
    let count = source.triangles.len();
    match part {
        0 => Ok((STL_ASCII_HEADER, 0)),
        1 => Ok((&source.solid_name, 0)),
        2 => Ok(("\n", 0)),
        n if n - 3 < count => {
            let facet = &source.triangles[n - 3];
            let length = write_stl_ascii_facet(facet, scratch).ok_or_else(|| semio_framework_value::ValueError::invariant("STL facet exceeds bounded formatting buffer"))?;
            let text = std::str::from_utf8(&scratch[..length]).map_err(|_| semio_framework_value::ValueError::invariant("STL facet is not UTF8"))?;
            Ok((text, length + std::mem::size_of::<StlTriangle>()))
        }
        n if n - 3 == count => Ok((STL_ASCII_FOOTER, 0)),
        n if n - 4 == count => Ok((&source.solid_name, 0)),
        n if n - 5 == count => Ok(("\n", 0)),
        _ => Err(semio_framework_value::ValueError::invariant("STL stream part is terminal")),
    }
}

/// 🪡 Streams canonical STL into a caller-owned reserved UTF8 buffer.
pub struct StlAsciiStream<'source, 'sink> {
    source: &'source StlSnapshot,
    sink: &'sink mut semio_framework_value::RetainedUtf8Buffer,
    part: usize,
    offset: usize,
    cancelled: bool,
}

impl StlAsciiStream<'_, '_> {
    pub fn ready(&self) -> bool { !self.cancelled && self.part == self.source.triangles.len() + 6 }
    pub fn cancelled(&self) -> bool { self.cancelled }
    pub fn output_len(&self) -> usize { self.sink.len() }
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.ready() || self.cancelled { return Ok(Default::default()); }
        let mut scratch = [0; 8192];
        let (piece, overhead) = stl_ascii_piece(self.source, self.part, &mut scratch)?;
        let mut demand = self.sink.append_demand(piece, self.offset)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(overhead).ok_or_else(|| semio_framework_value::ValueError::invariant("STL stream demand overflow"))?;
        Ok(demand)
    }
    pub fn step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        if self.ready() || self.cancelled { return Ok(Default::default()); }
        let demand = self.demand()?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        let mut scratch = [0; 8192];
        let (piece, overhead) = stl_ascii_piece(self.source, self.part, &mut scratch)?;
        let first = piece[self.offset..].chars().next().map_or(0, char::len_utf8);
        let fixed = demand.copy_bytes - overhead - first;
        let limited = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: (grant.maximum_copy_bytes - overhead).min(fixed + 16), ..grant };
        let append = self.sink.append(piece, self.offset, limited)?;
        self.offset = append.end_byte;
        if self.offset == piece.len() { self.part += 1; self.offset = 0; }
        let mut progress = append.progress;
        progress.copied_bytes += overhead;
        Ok(progress)
    }
    pub fn cancel_demand(&self) -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() }
    }
    pub fn cancel(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.cancel_demand();
        let grant = effect.grant();
        if self.ready() || self.cancelled || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        self.cancelled = true;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

/// 📐 Counts caller-supplied canonical facets before reserving output.
pub struct StlAsciiRecordMeasure { name: &'static str, count: usize, seen: usize, bytes: usize }
semio_framework_value::artifact_retire_leaf!(StlAsciiRecordMeasure);
impl StlAsciiRecordMeasure {
    pub fn new(name: &'static str, count: usize) -> Result<Self, semio_framework_value::ValueError> {
        let bytes = name.len().checked_mul(2).and_then(|n| n.checked_add(STL_ASCII_HEADER.len() + STL_ASCII_FOOTER.len() + 2)).ok_or_else(|| semio_framework_value::ValueError::invariant("STL name length overflow"))?;
        Ok(Self { name, count, seen: 0, bytes })
    }
    pub fn ready(&self) -> bool { self.seen == self.count }
    pub fn output_bytes(&self) -> Option<usize> { self.ready().then_some(self.bytes) }
    pub fn demand(&self) -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>() + std::mem::size_of::<StlTriangle>(), depth: 1, ..Default::default() }
    }
    pub fn step(&mut self, facet: &StlTriangle, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.demand(); let grant = effect.grant();
        if self.ready() || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        let bytes = stl_ascii_facet_size(facet).ok_or_else(|| semio_framework_value::ValueError::invariant("STL facet size overflow"))?;
        self.bytes = self.bytes.checked_add(bytes).ok_or_else(|| semio_framework_value::ValueError::invariant("STL document size overflow"))?; self.seen += 1;
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    pub fn into_stream(self) -> Result<StlAsciiRecordStream, semio_framework_value::ValueError> {
        if !self.ready() { return Err(semio_framework_value::ValueError::invariant("STL record measurement is incomplete")); }
        Ok(StlAsciiRecordStream { name: self.name, count: self.count, bytes: self.bytes, seen: 0, phase: 0, offset: 0, written: 0, sink: None, facet: None, cancelled: false })
    }
}

/// 🪡 Emits a measured sequence into a caller-owned retained UTF8 buffer.
pub struct StlAsciiRecordStream { name: &'static str, count: usize, bytes: usize, seen: usize, phase: u8, offset: usize, written: usize, sink: Option<usize>, facet: Option<StlTriangle>, cancelled: bool }
semio_framework_value::artifact_retire_leaf!(StlAsciiRecordStream);
impl StlAsciiRecordStream {
    pub fn ready(&self) -> bool { !self.cancelled && self.phase == 7 }
    pub fn cancelled(&self) -> bool { self.cancelled }
    pub fn needs_facet(&self) -> bool { !self.cancelled && self.phase == 3 && self.facet.is_none() }
    pub fn offer_demand(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<StlTriangle>() + 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    pub fn offer(&mut self, source: &mut Option<StlTriangle>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        if !self.needs_facet() || source.is_none() { return Err(semio_framework_value::ValueError::invariant("STL record offer is not expected")); }
        let demand = self.offer_demand(); let grant = effect.grant();
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        self.facet = source.take();
        Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
    fn piece<'a>(&'a self, scratch: &'a mut [u8; 8192]) -> Result<(&'a str, usize), semio_framework_value::ValueError> {
        match self.phase {
            0 => Ok((STL_ASCII_HEADER, 0)), 1 | 5 => Ok((self.name, 0)), 2 | 6 => Ok(("\n", 0)),
            3 => { let facet = self.facet.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("STL record facet is absent"))?; let size = write_stl_ascii_facet(facet, scratch).ok_or_else(|| semio_framework_value::ValueError::invariant("STL facet exceeds bounded formatting buffer"))?; let text = std::str::from_utf8(&scratch[..size]).map_err(|_| semio_framework_value::ValueError::invariant("STL facet is not UTF8"))?; Ok((text, size + std::mem::size_of::<StlTriangle>())) },
            4 => Ok((STL_ASCII_FOOTER, 0)), _ => Err(semio_framework_value::ValueError::invariant("STL record stream is terminal")),
        }
    }
    fn validate_sink(&self, sink: &semio_framework_value::RetainedUtf8Buffer) -> Result<usize, semio_framework_value::ValueError> {
        let address = sink.original().ok_or_else(|| semio_framework_value::ValueError::invariant("STL original output is not reserved"))?.as_ptr() as usize;
        if sink.capacity() != self.bytes || sink.len() != self.written || self.sink.is_some_and(|held| held != address) { return Err(semio_framework_value::ValueError::invariant("STL original output changed")); }
        Ok(address)
    }
    pub fn demand(&self, sink: &semio_framework_value::RetainedUtf8Buffer) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.validate_sink(sink)?; if self.ready() || self.cancelled || self.needs_facet() { return Ok(Default::default()); }
        let mut scratch = [0; 8192]; let (piece, overhead) = self.piece(&mut scratch)?;
        if self.phase == 6 && self.written.checked_add(piece.len() - self.offset) != Some(self.bytes) { return Err(semio_framework_value::ValueError::invariant("STL measured output changed")); }
        let mut demand = sink.append_demand(piece, self.offset)?; demand.copy_bytes = demand.copy_bytes.checked_add(overhead + 2 * std::mem::size_of::<Self>()).ok_or_else(|| semio_framework_value::ValueError::invariant("STL record demand overflow"))?; Ok(demand)
    }
    pub fn step(&mut self, sink: &mut semio_framework_value::RetainedUtf8Buffer, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        if self.ready() || self.cancelled || self.needs_facet() { return Ok(Default::default()); }
        let address = self.validate_sink(sink)?; let demand = self.demand(sink)?; let grant = effect.grant();
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        let mut scratch = [0; 8192]; let (piece, overhead) = self.piece(&mut scratch)?;
        let extra = overhead + 2 * std::mem::size_of::<Self>(); let first = piece[self.offset..].chars().next().map_or(0, char::len_utf8); let fixed = demand.copy_bytes - extra - first;
        let limited = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: (grant.maximum_copy_bytes - extra).min(fixed + 16), ..grant };
        let append = sink.append(piece, self.offset, limited)?; let end = append.end_byte; let done = end == piece.len(); let copied = end - self.offset;
        self.sink = Some(address); self.written += copied; self.offset = if done { 0 } else { end };
        if done { if self.phase == 3 { self.facet = None; self.seen += 1; if self.seen == self.count { self.phase = 4; } } else { self.phase += 1; if self.phase == 3 && self.count == 0 { self.phase = 4; } } }
        let mut progress = append.progress; progress.copied_bytes += extra; Ok(progress)
    }
    pub fn cancel_demand(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    pub fn cancel(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        let demand = self.cancel_demand(); let grant = effect.grant();
        if self.ready() || self.cancelled || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        self.cancelled = true; Ok(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

/// 📤 Writes real ASCII STL, round-tripping each facet's persisted normal exactly (never
/// recomputed from vertex winding — see `decode_stl_ascii`'s doc comment).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_stl_ascii(snap: &StlSnapshot) -> String {
    let mut out = format!("{STL_ASCII_HEADER}{}\n", snap.solid_name);
    for facet in &snap.triangles {
        format_stl_ascii_facet(&mut out, facet).expect("writing to String cannot fail");
    }
    out.push_str(&format!("{STL_ASCII_FOOTER}{}\n", snap.solid_name));
    out
}
//#endregion 🔖️Ascii

//#region 🔖️Binary
/// 📥 Parses binary STL: 80-byte header (used as `solid_name`, trimmed of trailing NULs/
/// whitespace — real-world binary STL writers commonly stash a comment/name there even though
/// the spec calls it opaque) + u32 triangle count + N × (12-byte normal [f32×3] + 3×12-byte
/// vertices [f32×3] + 2-byte attribute-byte-count [dropped: no attribute-byte-count usage is
/// specified by the base format]). Normals/vertices widen `f32` -> `f64` (see `StlTriangle`'s
/// doc comment on the ASCII/binary precision-normalization tradeoff).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_stl_binary(bytes: &[u8]) -> Result<StlSnapshot, String> {
    if bytes.len() < 84 {
        return Err("stl binary: header too short".into());
    }
    let solid_name = String::from_utf8_lossy(&bytes[0..80]).trim_end_matches('\0').trim().to_string();
    let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    if count > (bytes.len() - 84) / 50 {
        return Err(format!("stl binary: truncated, {count} facets declared"));
    }
    let mut triangles = Vec::with_capacity(count);
    let mut off = 84usize;
    for _ in 0..count {
        if off + 50 > bytes.len() {
            return Err("stl binary: truncated facet record".into());
        }
        let read_vec3 =
            |b: &[u8], at: usize| -> [f64; 3] { [f32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as f64, f32::from_le_bytes(b[at + 4..at + 8].try_into().unwrap()) as f64, f32::from_le_bytes(b[at + 8..at + 12].try_into().unwrap()) as f64] };
        let normal = read_vec3(bytes, off);
        off += 12;
        let mut vertices = [[0.0; 3]; 3];
        for v in vertices.iter_mut() {
            *v = read_vec3(bytes, off);
            off += 12;
        }
        off += 2;
        triangles.push(StlTriangle { normal, vertices });
    }
    Ok(StlSnapshot { schema: STDIO_STL_DOCUMENT_SCHEMA.into(), solid_name, triangles })
}

/// 📤 Writes real binary STL: 80-byte header (`solid_name`, truncated to 80 bytes / zero-padded)
/// + u32 triangle count at offset 80..84 (the count belongs INSIDE the 84-byte header, not
///   appended after it — an 80-byte header vec here, not 84, is what makes the count land at the
///   right offset). Each facet's persisted `f64` normal/vertices narrow to `f32` (binary STL's
///   spec-mandated precision — a documented, lossy normalization, not fabrication).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_stl_binary(snap: &StlSnapshot) -> Vec<u8> {
    let mut out = vec![0u8; 80];
    let name_bytes = snap.solid_name.as_bytes();
    let n = name_bytes.len().min(80);
    out[..n].copy_from_slice(&name_bytes[..n]);
    out.extend_from_slice(&(snap.triangles.len() as u32).to_le_bytes());
    for f in &snap.triangles {
        for v in f.normal {
            out.extend_from_slice(&(v as f32).to_le_bytes());
        }
        for vertex in f.vertices {
            for v in vertex {
                out.extend_from_slice(&(v as f32).to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}
//#endregion 🔖️Binary

//#region 🔖️AutoDetect
/// 🔍 Dispatches on the `solid` ASCII magic; anything else is treated as binary STL.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_stl_auto(bytes: &[u8]) -> Result<StlSnapshot, String> {
    if bytes.len() >= 5 && &bytes[0..5] == b"solid" {
        if bytes.len() >= 84 {
            let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
            if count.checked_mul(50).and_then(|body| body.checked_add(84)) == Some(bytes.len()) {
                return decode_stl_binary(bytes);
            }
        }
        decode_stl_ascii(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
    } else {
        decode_stl_binary(bytes)
    }
}
//#endregion 🔖️AutoDetect
//#endregion 🔖️Codec

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v_ascii::subsets::any::io::StlAnalyzer;
    use crate::StlSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    const DEP_BINARY: Dialect = Dialect { artifact_kind: "s.stdio.binary", standard: StandardId("raw"), subset: SubsetId("*") };

    pub struct StlComposerComposition;

    impl ArtifactComposition for StlComposerComposition {
        type Snapshot = StlSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_TXT, DEP_BINARY]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            let native: Vec<AnalyzeSource<'_>> = sources
                .iter()
                .filter(|s| s.dialect == DIALECT || s.dialect == DEP_TXT || s.dialect == DEP_BINARY)
                .map(|s| match &s.payload {
                    AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                    AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                })
                .collect();
            if native.is_empty() {
                return Err(ComposeError { message: "StlComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() });
            }
            let analysis = StlAnalyzer::analyze(&native);
            let snapshot = analysis.parts.snapshot.ok_or_else(|| ComposeError { message: "StlComposerComposition: analysis produced no snapshot".into(), diagnostics: analysis.diagnostics.clone() })?;
            Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🚪️DerivedIoRegistry
/// 🚪️ Dissolved out of `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES).
pub mod io_registry {
    use crate::standards::v_ascii::subsets::any::io::StlComposer as StlRawAnyComposer;
    use semio_plugin::{composer_entry_of, io::ComposerEntry};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    // 🚫️async: E1 pure table accessor consumed by OnceLock::get_or_init's sync closure — see R9
    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES.get_or_init(|| vec![composer_entry_of::<StlRawAnyComposer>()]).as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;



pub mod derived_construction {
    use crate::{StlDiff, StlMutation, StlSnapshot};
    use semio_plugin::ArtifactBuilder;

    //#region 🔖️Builder
    /// 🏗️ Builds a `stdio.stl` snapshot.
    #[derive(Clone, Debug, Default)]
    pub struct StlBuilderConstruction {
        snapshot: StlSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for StlBuilderConstruction {
        type Snapshot = StlSnapshot;
        type Mutation = StlMutation;
        type Diff = StlDiff;
        fn empty() -> Self {
            Self { snapshot: StlSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<StlSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<StlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let diff = crate::apply_mutation(&mut self.snapshot, &mutation);
            (self, diff)
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            self.snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            Ok(self)
        }
        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot)
            } else {
                Err(self.diagnostics)
            }
        }
    }
    //#endregion 🔖️Builder
}
pub use derived_construction::*;

pub mod derived_analysis {
    use crate::StlSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    //#region 🔖️Parts
    /// 🧩 Analyzed `stdio.stl` parts.
    #[derive(Clone, Debug, Default)]
    pub struct StlParts {
        pub snapshot: Option<StlSnapshot>,
    }
    //#endregion 🔖️Parts

    //#region 🔖️Analyzer
    /// 🧐️ Analyzes `stdio.stl` (ascii/✳️any) sources.
    pub struct StlAnalyzerAnalysis;

    /// 🔍 ASCII STL starts with a `solid` keyword and a real body has `facet`/`vertex`
    /// structure; binary STL has no fixed magic, so a plausible triangle-count framing
    /// (`84 + count*50 == len`) is the best available signal.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn looks_like_stl(bytes: &[u8]) -> semio_plugin::io::Confidence {
        if bytes.starts_with(b"solid") {
            if let Ok(text) = std::str::from_utf8(bytes) {
                if text.contains("facet") && text.contains("vertex") && text.contains("endsolid") {
                    return semio_plugin::io::Confidence::High;
                }
            }
            return semio_plugin::io::Confidence::Medium;
        }
        if bytes.len() >= 84 {
            let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
            if 84 + count * 50 == bytes.len() {
                return semio_plugin::io::Confidence::High;
            }
        }
        semio_plugin::io::Confidence::Low
    }

    impl ArtifactAnalysis for StlAnalyzerAnalysis {
        type Parts = StlParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId("*") };

        fn sniff(source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            match source {
                AnalyzeSource::Text(text) => {
                    let body = match store::semio_format::split_text_preamble(text) {
                        Ok((_, rest)) => rest,
                        Err(_) => text,
                    };
                    looks_like_stl(body.as_bytes())
                }
                AnalyzeSource::Binary(bytes) => match store::semio_format::unwrap_binary(bytes) {
                    Ok((_, inner)) => looks_like_stl(&inner),
                    Err(_) => looks_like_stl(bytes),
                },
            }
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = StlParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <StlSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("stdio.analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <StlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("stdio.analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                }
            }
            Analysis { parts, dialect: Self::DIALECT, confidence, diagnostics }
        }
    }
    //#endregion 🔖️Analyzer

    //#region 🧪️Tests
    #[cfg(test)]
    include!("🧪️tests/🔬️derived-analysis-unit/🦀️.rs");
    //#endregion 🧪️Tests
}
pub use derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec StlBuilderFacets {
        construction: StlBuilderConstruction,
        analysis: StlAnalyzerAnalysis,
        composition: StlComposerComposition,
    }
    builder: StlBuilder,
    analyzer: StlAnalyzer,
    composer: StlComposer,
);

pub use semio_s_artifact_stdio_stl_inferences::schema::inferences::scene_geometry;

#[cfg(test)]
mod incremental_facet_laws {
    use super::*;

    fn fixture_facet(fixture: &serde_json::Value) -> StlTriangle {
        let values = fixture["mesh"]["positions"].as_array().unwrap();
        let point = |index: usize| [values[index].as_f64().unwrap(), values[index + 1].as_f64().unwrap(), values[index + 2].as_f64().unwrap()];
        StlTriangle { normal: [0.0, 0.0, 1.0], vertices: [point(0), point(3), point(6)] }
    }

    #[test]
    fn ascii_facet_quote_refuses_before_mutation_and_matches_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🔣️incremental-export.json")).unwrap();
        let sample = fixture["cases"].as_array().unwrap().iter().find(|case| case["format"] == "stl").unwrap()["sample"].as_str().unwrap();
        let facet = fixture_facet(&fixture);
        let expected = sample.strip_prefix("solid fixture\n").unwrap().strip_suffix("endsolid fixture\n").unwrap();
        let demand = stl_ascii_facet_size(&facet).unwrap();
        assert_eq!(demand, expected.len());
        let mut output = vec![0x5a; demand];
        assert_eq!(write_stl_ascii_facet(&facet, &mut output[..demand - 1]), None);
        assert!(output.iter().all(|&byte| byte == 0x5a));
        assert_eq!(write_stl_ascii_facet(&facet, &mut output), Some(demand));
        assert_eq!(output, expected.as_bytes());
        assert_eq!(encode_stl_ascii(&StlSnapshot { schema: STDIO_STL_DOCUMENT_SCHEMA.into(), solid_name: "fixture".into(), triangles: vec![facet] }), sample);
    }
    #[test]
    fn ascii_facet_original_turn_denial_and_cancel() {
        use semio_framework_value::{effect_fixture::with_effect, RetainedCloneGrant};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🔣️incremental-export.json")).unwrap();
        let facet = fixture_facet(&fixture);
        let mut writer = StlAsciiFacetWriter::new(facet);
        let demand = writer.demand();
        let mut destination = vec![0x5a; stl_ascii_facet_size(&facet).unwrap()];
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        let mut actual = None;
        let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
        let denied = with_effect(short, 1, &mut actual, |effect| writer.step(effect, &mut destination).unwrap());
        assert_eq!(denied.copied_items, 0);
        assert!(!writer.is_terminal());
        assert!(destination.iter().all(|&byte| byte == 0x5a));
        let zero = RetainedCloneGrant { maximum_items: 0, ..grant };
        assert_eq!(with_effect(zero, 1, &mut actual, |effect| writer.step(effect, &mut destination).unwrap()).copied_items, 0);
        let cancel_demand = writer.cancel_demand();
        let short_cancel = RetainedCloneGrant { maximum_copy_bytes: cancel_demand.copy_bytes - 1, ..grant };
        assert_eq!(with_effect(short_cancel, 1, &mut actual, |effect| writer.cancel(effect).unwrap()).copied_items, 0);
        assert!(!writer.is_terminal());
        assert_eq!(with_effect(grant, 1, &mut actual, |effect| writer.cancel(effect).unwrap()).copied_items, 1);
        assert!(writer.is_terminal());
        assert_eq!(with_effect(grant, 1, &mut actual, |effect| writer.step(effect, &mut destination).unwrap()).copied_items, 0);
        assert!(destination.iter().all(|&byte| byte == 0x5a));
        let mut writer = StlAsciiFacetWriter::new(facet);
        assert_eq!(with_effect(grant, 1, &mut actual, |effect| writer.step(effect, &mut destination).unwrap()).copied_items, 1);
        assert!(writer.is_terminal());
        let sample = fixture["cases"].as_array().unwrap().iter().find(|case| case["format"] == "stl").unwrap()["sample"].as_str().unwrap();
        let expected = sample.strip_prefix("solid fixture\n").unwrap().strip_suffix("endsolid fixture\n").unwrap();
        assert_eq!(destination, expected.as_bytes());
    }

    #[test]
    fn ascii_stream_is_funded_exact_and_cancellable() {
        use semio_framework_value::{effect_fixture::{with_effect, settled}, RetainedCloneGrant, RetainedUtf8Buffer};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🔣️incremental-export.json")).unwrap();
        let row = &fixture["stream"];
        let source = StlSnapshot { schema: STDIO_STL_DOCUMENT_SCHEMA.into(), solid_name: row["solidName"].as_str().unwrap().into(), triangles: vec![fixture_facet(&fixture); row["repeatFacets"].as_u64().unwrap() as usize] };
        let expected = row["sample"].as_str().unwrap();
        let mut cuts: Vec<Option<usize>> = row["cancellationCuts"].as_array().unwrap().iter().map(|cut| Some(cut.as_u64().unwrap() as usize)).collect();
        cuts.push(None);
        for cut in cuts {
            let mut measure = StlAsciiMeasure::new(&source).unwrap();
            while !measure.ready() {
                let demand = measure.demand();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                assert_eq!(with_effect(RetainedCloneGrant { maximum_items: 0, ..grant }, 1, &mut None, |effect| measure.step(effect).unwrap()).copied_items, 0);
                assert_eq!(with_effect(grant, 1, &mut None, |effect| measure.step(effect).unwrap()).copied_items, 1);
            }
            assert_eq!(measure.output_bytes(), Some(expected.len()));
            let mut sink = RetainedUtf8Buffer::new(expected.len());
            let demand = sink.reserve_demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_depth: demand.depth, ..Default::default() };
            let born = with_effect(grant, 1, &mut None, |effect| { assert!(effect.performed(1).unwrap()); let progress = sink.reserve(effect.grant()).unwrap(); *effect.actual() = Some(progress.retained_capacity_bytes); progress });
            assert_eq!(born.copied_items, 1);
            {
                let mut stream = measure.begin(&mut sink).unwrap();
                let mut turns = 0;
                while !stream.ready() && cut.is_none_or(|limit| turns < limit) {
                    let demand = stream.demand().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes + row["maximumPageBytes"].as_u64().unwrap() as usize, maximum_depth: demand.depth, ..Default::default() };
                    let before = stream.output_len();
                    assert_eq!(with_effect(RetainedCloneGrant { maximum_items: 0, ..grant }, 1, &mut None, |effect| stream.step(effect).unwrap()).copied_items, 0);
                    assert_eq!(stream.output_len(), before);
                    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
                    assert_eq!(with_effect(short, 1, &mut None, |effect| stream.step(effect).unwrap()).copied_items, 0);
                    assert_eq!(stream.output_len(), before);
                    assert_eq!(with_effect(grant, 1, &mut None, |effect| stream.step(effect).unwrap()).copied_items, 1);
                    turns += 1;
                    assert!(turns < 1024);
                }
                if cut.is_some() {
                    let demand = stream.cancel_demand();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
                    assert_eq!(with_effect(short, 1, &mut None, |effect| stream.cancel(effect).unwrap()).copied_items, 0);
                    assert!(!stream.cancelled());
                    assert_eq!(with_effect(grant, 1, &mut None, |effect| stream.cancel(effect).unwrap()).copied_items, 1);
                    assert!(stream.cancelled());
                    let before = stream.output_len();
                    assert_eq!(with_effect(grant, 1, &mut None, |effect| stream.step(effect).unwrap()).copied_items, 0);
                    assert_eq!(stream.output_len(), before);
                } else { assert!(turns > 1); assert!(stream.ready()); }
            }
            if cut.is_none() { assert_eq!(sink.original(), Some(expected)); }
            sink.begin_close();
            let mut turns = 0;
            while !sink.terminal_is_empty() {
                let demand = sink.close_demand(256).unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(256), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let turn = settled(with_effect(grant, 1 << 20, &mut None, |effect| sink.close_step(effect)));
                turn.result.unwrap();
                turns += 1;
                assert!(turns < 1024);
            }
        }
    }

    #[test]
    fn ascii_record_writer_matches_named_multifacet_fixture() {
        use semio_framework_value::{effect_fixture::{with_effect, settled}, RetainedCloneGrant, RetainedUtf8Buffer};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🔣️incremental-export.json")).unwrap();
        let facet = fixture_facet(&fixture);
        let expected = fixture["stream"]["sample"].as_str().unwrap();
        assert_eq!(fixture["stream"]["solidName"], "müsh");
        let mut measure = StlAsciiRecordMeasure::new("müsh", 2).unwrap();
        while !measure.ready() {
            let demand = measure.demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
            assert_eq!(with_effect(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, 1, &mut None, |effect| measure.step(&facet, effect).unwrap()).copied_items, 0);
            assert_eq!(with_effect(grant, 1, &mut None, |effect| measure.step(&facet, effect).unwrap()).copied_items, 1);
        }
        assert_eq!(measure.output_bytes(), Some(expected.len()));
        let mut sink = RetainedUtf8Buffer::new(expected.len());
        let demand = sink.reserve_demand();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_depth: demand.depth, ..Default::default() };
        with_effect(grant, 1, &mut None, |effect| { assert!(effect.performed(1).unwrap()); let progress = sink.reserve(effect.grant()).unwrap(); *effect.actual() = Some(progress.retained_capacity_bytes); });
        let mut writer = measure.into_stream().unwrap();
        let mut turns = 0;
        while !writer.ready() {
            if writer.needs_facet() {
                let mut source = Some(facet);
                let demand = writer.offer_demand();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                assert_eq!(with_effect(RetainedCloneGrant { maximum_items: 0, ..grant }, 1, &mut None, |effect| writer.offer(&mut source, effect).unwrap()).copied_items, 0);
                assert!(source.is_some());
                assert_eq!(with_effect(grant, 1, &mut None, |effect| writer.offer(&mut source, effect).unwrap()).copied_items, 1);
                assert!(source.is_none());
            } else {
                let demand = writer.demand(&sink).unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes + 16, maximum_depth: demand.depth, ..Default::default() };
                let before = sink.len();
                assert_eq!(with_effect(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, 1, &mut None, |effect| writer.step(&mut sink, effect).unwrap()).copied_items, 0);
                assert_eq!(sink.len(), before);
                assert_eq!(with_effect(grant, 1, &mut None, |effect| writer.step(&mut sink, effect).unwrap()).copied_items, 1);
            }
            turns += 1; assert!(turns < 1024);
        }
        assert!(turns > 2);
        assert_eq!(sink.original(), Some(expected));
        sink.begin_close();
        while !sink.terminal_is_empty() {
            let d = sink.close_demand(256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes.max(256), maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            settled(with_effect(grant, 1 << 20, &mut None, |effect| sink.close_step(effect))).result.unwrap();
        }
    }

}
