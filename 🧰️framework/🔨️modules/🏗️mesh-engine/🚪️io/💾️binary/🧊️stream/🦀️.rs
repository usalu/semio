//! 🧊️ Incremental GLB writing over an explicitly bounded borrowed mesh source.
use std::fmt::Write;

/// 📎️ One stable named root extension whose value identifies its binary buffer view.
pub struct GlbAttachment<'a> { pub name: &'static str, pub bytes: &'a [u8] }

/// 🔎️ A stable mesh view whose individual reads have bounded cost.
pub trait GlbSource {
    fn read_work(&self) -> u64;
    fn valid_layout(&self) -> bool;
    fn vertices(&self) -> usize;
    fn indices(&self) -> usize;
    fn has_normals(&self) -> bool;
    fn has_uvs(&self) -> bool { false }
    fn attachment(&self) -> Option<GlbAttachment<'_>> { None }
    fn additional_attachment(&self) -> Option<GlbAttachment<'_>> { None }
    fn uv(&self, _: usize) -> (Option<[f32; 2]>, u64) { (None, 0) }
    /// 🖼️ Byte length of the embedded base colour texture, a PNG or a JPEG told apart by its first byte; `0` emits no material. A textured source declares UVs with `v = 0` at the bottom of the image.
    fn texture_len(&self) -> usize { 0 }
    fn texture_byte(&self, _: usize) -> (Option<u8>, u64) { (None, 0) }
    /// 🧱️ The texture bytes held contiguously from `at`, for a source that can lend them instead of decoding one at a time.
    fn texture_run(&self, _: usize) -> Option<&[u8]> { None }
    fn position(&self, vertex: usize) -> (Option<[f32; 3]>, u64);
    fn normal(&self, vertex: usize) -> (Option<[f32; 3]>, u64);
    fn index(&self, index: usize) -> (Option<u32>, u64);
}

impl GlbSource for crate::MeshData {
    fn read_work(&self) -> u64 { 1 }
    fn valid_layout(&self) -> bool { self.positions.len() % 3 == 0 && (self.uvs.is_empty() || self.uvs.len() == self.vertices() * 2) }
    fn vertices(&self) -> usize { self.positions.len() / 3 }
    fn indices(&self) -> usize { self.indices.len() }
    fn has_normals(&self) -> bool { self.normals.len() == self.positions.len() }
    fn position(&self, vertex: usize) -> (Option<[f32; 3]>, u64) { (vertex.checked_mul(3).and_then(|start| self.positions.get(start..start.checked_add(3)?)).and_then(|value| value.try_into().ok()), 1) }
    fn normal(&self, vertex: usize) -> (Option<[f32; 3]>, u64) { (vertex.checked_mul(3).and_then(|start| self.normals.get(start..start.checked_add(3)?)).and_then(|value| value.try_into().ok()), 1) }
    fn uv(&self, vertex: usize) -> (Option<[f32; 2]>, u64) { (vertex.checked_mul(2).and_then(|start| self.uvs.get(start..start.checked_add(2)?)).and_then(|value| value.try_into().ok()), 1) }
    fn has_uvs(&self) -> bool { !self.uvs.is_empty() }
    fn texture_len(&self) -> usize {
        let Some(text) = self.paint_texture_base64.as_deref().map(str::as_bytes).filter(|text| !self.uvs.is_empty() && !text.is_empty() && text.len() % 4 == 0) else { return 0 };
        text.len() / 4 * 3 - text.iter().rev().take(2).filter(|byte| **byte == b'=').count()
    }
    fn texture_byte(&self, at: usize) -> (Option<u8>, u64) {
        let value = (|| {
            let group = self.paint_texture_base64.as_deref()?.as_bytes().get(at / 3 * 4..at / 3 * 4 + 4)?;
            let mut bits = 0u32;
            for byte in group { bits = bits << 6 | u32::from(match byte { b'A'..=b'Z' => byte - b'A', b'a'..=b'z' => byte - b'a' + 26, b'0'..=b'9' => byte - b'0' + 52, b'+' => 62, b'/' => 63, b'=' => 0, _ => return None }); }
            Some((bits >> (16 - 8 * (at % 3))) as u8)
        })();
        (value, 1)
    }
    fn index(&self, index: usize) -> (Option<u32>, u64) { (self.indices.get(index).copied(), 1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MeshData;

    #[test]
    fn bounded_turns_match_independent_gltf_with_and_without_normals() {
        for supplied in [false, true] {
            let mut mesh = MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
            if supplied { mesh.compute_normals(); }
            let mut expected = mesh.clone(); if !supplied { expected.compute_normals(); }
            let mut cursor = GlbCursor::new(&mesh).unwrap(); let mut bytes = Vec::new(); let mut scratch = vec![[0.0; 3]; mesh.vertices()];
            loop {
                let mut byte = [0];
                let denied = cursor.advance(&mesh, &mut scratch, &mut byte, 0, usize::MAX, 1, u64::MAX).unwrap();
                assert_eq!((denied.written, denied.copied_bytes, denied.work), (0,0,0));
                let denied = cursor.advance(&mesh, &mut scratch, &mut byte, 1, 0, 1, u64::MAX).unwrap();
                assert_eq!((denied.written, denied.copied_bytes, denied.work), (0,0,0));
                let denied = cursor.advance(&mesh, &mut scratch, &mut byte, 1, usize::MAX, 0, u64::MAX).unwrap();
                assert_eq!((denied.written, denied.copied_bytes, denied.work), (0,0,0));
                let denied = cursor.advance(&mesh, &mut scratch, &mut byte, 1, usize::MAX, 1, 0).unwrap();
                assert_eq!((denied.written, denied.copied_bytes, denied.work), (0,0,0));
                let demand = cursor.next_copy_demand();
                let work = cursor.next_work_demand(&mesh);
                let turn = cursor.advance(&mesh, &mut scratch, &mut byte, 1, demand, 1, work).unwrap();
                assert!(turn.work <= work); if turn.written == 1 { bytes.push(byte[0]); }
                if turn.complete { break; }
            }
            assert_eq!(bytes, super::super::mesh_to_glb(&mesh).unwrap());
            let glb = gltf::Gltf::from_slice(&bytes).unwrap(); let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
            let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(glb.blob.as_deref().unwrap()));
            assert_eq!(reader.read_positions().unwrap().flatten().collect::<Vec<_>>(), expected.positions);
            assert_eq!(reader.read_normals().unwrap().flatten().collect::<Vec<_>>(), expected.normals);
            assert_eq!(reader.read_indices().unwrap().into_u32().collect::<Vec<_>>(), expected.indices);
        }
    }

    #[test]
    fn empty_scene_matches_neutral_case_and_independent_gltf() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️empty/🔣️.json")).unwrap();
        assert!(fixture["positions"].as_array().unwrap().is_empty());
        assert!(fixture["indices"].as_array().unwrap().is_empty());
        let mesh = MeshData::default();
        let mut cursor = GlbCursor::new(&mesh).unwrap();
        let mut bytes = Vec::new();
        loop {
            let mut byte = [0];
            let demand = cursor.next_copy_demand(); let work = cursor.next_work_demand(&mesh);
            let turn = cursor.advance(&mesh, &mut [], &mut byte, 1, demand, 1, work).unwrap();
            if turn.written == 1 { bytes.push(byte[0]); }
            if turn.complete { break; }
        }
        let batch = super::super::mesh_to_glb(&mesh).unwrap();
        for value in [&bytes, &batch] {
            let parsed = gltf::Gltf::from_slice(value).unwrap();
            assert!(parsed.blob.is_none());
            assert_eq!(parsed.scenes().count(), 0);
            assert_eq!(parsed.meshes().count(), 0);
            let json_len = u32::from_le_bytes(value[12..16].try_into().unwrap()) as usize;
            let document: serde_json::Value = serde_json::from_slice(&value[20..20 + json_len]).unwrap();
            assert_eq!(document, fixture["document"]);
        }
    }

    struct Attached<'a> { mesh: &'a MeshData, payload: &'a [u8] }
    impl GlbSource for Attached<'_> {
        fn read_work(&self) -> u64 { self.mesh.read_work() }
        fn valid_layout(&self) -> bool { self.mesh.valid_layout() }
        fn vertices(&self) -> usize { self.mesh.vertices() }
        fn indices(&self) -> usize { self.mesh.indices() }
        fn has_normals(&self) -> bool { self.mesh.has_normals() }
        fn has_uvs(&self) -> bool { self.mesh.has_uvs() }
        fn position(&self, i: usize) -> (Option<[f32;3]>,u64) { self.mesh.position(i) }
        fn normal(&self, i: usize) -> (Option<[f32;3]>,u64) { self.mesh.normal(i) }
        fn uv(&self, i: usize) -> (Option<[f32;2]>,u64) { self.mesh.uv(i) }
        fn index(&self, i: usize) -> (Option<u32>,u64) { self.mesh.index(i) }
        fn attachment(&self) -> Option<GlbAttachment<'_>> { Some(GlbAttachment { name: "SEMIO_brep", bytes: self.payload }) }
    }

    #[test]
    fn bounded_brep_attachment_is_a_gltf_buffer_view() {
        let mesh = MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
        let payload = include_bytes!("🧪️tests/🧫️brep/🔣️.json");
        let source = Attached { mesh: &mesh, payload };
        let mut cursor = GlbCursor::new(&source).unwrap(); let mut scratch=vec![[0.0;3];3]; let mut bytes=Vec::new();
        loop {
            let mut byte=[0]; let demand=cursor.next_copy_demand(); let work=cursor.next_work_demand(&source);
            let turn=cursor.advance(&source,&mut scratch,&mut byte,1,demand,1,work).unwrap();
            if turn.written == 1 { bytes.push(byte[0]); }
            if turn.complete { break; }
        }
        let parsed=gltf::Gltf::from_slice(&bytes).unwrap();
        assert_eq!(parsed.meshes().count(),1);
        let n=u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value=serde_json::from_slice(&bytes[20..20+n]).unwrap();
        assert_eq!(json["extensionsUsed"][0], "SEMIO_brep");
        let index=json["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
        let view=&json["bufferViews"][index]; let offset=view["byteOffset"].as_u64().unwrap() as usize; let length=view["byteLength"].as_u64().unwrap() as usize;
        assert_eq!(&parsed.blob.unwrap()[offset..offset+length],payload);
        let recovered = super::super::glb_document::embedded_attachment(&bytes, "SEMIO_brep", payload.len()).unwrap().unwrap();
        assert_eq!(recovered, payload);
        assert!(bytes.as_ptr_range().contains(&recovered.as_ptr()));
        assert!(super::super::glb_document::embedded_attachment(&bytes, "MISSING_extension", payload.len()).unwrap().is_none());
        assert!(super::super::glb_document::embedded_attachment(&bytes, "SEMIO_brep", payload.len() - 1).is_err());
        assert!(super::super::glb_document::embedded_attachment(&bytes[..bytes.len() - 1], "SEMIO_brep", payload.len()).is_err());

    }

    struct Paired<'a> { first: Attached<'a>, second: &'a [u8] }
    impl GlbSource for Paired<'_> {
        fn read_work(&self) -> u64 { self.first.read_work() }
        fn valid_layout(&self) -> bool { self.first.valid_layout() }
        fn vertices(&self) -> usize { self.first.vertices() }
        fn indices(&self) -> usize { self.first.indices() }
        fn has_normals(&self) -> bool { self.first.has_normals() }
        fn position(&self, i: usize) -> (Option<[f32;3]>,u64) { self.first.position(i) }
        fn normal(&self, i: usize) -> (Option<[f32;3]>,u64) { self.first.normal(i) }
        fn index(&self, i: usize) -> (Option<u32>,u64) { self.first.index(i) }
        fn attachment(&self) -> Option<GlbAttachment<'_>> { self.first.attachment() }
        fn additional_attachment(&self) -> Option<GlbAttachment<'_>> { Some(GlbAttachment { name: "SEMIO_brep_topology", bytes: self.second }) }
    }

    #[test]
    fn two_bounded_attachments_have_distinct_aligned_exact_views() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️dual-attachment.json")).unwrap();
        let values = |key: &str| fixture[key].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let first = values("first"); let second = values("second");
        let mesh = MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
        let source = Paired { first: Attached { mesh: &mesh, payload: &first }, second: &second };
        let mut cursor = GlbCursor::new(&source).unwrap(); let mut scratch=vec![[0.0;3];3]; let mut bytes=Vec::new();
        loop { let mut byte=[0]; let demand=cursor.next_copy_demand(); let work=cursor.next_work_demand(&source); let turn=cursor.advance(&source,&mut scratch,&mut byte,1,demand,1,work).unwrap(); if turn.written == 1 { bytes.push(byte[0]); } if turn.complete { break; } }
        let glb=gltf::Gltf::from_slice(&bytes).unwrap();
        let n=u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let json:serde_json::Value=serde_json::from_slice(&bytes[20..20+n]).unwrap();
        let view = |name: &str| { let index=json["extensions"][name]["bufferView"].as_u64().unwrap() as usize; let row=&json["bufferViews"][index]; (row["byteOffset"].as_u64().unwrap() as usize,row["byteLength"].as_u64().unwrap() as usize) };
        let (a,alen)=view("SEMIO_brep"); let (b,blen)=view("SEMIO_brep_topology"); let blob=glb.blob.unwrap();
        assert_eq!(&blob[a..a+alen],first); assert_eq!(&blob[b..b+blen],second);
        assert_eq!(b,(a+alen+3)&!3); assert_eq!(b%4,0); assert!(blob[a+alen..b].iter().all(|byte| *byte == 0));
        assert_eq!(super::super::glb_document::embedded_attachment(&bytes,"SEMIO_brep",first.len()).unwrap().unwrap(),first);
        assert_eq!(super::super::glb_document::embedded_attachment(&bytes,"SEMIO_brep_topology",second.len()).unwrap().unwrap(),second);
        let mut cursor=GlbCursor::new(&source).unwrap();
        let other=vec![9;second.len()]; let changed=Paired { first: Attached { mesh: &mesh, payload: &first }, second: &other };
        let mut output=[0]; let mut normals=vec![[0.0;3];3];
        assert!(cursor.advance(&changed,&mut normals,&mut output,1,usize::MAX,1,u64::MAX).is_err());
    }

    #[test]
    fn brep_attachment_refuses_invalid_length_and_changed_source() {
        let mesh = MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
        assert!(GlbCursor::new(&Attached { mesh: &mesh, payload: &[] }).is_err());
        assert!(GlbCursor::new(&Attached { mesh: &mesh, payload: &vec![0;262145] }).is_err());
        let mut cursor=GlbCursor::new(&Attached { mesh: &mesh, payload: &[1] }).unwrap();
        let mut output=[0]; let mut normals=vec![[0.0;3];3];
        assert!(cursor.advance(&Attached { mesh: &mesh, payload: &[1,2] },&mut normals,&mut output,1,usize::MAX,1,u64::MAX).is_err());
    }

    #[test]
    fn textured_mesh_embeds_its_png_as_the_base_colour_of_one_material() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️textured/🔣️.json")).unwrap();
        let floats = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect::<Vec<_>>();
        let indices = fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
        let text = fixture["textureBase64"].as_str().unwrap();
        let mesh = MeshData { positions: floats("positions"), indices, uvs: floats("uvs"), paint_texture_base64: Some(text.into()), ..Default::default() };
        let bytes = super::super::mesh_to_glb(&mesh).unwrap();
        let glb = gltf::Gltf::from_slice(&bytes).unwrap();
        let blob = glb.blob.as_deref().unwrap();
        let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
        let texture = primitive.material().pbr_metallic_roughness().base_color_texture().unwrap().texture();
        let gltf::image::Source::View { view, mime_type } = texture.source().source() else { panic!("embedded image") };
        assert_eq!(mime_type, "image/png");
        assert_eq!(&blob[view.offset()..view.offset() + view.length()], semio_framework_io_base64::base64_standard_decode(text).unwrap());
        let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(blob));
        let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0).unwrap().into_f32().collect();
        assert_eq!(serde_json::json!(uvs), serde_json::json!(fixture["gltfUvs"].as_array().unwrap().iter().map(|uv| [uv[0].as_f64().unwrap(), uv[1].as_f64().unwrap()]).collect::<Vec<_>>()));
    }

    /// 🧵️ A flat grid of `side` by `side` cells, two triangles each.
    fn grid(side: u32) -> MeshData {
        let positions = (0..=side).flat_map(|y| (0..=side).flat_map(move |x| [x as f32, y as f32, 0.0])).collect();
        let indices = (0..side).flat_map(|y| (0..side).flat_map(move |x| { let at = y * (side + 1) + x; [at, at + 1, at + side + 2, at, at + side + 2, at + side + 1] })).collect();
        MeshData { positions, indices, ..Default::default() }
    }

    /// 🔁️ Drives a cursor with a `width`-byte destination and `fuel` per call, returning the bytes and the calls.
    fn drive(mesh: &MeshData, width: usize, fuel: u64) -> (Vec<u8>, usize, usize) {
        let mut cursor = GlbCursor::new(mesh).unwrap();
        let mut normals = vec![[0.0; 3]; mesh.positions.len() / 3];
        let (mut bytes, mut page, mut calls) = (Vec::new(), vec![0; width], 0);
        loop {
            let demand = cursor.next_work_demand(mesh);
            let turn = cursor.advance(mesh, &mut normals, &mut page, 1, usize::MAX, 1, fuel.max(demand)).unwrap();
            calls += 1;
            bytes.extend_from_slice(&page[..turn.written]);
            if turn.complete { return (bytes, calls, cursor.total_bytes().unwrap()); }
        }
    }

    #[test]
    fn bulk_turns_write_the_bytes_of_single_byte_turns() {
        let mesh = grid(9);
        let (single, _, total) = drive(&mesh, 1, 1);
        assert_eq!(single.len(), total);
        for (width, fuel) in [(3, 7), (4096, 4096), (65_536, u64::MAX)] { assert_eq!(drive(&mesh, width, fuel).0, single, "{width} {fuel}"); }
        let glb = gltf::Gltf::from_slice(&single).unwrap();
        let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
        let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(glb.blob.as_deref().unwrap()));
        assert_eq!(reader.read_indices().unwrap().into_u32().collect::<Vec<_>>(), mesh.indices);
    }

    #[test]
    fn a_150_thousand_triangle_mesh_takes_a_bounded_number_of_page_turns() {
        let mesh = grid(274);
        assert!(mesh.indices.len() / 3 >= 150_000);
        let (bytes, calls, total) = drive(&mesh, 4096, 4096);
        assert_eq!(bytes.len(), total);
        assert!(calls <= 6_000, "{calls}");
    }

    #[test]
    fn rejects_trailing_position_components() {
        let mesh = MeshData { positions: vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0,9.0], indices: vec![0,1,2], ..Default::default() };
        assert!(GlbCursor::new(&mesh).is_err());
        assert!(super::super::mesh_to_glb(&mesh).is_err());
    }

    #[test]
    fn generated_normals_remain_unit_length_for_large_finite_geometry() {
        let mesh = MeshData { positions: vec![0.0,0.0,0.0,1e20,0.0,0.0,0.0,1.0,0.0], indices: vec![0,1,2], ..Default::default() };
        let mut cursor = GlbCursor::new(&mesh).unwrap();
        let mut normals = vec![[0.0; 3]; 3];
        let mut bytes = Vec::new();
        loop {
            let mut byte = [0];
            let demand = cursor.next_copy_demand();
            let work = cursor.next_work_demand(&mesh);
            let turn = cursor.advance(&mesh, &mut normals, &mut byte, 1, demand, 1, work).unwrap();
            if turn.written == 1 { bytes.push(byte[0]); }
            if turn.complete { break; }
        }
        let glb = gltf::Gltf::from_slice(&bytes).unwrap();
        let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
        let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(glb.blob.as_deref().unwrap()));
        for normal in reader.read_normals().unwrap() { assert_eq!(normal, [0.0, 0.0, 1.0]); }
    }
}

/// 🧮️ Cursor state bytes one turn moves besides the bytes it writes.
const TURN_BYTES: usize = 41;

/// 🧾️ One bounded cursor turn; a zero-length destination refuses the turn unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlbTurn { pub written: usize, pub copied_bytes: usize, pub complete: bool, pub work: u64 }

/// ⚠️ A refusal retaining the source work already observed by its turn.
#[derive(Debug)]
pub struct GlbFailure { pub reason: &'static str, pub work: u64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage { Positions, Indices, Normals, ClearNormals, AccumulateNormals, NormalizeNormals, Header, PositionBytes, NormalBytes, IndexBytes, IndexPadding, UvBytes, AttachmentBytes, TextureBytes, Done }

#[derive(Clone, Copy)]
enum IndexFormat { Byte = 1, Short = 2, Word = 4 }
impl IndexFormat {
    fn compact(vertices: usize) -> Self {
        match vertices {
            0..=255 => Self::Byte,
            256..=65_535 => Self::Short,
            _ => Self::Word,
        }
    }

    fn component_type(self) -> u16 {
        match self { Self::Byte => 5121, Self::Short => 5123, Self::Word => 5125 }
    }
}

/// 🧭️ An allocation-free cursor; each funded turn inspects elements and writes bytes until its destination or its grant is spent.
pub struct GlbCursor {
    vertices: usize, indices: usize, index_format: IndexFormat, supplied_normals: bool, uvs: bool, attachment: Option<(&'static str, usize)>, additional: Option<(&'static str, usize)>, attachment_address: Option<usize>, additional_address: Option<usize>, attachment_slot: u8, texture: usize, jpeg: bool, stage: Stage, at: usize,
    min: [f32; 3], max: [f32; 3], header: [u8; 2048], header_len: usize,
    word: [u8; 12], word_len: usize, word_at: usize,
}

semio_framework_value::artifact_retire_leaf!(GlbCursor);

struct FixedText<'a> { bytes: &'a mut [u8], len: usize }
impl Write for FixedText<'_> {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let end = self.len.checked_add(value.len()).ok_or(std::fmt::Error)?;
        let target = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        target.copy_from_slice(value.as_bytes()); self.len = end; Ok(())
    }
}

impl GlbCursor {
    /// 🌱️ Captures only dimensions; no source element is read or copied during construction.
    pub fn new(source: &impl GlbSource) -> Result<Self, &'static str> {
        Self::with_index_format(source, IndexFormat::Word)
    }

    /// 🗜️ Chooses the narrowest unsigned index type that can address every vertex without using the reserved restart index.
    pub fn new_compact(source: &impl GlbSource) -> Result<Self, &'static str> {
        Self::with_index_format(source, IndexFormat::compact(source.vertices()))
    }

    fn with_index_format(source: &impl GlbSource, index_format: IndexFormat) -> Result<Self, &'static str> {
        let vertices = source.vertices(); let indices = source.indices(); let first = source.attachment(); let second = source.additional_attachment();
        let attachment = first.as_ref().map(|value| (value.name, value.bytes.len()));
        let additional = second.as_ref().map(|value| (value.name, value.bytes.len()));
        let attachment_address = first.as_ref().map(|value| value.bytes.as_ptr() as usize);
        let additional_address = second.as_ref().map(|value| value.bytes.as_ptr() as usize);
        let invalid = |(name, len): (&str, usize)| name.is_empty() || name.len() > 64 || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') || len == 0 || len > 262_144 || vertices == 0;
        if attachment.is_some_and(invalid) || additional.is_some_and(invalid) || additional.is_some() && attachment.is_none() || attachment.zip(additional).is_some_and(|(a,b)| a.0 == b.0) { return Err("invalid GLB attachment"); }
        let texture = source.texture_len();
        if texture != 0 && (vertices == 0 || !source.has_uvs()) { return Err("invalid GLB texture"); }
        if !source.valid_layout() || (vertices == 0) != (indices == 0) || indices % 3 != 0 || vertices > u32::MAX as usize || indices > u32::MAX as usize { return Err("invalid GLB mesh dimensions"); }
        let jpeg = texture != 0 && source.texture_byte(0).0 == Some(0xFF);
        Ok(Self { jpeg, vertices, indices, index_format, supplied_normals: source.has_normals(), uvs: source.has_uvs(), attachment, additional, attachment_address, additional_address, attachment_slot: 0, texture, stage: if vertices == 0 { Stage::Header } else { Stage::Positions }, at: 0, min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3], header: [0; 2048], header_len: 0, word: [0; 12], word_len: 0, word_at: 0 })
    }

    fn index_padding(&self) -> usize { (4 - (self.indices % 4) * self.index_format as usize % 4) % 4 }

    fn after_indices(&self) -> Stage { if self.uvs { Stage::UvBytes } else { self.after_uvs() } }

    fn after_uvs(&self) -> Stage { if self.attachment.is_some() { Stage::AttachmentBytes } else if self.texture != 0 { Stage::TextureBytes } else { Stage::Done } }

    fn read<T>(source: &impl GlbSource, result: (Option<T>, u64), work: &mut u64) -> Result<T, &'static str> {
        *work = work.saturating_add(result.1);
        if result.1 > source.read_work() { return Err("GLB source exceeded its work quote"); }
        result.0.ok_or("missing GLB source value")
    }

    fn vertex(source: &impl GlbSource, index: usize, work: &mut u64) -> Result<[f32; 3], &'static str> {
        let value = Self::read(source, source.position(index), work)?;
        if !value.iter().all(|v| v.is_finite()) { return Err("non-finite GLB position"); } Ok(value)
    }

    fn build_header(&mut self) -> Result<(), &'static str> {
        if self.vertices == 0 {
            let json = super::EMPTY_SCENE_JSON; let json_len = (json.len() + 3) & !3; let end = 20 + json_len;
            self.header[..4].copy_from_slice(b"glTF"); self.header[4..8].copy_from_slice(&2u32.to_le_bytes()); self.header[8..12].copy_from_slice(&(end as u32).to_le_bytes());
            self.header[12..16].copy_from_slice(&(json_len as u32).to_le_bytes()); self.header[16..20].copy_from_slice(b"JSON"); self.header[20..20 + json.len()].copy_from_slice(json); self.header[20 + json.len()..end].fill(b' '); self.header_len = end; return Ok(());
        }
        let position_bytes = self.vertices.checked_mul(12).ok_or("GLB length overflow")?;
        let index_bytes = self.indices.checked_mul(self.index_format as usize).ok_or("GLB length overflow")?;
        let component_type = self.index_format.component_type();
        let uv_start = position_bytes.checked_mul(2).and_then(|n| n.checked_add(index_bytes)).and_then(|n| n.checked_add(self.index_padding())).ok_or("GLB length overflow")?;
        let uv_bytes = if self.uvs { self.vertices.checked_mul(8).ok_or("GLB length overflow")? } else { 0 };
        let brep_start = uv_start.checked_add(uv_bytes).ok_or("GLB length overflow")?;
        let first_end = brep_start.checked_add(self.attachment.map_or(0, |(_, len)| len)).ok_or("GLB length overflow")?;
        let additional_start = if self.additional.is_some() { first_end.checked_add(3).ok_or("GLB length overflow")? & !3 } else { first_end };
        let attachment_end = additional_start.checked_add(self.additional.map_or(0, |(_, len)| len)).ok_or("GLB length overflow")?;
        let texture_start = if self.texture == 0 { attachment_end } else { attachment_end.checked_add(3).ok_or("GLB length overflow")? & !3 };
        let binary = texture_start.checked_add(self.texture).ok_or("GLB length overflow")?;
        let binary_padded = binary.checked_add(3).ok_or("GLB length overflow")? & !3;
        let mut header = [0u8; 2048];
        let mut text = FixedText { bytes: &mut header[20..], len: 0 };
        (|| -> std::fmt::Result {
            let texcoord = if self.uvs { ",\"TEXCOORD_0\":3" } else { "" };
            let material = if self.texture != 0 { ",\"material\":0" } else { "" };
            write!(text, "{{\"asset\":{{\"version\":\"2.0\"}},\"scene\":0,\"scenes\":[{{\"nodes\":[0]}}],\"nodes\":[{{\"mesh\":0}}],\"meshes\":[{{\"primitives\":[{{\"attributes\":{{\"POSITION\":0,\"NORMAL\":1{texcoord}}},\"indices\":2{material},\"mode\":4}}]}}],")?;
            let image = if self.jpeg { "jpeg" } else { "png" };
            if self.texture != 0 { write!(text, "\"materials\":[{{\"pbrMetallicRoughness\":{{\"baseColorTexture\":{{\"index\":0}},\"metallicFactor\":0,\"roughnessFactor\":1}},\"doubleSided\":true}}],\"textures\":[{{\"source\":0}}],\"images\":[{{\"mimeType\":\"image/{image}\",\"bufferView\":{}}}],", 3 + usize::from(self.uvs) + usize::from(self.attachment.is_some()) + usize::from(self.additional.is_some()))?; }
            write!(text, "\"accessors\":[{{\"bufferView\":0,\"componentType\":5126,\"count\":{},\"type\":\"VEC3\",\"min\":[{},{},{}],\"max\":[{},{},{}]}},{{\"bufferView\":1,\"componentType\":5126,\"count\":{},\"type\":\"VEC3\"}},{{\"bufferView\":2,\"componentType\":{component_type},\"count\":{},\"type\":\"SCALAR\"}}", self.vertices, self.min[0], self.min[1], self.min[2], self.max[0], self.max[1], self.max[2], self.vertices, self.indices)?;
            if self.uvs { write!(text, ",{{\"bufferView\":3,\"componentType\":5126,\"count\":{},\"type\":\"VEC2\"}}", self.vertices)?; }
            write!(text, "],\"bufferViews\":[{{\"buffer\":0,\"byteOffset\":0,\"byteLength\":{position_bytes}}},{{\"buffer\":0,\"byteOffset\":{position_bytes},\"byteLength\":{position_bytes}}},{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{index_bytes}}}", position_bytes * 2)?;
            if self.uvs { write!(text, ",{{\"buffer\":0,\"byteOffset\":{uv_start},\"byteLength\":{uv_bytes}}}")?; }
            if let Some((_, len)) = self.attachment { write!(text, ",{{\"buffer\":0,\"byteOffset\":{brep_start},\"byteLength\":{len}}}")?; }
            if let Some((_, len)) = self.additional { write!(text, ",{{\"buffer\":0,\"byteOffset\":{additional_start},\"byteLength\":{len}}}")?; }
            if self.texture != 0 { write!(text, ",{{\"buffer\":0,\"byteOffset\":{texture_start},\"byteLength\":{}}}", self.texture)?; }
            write!(text, "],\"buffers\":[{{\"byteLength\":{binary}}}]")?;
            if let Some((name, _)) = self.attachment {
                write!(text, ",\"extensionsUsed\":[\"{name}\"")?;
                if let Some((other, _)) = self.additional { write!(text, ",\"{other}\"")?; }
                write!(text, "],\"extensions\":{{\"{name}\":{{\"bufferView\":{}}}", 3 + usize::from(self.uvs))?;
                if let Some((other, _)) = self.additional { write!(text, ",\"{other}\":{{\"bufferView\":{}}}", 4 + usize::from(self.uvs))?; }
                write!(text, "}}")?;
            }
            write!(text, "}}")
        })().map_err(|_| "GLB header exceeds fixed bound")?;
        let json_len = (text.len + 3) & !3; drop(text);
        let end = 20usize.checked_add(json_len).ok_or("GLB length overflow")?;
        if end + 8 > header.len() { return Err("GLB header exceeds fixed bound"); }
        for byte in &mut header[20..end] { if *byte == 0 { *byte = b' '; } }
        let total = u32::try_from(end.checked_add(8).and_then(|n| n.checked_add(binary_padded)).ok_or("GLB length overflow")?).map_err(|_| "GLB length overflow")?;
        header[..4].copy_from_slice(b"glTF"); header[4..8].copy_from_slice(&2u32.to_le_bytes()); header[8..12].copy_from_slice(&total.to_le_bytes());
        header[12..16].copy_from_slice(&(json_len as u32).to_le_bytes()); header[16..20].copy_from_slice(b"JSON");
        header[end..end + 4].copy_from_slice(&(binary_padded as u32).to_le_bytes()); header[end + 4..end + 8].copy_from_slice(b"BIN\0");
        self.header_len = end + 8; self.header[..self.header_len].copy_from_slice(&header[..self.header_len]); Ok(())
    }

    fn load_vector<const N: usize>(&mut self, value: [f32; N]) { for (index, part) in value.iter().enumerate() { self.word[index * 4..index * 4 + 4].copy_from_slice(&part.to_le_bytes()); } self.word_len = N * 4; self.word_at = 0; }

    /// ⚖️ The whole file's byte length, known once the header is built.
    pub fn total_bytes(&self) -> Option<usize> { (self.header_len != 0).then(|| u32::from_le_bytes([self.header[8], self.header[9], self.header[10], self.header[11]]) as usize) }

    /// 📏️ Quotes the maximum copied bytes for the next turn.
    pub fn next_copy_demand(&self) -> usize { match self.stage { Stage::Header if self.header_len == 0 => self.header.len() + TURN_BYTES + 1, Stage::Done => 0, _ => TURN_BYTES + 1 } }

    /// ⛽️ Quotes the next turn's maximum primitive work.
    pub fn next_work_demand(&self, source: &impl GlbSource) -> u64 { let read = source.read_work(); match self.stage { Stage::Header if self.header_len == 0 => 4096, Stage::AccumulateNormals => read.saturating_mul(6).saturating_add(64), Stage::NormalizeNormals => 32, Stage::Positions | Stage::Normals => read.saturating_add(4), Stage::PositionBytes | Stage::NormalBytes | Stage::UvBytes if self.word_len == 0 => read.saturating_add(4), Stage::Indices => read.saturating_add(1), Stage::IndexBytes if self.word_len == 0 => read.saturating_add(2), Stage::TextureBytes => read.saturating_add(1), Stage::Done => 0, _ => 1 } }

    /// ⏭️ Advances while the destination has room and the next step's quote is funded, without allocating. The bytes written do not depend on how the grants split the turns.
    pub fn advance(&mut self, source: &impl GlbSource, normals: &mut [[f32; 3]], output: &mut [u8], items: usize, copy_bytes: usize, depth: usize, fuel: u64) -> Result<GlbTurn, GlbFailure> {
        self.drive(source, normals, output, items, copy_bytes, depth, fuel, false)
    }

    /// 📦️ Validates the source and computes the exact GLB extent without emitting any bytes. Completion means the header is ready.
    pub fn prepare(&mut self, source: &impl GlbSource, normals: &mut [[f32; 3]], items: usize, copy_bytes: usize, depth: usize, fuel: u64) -> Result<GlbTurn, GlbFailure> {
        self.drive(source, normals, &mut [], items, copy_bytes, depth, fuel, true)
    }

    fn drive(&mut self, source: &impl GlbSource, normals: &mut [[f32; 3]], output: &mut [u8], items: usize, copy_bytes: usize, depth: usize, fuel: u64, prepare: bool) -> Result<GlbTurn, GlbFailure> {
        let complete = |cursor: &Self| if prepare { cursor.header_len != 0 } else { cursor.stage == Stage::Done };
        if (!prepare && output.is_empty()) || items == 0 || depth == 0 || copy_bytes < self.next_copy_demand() || fuel < self.next_work_demand(source) || complete(self) {
            return Ok(GlbTurn { written: 0, copied_bytes: 0, complete: complete(self), work: 0 });
        }
        if !source.valid_layout() || source.vertices() != self.vertices || source.indices() != self.indices || source.has_normals() != self.supplied_normals || source.has_uvs() != self.uvs || source.attachment().map(|value| (value.name, value.bytes.len())) != self.attachment || source.additional_attachment().map(|value| (value.name, value.bytes.len())) != self.additional || source.attachment().map(|value| value.bytes.as_ptr() as usize) != self.attachment_address || source.additional_attachment().map(|value| value.bytes.as_ptr() as usize) != self.additional_address || source.texture_len() != self.texture || (!self.supplied_normals && normals.len() != self.vertices) { return Err(GlbFailure { reason: "GLB source dimensions or normal storage changed", work: 1 }); }
        let (mut written, mut work, mut overhead) = (0, 0u64, TURN_BYTES);
        loop {
            let room = output.len().min(copy_bytes - overhead) - written;
            if (!prepare && room == 0) || complete(self) || fuel - work < self.next_work_demand(source) || (self.stage == Stage::Header && self.header_len == 0 && copy_bytes - overhead - written < self.header.len()) { break; }
            let building = self.stage == Stage::Header && self.header_len == 0;
            let turn = self.step(source, normals, &mut output[written..written + room]).map_err(|failure| GlbFailure { reason: failure.reason, work: work.saturating_add(failure.work) })?;
            written += turn.0;
            work = work.saturating_add(turn.1);
            if building { overhead += self.header_len; }
        }
        Ok(GlbTurn { written, copied_bytes: overhead + written, complete: complete(self), work })
    }

    fn step(&mut self, source: &impl GlbSource, normals: &mut [[f32; 3]], output: &mut [u8]) -> Result<(usize, u64), GlbFailure> {
        let mut observed = 0; let mut work = match self.stage { Stage::Header if self.header_len == 0 => 0, Stage::AccumulateNormals => 64, Stage::NormalizeNormals => 32, Stage::Positions | Stage::Normals => 4, Stage::PositionBytes | Stage::NormalBytes | Stage::UvBytes if self.word_len == 0 => 4, Stage::IndexBytes if self.word_len == 0 => 2, _ => 1 }; let mut written = 0;
        let result = (|| -> Result<(), &'static str> { match self.stage {
            Stage::Positions => { let p = Self::vertex(source, self.at, &mut observed)?; for axis in 0..3 { self.min[axis] = self.min[axis].min(p[axis]); self.max[axis] = self.max[axis].max(p[axis]); } self.at += 1; if self.at == self.vertices { self.at = 0; self.stage = Stage::Indices; } }
            Stage::Indices => { if Self::read(source, source.index(self.at), &mut observed)? as usize >= self.vertices { return Err("invalid GLB index"); } self.at += 1; if self.at == self.indices { self.at = 0; self.stage = if self.supplied_normals { Stage::Normals } else { Stage::ClearNormals }; } }
            Stage::Normals => { let n = Self::read(source, source.normal(self.at), &mut observed)?; if !n.iter().all(|v| v.is_finite()) { return Err("non-finite GLB normal"); } self.at += 1; if self.at == self.vertices { self.at = 0; self.stage = Stage::Header; } }
            Stage::Header => {
                if self.header_len == 0 { self.build_header()?; work = (self.header_len * 2) as u64; }
                else {
                    written = output.len().min(self.header_len - self.at); output[..written].copy_from_slice(&self.header[self.at..self.at + written]); self.at += written; work += written as u64 / 64;
                    if self.at == self.header_len { self.at = 0; self.stage = if self.vertices == 0 { Stage::Done } else { Stage::PositionBytes }; }
                }
            }
            Stage::ClearNormals => { normals[self.at] = [0.0; 3]; self.at += 1; if self.at == self.vertices { self.at = 0; self.stage = Stage::AccumulateNormals; } }
            Stage::AccumulateNormals => { let ids = [Self::read(source,source.index(self.at),&mut observed)?, Self::read(source,source.index(self.at + 1),&mut observed)?, Self::read(source,source.index(self.at + 2),&mut observed)?]; if ids.iter().any(|id| *id as usize >= self.vertices) { return Err("invalid GLB index"); } let a = Self::vertex(source, ids[0] as usize, &mut observed)?; let b = Self::vertex(source, ids[1] as usize, &mut observed)?; let c = Self::vertex(source, ids[2] as usize, &mut observed)?; let x = [b[0]-a[0],b[1]-a[1],b[2]-a[2]]; let y = [c[0]-a[0],c[1]-a[1],c[2]-a[2]]; let n = [x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]]; let mut values = ids.map(|id| normals[id as usize]); for index in 0..3 { for axis in 0..3 { values[index][axis] += n[axis]; } if !values[index].iter().all(|v| v.is_finite()) { return Err("non-finite generated GLB normal"); } for next in index+1..3 { if ids[next] == ids[index] { values[next] = values[index]; } } } for index in 0..3 { normals[ids[index] as usize] = values[index]; } self.at += 3; if self.at == self.indices { self.at = 0; self.stage = Stage::NormalizeNormals; } }
            Stage::NormalizeNormals => { let value = normals[self.at]; if !value.iter().all(|v| v.is_finite()) { return Err("non-finite generated GLB normal"); } let scale = value.iter().fold(0.0f32, |maximum, v| maximum.max(v.abs())); let scaled = if scale > 0.0 { value.map(|v| v / scale) } else { value }; let length = scaled.iter().map(|v| v*v).sum::<f32>().sqrt(); normals[self.at] = if length > 0.0 && scale > 1e-8 / length { scaled.map(|v| v / length) } else { value }; self.at += 1; if self.at == self.vertices { self.at = 0; self.stage = Stage::Header; } }
            Stage::PositionBytes => { if self.word_len == 0 { self.load_vector(Self::vertex(source, self.at, &mut observed)?); } written = self.emit_word(output); if self.word_len == 0 { self.finish_element(self.vertices, Stage::NormalBytes); } }
            Stage::NormalBytes => { if self.word_len == 0 { let value = if self.supplied_normals { Self::read(source,source.normal(self.at),&mut observed)? } else { normals[self.at] }; self.load_vector(value); } written = self.emit_word(output); if self.word_len == 0 { self.finish_element(self.vertices, Stage::IndexBytes); } }
            Stage::IndexBytes => {
                if self.word_len == 0 {
                    let index = Self::read(source, source.index(self.at), &mut observed)?;
                    if index as usize >= self.vertices { return Err("invalid GLB index"); }
                    self.word_len = self.index_format as usize;
                    self.word[..self.word_len].copy_from_slice(&index.to_le_bytes()[..self.word_len]);
                    self.word_at = 0;
                }
                written = self.emit_word(output);
                if self.word_len == 0 {
                    let next = if self.index_padding() == 0 { self.after_indices() } else { Stage::IndexPadding };
                    self.finish_element(self.indices, next);
                }
            }
            Stage::IndexPadding => {
                let padding = self.index_padding();
                written = output.len().min(padding - self.at);
                output[..written].fill(0);
                self.at += written;
                if self.at == padding { self.at = 0; self.stage = self.after_indices(); }
            }
            Stage::UvBytes => {
                if self.word_len == 0 {
                    let mut uv = Self::read(source, source.uv(self.at), &mut observed)?;
                    if self.texture != 0 { uv[1] = 1.0 - uv[1]; }
                    if !uv.iter().all(|value| value.is_finite()) { return Err("non-finite GLB UV"); }
                    self.load_vector(uv);
                }
                written = self.emit_word(output);
                if self.word_len == 0 { let next = self.after_uvs(); self.finish_element(self.vertices, next); }
            }
            Stage::AttachmentBytes => {
                let payload = if self.attachment_slot == 0 { source.attachment() } else { source.additional_attachment() }.ok_or("GLB attachment disappeared")?.bytes;
                let padded = (payload.len() + 3) & !3;
                written = output.len().min(padded - self.at);
                let held = payload.len().saturating_sub(self.at).min(written);
                output[..held].copy_from_slice(&payload[payload.len().min(self.at)..][..held]); output[held..written].fill(0); self.at += written; work += written as u64 / 64;
                if self.at == padded {
                    self.at = 0;
                    if self.attachment_slot == 0 && self.additional.is_some() { self.attachment_slot = 1; }
                    else { self.stage = if self.texture == 0 { Stage::Done } else { Stage::TextureBytes }; }
                }
            }
            Stage::TextureBytes => {
                let padded = (self.texture + 3) & !3;
                if self.at >= self.texture { written = output.len().min(padded - self.at); output[..written].fill(0); }
                else if let Some(run) = source.texture_run(self.at).filter(|run| !run.is_empty()) { written = output.len().min(run.len()).min(self.texture - self.at); output[..written].copy_from_slice(&run[..written]); work += written as u64 / 64; }
                else { output[0] = Self::read(source, source.texture_byte(self.at), &mut observed)?; written = 1; }
                self.at += written;
                if self.at == padded { self.stage = Stage::Done; }
            }
            Stage::Done => unreachable!(),
        } Ok(()) })();
        work = work.saturating_add(observed);
        result.map_err(|reason| GlbFailure { reason, work })?;
        Ok((written, work))
    }

    fn emit_word(&mut self, output: &mut [u8]) -> usize {
        let count = output.len().min(self.word_len - self.word_at);
        output[..count].copy_from_slice(&self.word[self.word_at..self.word_at + count]);
        self.word_at += count;
        if self.word_at == self.word_len { self.word_len = 0; }
        count
    }

    fn finish_element(&mut self, count: usize, next: Stage) {
        self.at += 1;
        if self.at == count { self.at = 0; self.stage = next; }
    }
}
