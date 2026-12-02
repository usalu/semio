fn main() {
    let path = std::env::args().nth(1).expect("fixture path");
    let wire = std::fs::read_to_string(path).expect("fixture");
    let parsed = semio_framework_pack_json::from_json_str::<Vec<semio_os_infinite_world_bridge::World3dSceneMeshEntry>>(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject);
    match parsed {
        Ok(meshes) => {
            println!("decoded {} meshes", meshes.len());
            for mesh in meshes {
                println!("id={} kind={:?} named={} inline={}", mesh.id, mesh.kind, mesh.names_a_mesh(), mesh.has_inline_geometry());
            }
        }
        Err(error) => { eprintln!("decode failed: {error:?}"); std::process::exit(1); }
    }
}
