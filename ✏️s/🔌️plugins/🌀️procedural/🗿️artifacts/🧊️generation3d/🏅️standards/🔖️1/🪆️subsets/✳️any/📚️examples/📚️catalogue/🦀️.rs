//! 📚️ Ordered catalogue of bundled Generation3d examples.
pub fn examples() -> Vec<semio_plugin::ExampleSource> {
    vec![
        crate::art_generation3d_hexagonal_mushroom_column::source(),
        crate::art_generation3d_mesh_workbench::source(),
        crate::art_generation3d_rectangle_extrude_volume::source(),
        crate::art_generation3d_sphere_cut_with_torus::source(),
        crate::art_generation3d_box_fillet_preview::source(),
        crate::art_generation3d_sphere_box_fuse::source(),
        crate::art_generation3d_face_sweep_extrude::source(),
        crate::art_generation3d_rectangle_wire_preview::source(),
        crate::art_generation3d_box_shell_preview::source(),
    ]
}
