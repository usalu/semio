from pathlib import Path
import json, os, subprocess
root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/preview-mesh.json'
module = root / '✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📋️preview-mesh/🦀️.rs'
generated = Path(__file__).resolve().parent / '🗑️generated'
data = json.loads(fixture.read_text(encoding='utf-8'))
def floats(values): return ','.join(repr(float(value)) for value in values)
def points(values): return ','.join('[' + floats(value) + ']' for value in values)
def ints(values): return ','.join(str(value) for value in values)
module_path = os.path.relpath(module, generated).replace(os.sep, '/')
source = f'''#[path = "{module_path}"]
mod preview_mesh;
fn main() {{
    let positions = vec![{floats(data['position'])}];
    let normals = vec![{floats(data['normal'])}];
    let indices = vec![{ints(data['index'])}];
    let mut cursor = preview_mesh::PreviewMesh::new(&positions, &normals, &indices, {data['offset']}, {data['scale']}, {str(data['zUp']).lower()}).unwrap();
    assert!(!cursor.step(&positions, &normals, &indices, 0).unwrap());
    assert_eq!(cursor.done(), 0);
    while cursor.done() < cursor.total() {{
        let before = cursor.done();
        cursor.step(&positions, &normals, &indices, 1).unwrap();
        assert_eq!(cursor.done(), before + 1);
    }}
    let (points, directions, triangles) = cursor.finish();
    assert_eq!(points, vec![{points(data['expectedPositions'])}]);
    assert_eq!(directions, vec![{points(data['expectedNormals'])}]);
    assert_eq!(triangles, vec![{ints(data['expectedIndices'])}]);
    let mut invalid = indices.clone();
    *invalid.last_mut().unwrap() = positions.len() as u32 / 3;
    let mut cursor = preview_mesh::PreviewMesh::new(&positions, &normals, &invalid, 0, 1.0, false).unwrap();
    let total = cursor.total();
    assert!(cursor.step(&positions, &normals, &invalid, total).is_err());
    let mut invalid = positions.clone();
    *invalid.last_mut().unwrap() = f32::NAN;
    let mut cursor = preview_mesh::PreviewMesh::new(&invalid, &normals, &indices, 0, 1.0, false).unwrap();
    let total = cursor.total();
    assert!(cursor.step(&invalid, &normals, &indices, total).is_err());
    let mut cursor = preview_mesh::PreviewMesh::new(&positions, &normals, &indices, u32::MAX, 1.0, false).unwrap();
    let total = cursor.total();
    assert!(cursor.step(&positions, &normals, &indices, total).is_err());
    println!("mesh fixture and budget checks passed");
}}
'''
generated.mkdir(exist_ok=True)
source_path = generated / 'preview-mesh-check.rs'
binary = generated / ('preview-mesh-check.exe' if os.name == 'nt' else 'preview-mesh-check')
source_path.write_text(source, encoding='utf-8')
subprocess.run(['rustc', '--edition=2021', '-O', str(source_path), '-o', str(binary)], check=True)
subprocess.run([str(binary)], check=True)
