//! 📖️ Bounded range-driven GLB container framing.
use std::ops::Range;

/// 🧱️ One chunk payload in the original byte file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct GlbChunk { pub kind: [u8; 4], pub offset: usize, pub length: usize }

/// 📏️ Tracks only container offsets; payloads stay in their source.
pub struct GlbRanges { length: usize, next: usize, header: bool, first: bool }

impl GlbRanges {
    /// 🌱️ Starts a scan for an exact, previously admitted source extent.
    pub fn new(length: usize) -> Result<Self, &'static str> {
        if !(20..=u32::MAX as usize).contains(&length) { return Err("invalid-glb-extent"); }
        Ok(Self { length, next: 0, header: false, first: true })
    }

    /// 📬️ Returns the next fixed-size header range, or none when complete.
    pub fn next_range(&self) -> Option<Range<usize>> {
        if self.next == self.length { None } else { Some(self.next..self.next + if self.header { 8 } else { 12 }) }
    }

    /// 🧭️ Admits exactly the requested header and reports any newly discovered payload.
    pub fn accept(&mut self, offset: usize, bytes: &[u8]) -> Result<Option<GlbChunk>, &'static str> {
        let expected = self.next_range().ok_or("glb-scan-complete")?;
        if offset != expected.start || bytes.len() != expected.len() { return Err("invalid-glb-range"); }
        let word = |at| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        if !self.header {
            if &bytes[..4] != b"glTF" || word(4) != 2 || word(8) != self.length { return Err("invalid-glb-header"); }
            self.header = true;
            self.next = 12;
            return Ok(None);
        }
        let length = word(0);
        let kind: [u8; 4] = bytes[4..8].try_into().unwrap();
        if length % 4 != 0 || (self.first && &kind != b"JSON") { return Err("invalid-glb-chunk"); }
        let start = expected.end;
        let end = start.checked_add(length).filter(|end| *end <= self.length).ok_or("invalid-glb-chunk")?;
        if end != self.length && self.length - end < 8 { return Err("invalid-glb-chunk"); }
        self.first = false;
        self.next = end;
        Ok(Some(GlbChunk { kind, offset: start, length }))
    }
}

/// 🧮️ One checked physical span of a primitive accessor in a GLB byte source.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct MeshAccessorRange {
    pub mesh: usize,
    pub primitive: usize,
    pub semantic: String,
    pub accessor: usize,
    pub offset: usize,
    pub length: usize,
    pub stride: usize,
    pub count: usize,
    pub element_size: usize,
    pub component_type: u32,
    pub components: usize,
    pub normalized: bool,
}

/// 📏️ Bounds the JSON metadata accepted by this synchronous planning turn.
pub const MAXIMUM_GLB_METADATA_BYTES: usize = 65_536;

/// 🧭️ Plans physical BIN ranges from separately read, bounded JSON metadata.
/// The BIN chunk must come from the same source and framing scan. Sparse accessors, matrices,
/// external buffers and extension-backed primitives are explicitly unsupported.
pub fn mesh_accessor_ranges(json: &[u8], bin: GlbChunk) -> Result<Vec<MeshAccessorRange>, String> {
    let document = read_bounded_metadata(json)?;
    accessor_spans(&document, bin, false)
}

use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;

pub(super) fn read_bounded_metadata(json: &[u8]) -> Result<GltfDocument, String> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::read_gltf_document;
    if json.len() > MAXIMUM_GLB_METADATA_BYTES { return Err("glb-metadata-budget-exceeded".into()); }
    read_gltf_document(json)
}

pub(super) fn validate_span_document(document: &GltfDocument, bin: GlbChunk) -> Result<(), &'static str> {
    if bin.kind != *b"BIN\0" || bin.offset.checked_add(bin.length).is_none() { return Err("invalid-glb-bin"); }
    if !document.extensions_required.is_empty() || !document.skins.is_empty() || !document.animations.is_empty() { return Err("unsupported-glb-document"); }
    if document.buffers.len() != 1 || document.buffers[0].uri.is_some() { return Err("unsupported-glb-buffers"); }
    let size = document.buffers[0].byte_length;
    if size > bin.length || bin.length - size > 3 { return Err("invalid-glb-bin-length"); }
    Ok(())
}

/// 🔢️ Checked numeric accessor metadata before a semantic label is allocated.
#[derive(Clone, Copy)]
pub(super) struct NumericAccessorSpan { pub offset: usize, pub length: usize, pub stride: usize, pub count: usize, pub element_size: usize, pub component_type: u32, pub components: usize, pub normalized: bool }

pub(super) fn numeric_accessor_span(document: &GltfDocument, bin: GlbChunk, semantic: &str, index: usize, vertex_count: usize) -> Result<NumericAccessorSpan, &'static str> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfComponentType};
    let accessor = document.accessors.get(index).ok_or("invalid-glb-accessor")?;
    let shape_valid = match semantic {
        "POSITION" | "NORMAL" => accessor.kind == GltfAccessorType::Vec3,
        "TEXCOORD_0" => accessor.kind == GltfAccessorType::Vec2,
        "COLOR_0" => matches!(accessor.kind, GltfAccessorType::Vec3 | GltfAccessorType::Vec4),
        "INDICES" => accessor.kind == GltfAccessorType::Scalar && matches!(accessor.component_type, GltfComponentType::UnsignedByte | GltfComponentType::UnsignedShort | GltfComponentType::UnsignedInt) && !accessor.normalized,
        _ => false,
    };
    if !shape_valid || (semantic != "INDICES" && accessor.count != vertex_count) { return Err("invalid-glb-primitive-accessor"); }
    if accessor.sparse.is_some() || accessor.extensions.is_some() || matches!(accessor.kind, GltfAccessorType::Mat2 | GltfAccessorType::Mat3 | GltfAccessorType::Mat4) { return Err("unsupported-glb-accessor"); }
    let view = document.buffer_views.get(accessor.buffer_view.ok_or("unsupported-glb-accessor")?).ok_or("invalid-glb-buffer-view")?;
    if view.buffer != 0 || view.extensions.is_some() { return Err("unsupported-glb-buffer-view"); }
    let component_type = match accessor.component_type { GltfComponentType::Byte => 5120, GltfComponentType::UnsignedByte => 5121, GltfComponentType::Short => 5122, GltfComponentType::UnsignedShort => 5123, GltfComponentType::UnsignedInt => 5125, GltfComponentType::Float => 5126 };
    if accessor.normalized && matches!(accessor.component_type, GltfComponentType::UnsignedInt | GltfComponentType::Float) { return Err("invalid-glb-normalization"); }
    let component = accessor.component_type.byte_size();
    let element_size = component.checked_mul(accessor.kind.components()).ok_or("invalid-glb-accessor")?;
    let stride = view.byte_stride.unwrap_or(element_size);
    if accessor.count == 0 || stride < element_size || stride % component != 0 || view.byte_stride.is_some_and(|n| n < 4 || n > 252 || n % 4 != 0) || (semantic == "INDICES" && view.byte_stride.is_some()) { return Err("invalid-glb-accessor-stride"); }
    let relative = view.byte_offset.checked_add(accessor.byte_offset).ok_or("invalid-glb-accessor")?;
    let length = (accessor.count - 1).checked_mul(stride).and_then(|n| n.checked_add(element_size)).ok_or("invalid-glb-accessor")?;
    let end = relative.checked_add(length).ok_or("invalid-glb-accessor")?;
    let view_end = view.byte_offset.checked_add(view.byte_length).ok_or("invalid-glb-buffer-view")?;
    if relative % component != 0 || accessor.byte_offset > view.byte_length || end > view_end || view_end > document.buffers[0].byte_length { return Err("invalid-glb-accessor-bounds"); }
    let offset = bin.offset.checked_add(relative).ok_or("invalid-glb-accessor")?;
    Ok(NumericAccessorSpan { offset, length, stride, count: accessor.count, element_size, component_type, components: accessor.kind.components(), normalized: accessor.normalized })
}

pub(super) fn named_accessor_span(n: NumericAccessorSpan, mesh: usize, primitive: usize, semantic: String, accessor: usize) -> MeshAccessorRange {
    MeshAccessorRange { mesh, primitive, semantic, accessor, offset: n.offset, length: n.length, stride: n.stride, count: n.count, element_size: n.element_size, component_type: n.component_type, components: n.components, normalized: n.normalized }
}

pub(super) fn accessor_spans(document: &GltfDocument, bin: GlbChunk, triangles_only: bool) -> Result<Vec<MeshAccessorRange>, String> {
    validate_span_document(document, bin)?;
    let mut result = Vec::new();
    for (mesh_index, mesh) in document.meshes.iter().enumerate() {
        for (primitive_index, primitive) in mesh.primitives.iter().enumerate() {
            if triangles_only && !matches!(primitive.mode.unwrap_or(4), 4..=6) { continue; }
            if primitive.extensions.is_some() || !primitive.targets.is_empty() || primitive.mode.is_some_and(|mode| mode == 2 || mode > 6) { return Err("unsupported-glb-primitive".into()); }
            let vertex_count = primitive.attributes.iter().find(|(name, _)| name == "POSITION").and_then(|(_, index)| document.accessors.get(*index)).ok_or("glb-position-missing")?.count;
            for (semantic, index) in primitive.attributes.iter().map(|(name, index)| (name.as_str(), *index)).chain(primitive.indices.map(|index| ("INDICES", index))) {
                if triangles_only && !matches!(semantic, "POSITION" | "INDICES") { continue; }
                if !matches!(semantic, "POSITION" | "NORMAL" | "TEXCOORD_0" | "COLOR_0" | "INDICES") { return Err(format!("unsupported-glb-attribute: {semantic}")); }
                result.push(named_accessor_span(numeric_accessor_span(document, bin, semantic, index, vertex_count)?, mesh_index, primitive_index, semantic.into(), index));
            }
        }
    }
    Ok(result)
}

/// 🔢️ One accessor component widened using glTF normalization rules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccessorScalar { pub element: usize, pub component: usize, pub value: f64 }

/// 🧵️ A fixed-memory cursor over checked strided accessor bytes.
#[derive(Clone)]
pub struct AccessorCursor {
    start: usize, stride: usize, count: usize, components: usize, component_type: u32,
    width: usize, normalized: bool, element: usize, component: usize, filled: usize, bytes: [u8; 4],
}

impl AccessorCursor {
    /// 🌱️ Validates the range before binding a cursor to its source offsets.
    pub fn new(range: &MeshAccessorRange) -> Result<Self, &'static str> {
        let width = match range.component_type { 5120 | 5121 => 1, 5122 | 5123 => 2, 5125 | 5126 => 4, _ => return Err("unsupported-accessor-component") };
        let element = range.components.checked_mul(width).ok_or("invalid-accessor-range")?;
        if !(1..=4).contains(&range.components) || range.count == 0 || range.element_size != element || range.stride < element || range.stride % width != 0 || range.offset % width != 0 || (range.normalized && matches!(range.component_type, 5125 | 5126)) { return Err("invalid-accessor-range"); }
        let length = (range.count - 1).checked_mul(range.stride).and_then(|n| n.checked_add(element)).ok_or("invalid-accessor-range")?;
        if length != range.length || range.offset.checked_add(length).is_none() { return Err("invalid-accessor-range"); }
        Ok(Self { start: range.offset, stride: range.stride, count: range.count, components: range.components, component_type: range.component_type, width, normalized: range.normalized, element: 0, component: 0, filled: 0, bytes: [0; 4] })
    }

    /// 📍️ Next exact document-file offset, including any component fragment already consumed.
    pub fn next_offset(&self) -> Option<usize> {
        (self.element < self.count).then(|| self.start + self.element * self.stride + self.component * self.width + self.filled)
    }

    /// 🧷️ Starts an independent read at an element of this checked span.
    pub fn from_element(&self, element: usize) -> Result<Self, &'static str> {
        if element >= self.count { return Err("accessor-element-out-of-range"); }
        let mut cursor = self.clone();
        cursor.element = element;
        cursor.component = 0;
        cursor.filled = 0;
        Ok(cursor)
    }

    /// 📏️ Bounds the next component fragment in the original file.
    pub fn next_component_range(&self) -> Option<Range<usize>> {
        self.next_offset().map(|start| start..start + self.width - self.filled)
    }

    /// ⏭️ Consumes at most one component fragment and emits a scalar once complete.
    pub fn advance(&mut self, offset: usize, input: &[u8]) -> Result<(usize, Option<AccessorScalar>), &'static str> {
        if self.next_offset() != Some(offset) || input.is_empty() { return Err("invalid-accessor-page"); }
        let consumed = input.len().min(self.width - self.filled);
        self.bytes[self.filled..self.filled + consumed].copy_from_slice(&input[..consumed]);
        self.filled += consumed;
        if self.filled != self.width { return Ok((consumed, None)); }
        let value = match self.component_type {
            5120 => { let n = self.bytes[0] as i8; if self.normalized { (f64::from(n) / 127.0).max(-1.0) } else { f64::from(n) } },
            5121 => { let n = self.bytes[0]; if self.normalized { f64::from(n) / 255.0 } else { f64::from(n) } },
            5122 => { let n = i16::from_le_bytes([self.bytes[0], self.bytes[1]]); if self.normalized { (f64::from(n) / 32767.0).max(-1.0) } else { f64::from(n) } },
            5123 => { let n = u16::from_le_bytes([self.bytes[0], self.bytes[1]]); if self.normalized { f64::from(n) / 65535.0 } else { f64::from(n) } },
            5125 => f64::from(u32::from_le_bytes(self.bytes)),
            5126 => f64::from(f32::from_le_bytes(self.bytes)),
            _ => unreachable!(),
        };
        let scalar = AccessorScalar { element: self.element, component: self.component, value };
        self.filled = 0;
        self.component += 1;
        if self.component == self.components { self.component = 0; self.element += 1; }
        Ok((consumed, Some(scalar)))
    }
}

/// 🧮️ Source-declared geometry totals for one mesh before scene instancing or conversion.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshGeometryFootprint {
    pub mesh: usize,
    pub primitives: usize,
    pub vertices: usize,
    pub explicit_indices: usize,
    pub implicit_indices: usize,
    pub decoded_scalars: usize,
    pub source_span_bytes: usize,
}

/// 📐️ Summarizes accessor declarations without decoding payloads or estimating writer allocations.
/// Source spans are summed per attribute reference, so overlapping or shared ranges count repeatedly.
pub fn mesh_geometry_footprints(ranges: &[MeshAccessorRange]) -> Result<Vec<MeshGeometryFootprint>, &'static str> {
    use std::collections::{BTreeMap, BTreeSet};
    #[derive(Default)]
    struct Primitive { vertices: Option<usize>, indices: Option<usize>, scalars: usize, spans: usize }
    let mut seen = BTreeSet::new();
    let mut primitives: BTreeMap<(usize, usize), Primitive> = BTreeMap::new();
    for range in ranges {
        AccessorCursor::new(range)?;
        if !matches!(range.semantic.as_str(), "POSITION" | "NORMAL" | "TEXCOORD_0" | "COLOR_0" | "INDICES") || !seen.insert((range.mesh, range.primitive, range.semantic.as_str())) { return Err("invalid-mesh-footprint-attribute"); }
        let primitive = primitives.entry((range.mesh, range.primitive)).or_default();
        match range.semantic.as_str() {
            "POSITION" => primitive.vertices = Some(range.count),
            "INDICES" => primitive.indices = Some(range.count),
            _ => {}
        }
        primitive.scalars = primitive.scalars.checked_add(range.count.checked_mul(range.components).ok_or("mesh-footprint-overflow")?).ok_or("mesh-footprint-overflow")?;
        primitive.spans = primitive.spans.checked_add(range.length).ok_or("mesh-footprint-overflow")?;
    }
    for range in ranges {
        if range.semantic != "INDICES" && primitives.get(&(range.mesh, range.primitive)).and_then(|primitive| primitive.vertices) != Some(range.count) {
            return Err("invalid-mesh-footprint-count");
        }
    }
    let mut meshes: BTreeMap<usize, MeshGeometryFootprint> = BTreeMap::new();
    for ((mesh, _), primitive) in primitives {
        let vertices = primitive.vertices.ok_or("mesh-footprint-position-missing")?;
        let total = meshes.entry(mesh).or_insert_with(|| MeshGeometryFootprint { mesh, ..Default::default() });
        total.primitives = total.primitives.checked_add(1).ok_or("mesh-footprint-overflow")?;
        total.vertices = total.vertices.checked_add(vertices).ok_or("mesh-footprint-overflow")?;
        total.explicit_indices = total.explicit_indices.checked_add(primitive.indices.unwrap_or(0)).ok_or("mesh-footprint-overflow")?;
        total.implicit_indices = total.implicit_indices.checked_add(if primitive.indices.is_none() { vertices } else { 0 }).ok_or("mesh-footprint-overflow")?;
        total.decoded_scalars = total.decoded_scalars.checked_add(primitive.scalars).ok_or("mesh-footprint-overflow")?;
        total.source_span_bytes = total.source_span_bytes.checked_add(primitive.spans).ok_or("mesh-footprint-overflow")?;
    }
    Ok(meshes.into_values().collect())
}
