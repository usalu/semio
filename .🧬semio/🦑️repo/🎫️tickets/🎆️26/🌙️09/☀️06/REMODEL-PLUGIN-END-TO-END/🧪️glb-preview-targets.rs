//! 🧊️ Runs the mesh engine cursor without a Cargo workspace rebuild.

extern crate self as semio_framework_value;

#[macro_export]
macro_rules! artifact_retire_leaf {
    ($type_name:ty) => {};
}

const EMPTY_SCENE_JSON: &[u8] = br#"{"asset":{"version":"2.0"}}"#;

struct MeshData {
    positions: Vec<f32>,
    normals: Vec<f32>,
    indices: Vec<u32>,
    uvs: Vec<f32>,
    paint_texture_base64: Option<String>,
}

#[path = "../../../../../../../🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs"]
mod stream;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os().nth(1).ok_or("expected output GLB path")?;
    let mesh = MeshData {
        positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        normals: Vec::new(),
        indices: vec![0, 1, 2],
        uvs: vec![0.0, 0.0, 1.0, 0.0, 0.0, 1.0],
        paint_texture_base64: Some("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==".into()),
    };
    let mut cursor = stream::GlbCursor::new(&mesh)?;
    let mut normal_scratch = [[0.0; 3]; 3];
    let mut bytes = Vec::new();
    loop {
        let mut page = [0; 256];
        let progress = cursor.advance(&mesh, &mut normal_scratch, &mut page, 1, usize::MAX, 1, u64::MAX).map_err(|error| error.reason)?;
        bytes.extend_from_slice(&page[..progress.written]);
        if progress.complete {
            break;
        }
    }
    std::fs::write(output, bytes)?;
    Ok(())
}
