#[derive(Default)]
struct ViewerChildMeshes {
    parts: BTreeMap<String, ViewerChildMesh>,
    containers: BTreeMap<String, ViewerChildMesh>,
}

struct ViewerChildMesh {
    revision: [u8; 32],
    positions: Vec<f64>,
    indices: Vec<u32>,
}

fn viewer_child_meshes(document: &Nest3dSnapshot, children: &ChildContentView) -> ViewerChildMeshes {
    let mut result = ViewerChildMeshes::default();
    let convert = |slot, child| {
        let (snapshot, revision) = viewer_mesh(children, slot, child)?;
        let (vertices, triangles) = resolve_mesh_snapshot(&snapshot).ok()?;
        Some(ViewerChildMesh { revision, positions: vertices.into_iter().flatten().collect(), indices: triangles.into_iter().flatten().collect() })
    };
    for part in &document.parts {
        if let Shape3d::MeshChild { child } = &part.shape {
            if let Some(mesh) = convert("parts", child) { result.parts.insert(part.id.clone(), mesh); }
        }
    }
    for container in &document.containers {
        if let ContainerShape3d::MeshChild { child } = &container.shape {
            if let Some(mesh) = convert("containers", child) { result.containers.insert(container.id.clone(), mesh); }
        }
    }
    result
}
