use semio_framework_3d_brep_representation::topology::Body;
fn main() {
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&path).unwrap();
        let mut body = Body::default();
        let result = semio_framework_3d_brep_mesh_io::import_obj_to_body(&mut body, &text, 0.01);
        println!("{}: {:?}", path, result);
    }
}
