//! 🧪️ Runs the actual GLB byte cursor independently of the component runner.
extern crate self as semio_framework_value;
#[macro_export]
macro_rules! artifact_retire_leaf { ($ty:ty) => {} }

pub struct MeshData {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub paint_texture_base64: Option<String>,
}

const EMPTY_SCENE_JSON: &[u8] = b"{}";
#[path = "../../../../../../../🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs"]
mod stream;

use stream::{GlbAttachment, GlbCursor, GlbSource};

struct Source { vertices: usize, vertex: u32, triangles: usize, attachment: Vec<u8> }
impl GlbSource for Source {
    fn read_work(&self) -> u64 { 1 }
    fn valid_layout(&self) -> bool { true }
    fn vertices(&self) -> usize { self.vertices }
    fn indices(&self) -> usize { self.triangles * 3 }
    fn has_normals(&self) -> bool { true }
    fn has_uvs(&self) -> bool { true }
    fn position(&self, index: usize) -> (Option<[f32; 3]>, u64) {
        (Some(match index { 1 => [1.0, 0.0, 0.0], 0 => [0.0, 0.0, 0.0], _ => [0.0, 1.0, 0.0] }), 1)
    }
    fn normal(&self, _: usize) -> (Option<[f32; 3]>, u64) { (Some([0.0, 0.0, 1.0]), 1) }
    fn uv(&self, index: usize) -> (Option<[f32; 2]>, u64) {
        (Some(match index { 1 => [1.0, 0.0], 0 => [0.0, 0.0], _ => [0.0, 1.0] }), 1)
    }
    fn index(&self, index: usize) -> (Option<u32>, u64) { ([0, 1, self.vertex].get(index % 3).copied().filter(|_| index < self.indices()), 1) }
    fn attachment(&self) -> Option<GlbAttachment<'_>> { Some(GlbAttachment { name: "SEMIO_brep", bytes: &self.attachment }) }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let source = Source {
        vertices: args[0].parse().unwrap(),
        vertex: args[1].parse().unwrap(),
        triangles: args[4].parse().unwrap(),
        attachment: std::fs::read(&args[5]).unwrap(),
    };
    let width: usize = args[2].parse().unwrap();
    let mut cursor = if args[3] == "compact" { GlbCursor::new_compact(&source) } else { GlbCursor::new(&source) }.unwrap();
    let prepared = args.get(7).is_some_and(|mode| mode == "prepare");
    if prepared {
        assert!(cursor.total_bytes().is_none());
        let insufficient = cursor.prepare(&source, &mut [], 1, 0, 1, 4096).unwrap();
        assert_eq!((insufficient.written, insufficient.copied_bytes, insufficient.work), (0, 0, 0));
        loop {
            let turn = match cursor.prepare(&source, &mut [], 1, 4096, 1, 4096) {
                Ok(turn) => turn,
                Err(error) => { eprintln!("{}", error.reason); std::process::exit(2); }
            };
            assert_eq!(turn.written, 0);
            if turn.complete { break; }
            assert!(turn.work > 0);
        }
        let length = cursor.total_bytes().unwrap();
        let repeated = cursor.prepare(&source, &mut [], 1, 4096, 1, 4096).unwrap();
        assert!(repeated.complete);
        assert_eq!((repeated.written, repeated.copied_bytes, repeated.work), (0, 0, 0));
        assert_eq!(cursor.total_bytes(), Some(length));
    }
    let mut output = Vec::new();
    let mut fragment = vec![0; width];
    loop {
        let turn = match cursor.advance(&source, &mut [], &mut fragment, 1, 4096, 1, 4096) {
            Ok(turn) => turn,
            Err(error) => { eprintln!("{}", error.reason); std::process::exit(2); }
        };
        output.extend_from_slice(&fragment[..turn.written]);
        if turn.complete { break; }
        assert!(turn.written > 0 || turn.work > 0);
    }
    assert_eq!(cursor.total_bytes(), Some(output.len()));
    std::fs::write(&args[6], output).unwrap();
}
