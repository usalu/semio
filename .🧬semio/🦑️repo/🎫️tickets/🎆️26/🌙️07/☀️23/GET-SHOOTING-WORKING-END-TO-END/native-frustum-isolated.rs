extern crate self as ui_scene;
pub mod math { pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 } }
pub mod request {
    pub struct Fit { pub enabled: bool }
    pub struct IconRenderRequestFields { pub fit: Option<Fit> }
    pub struct Model { pub cols: [[f32; 4]; 4] }
    pub fn icon_render_model(_: &IconRenderRequestFields) -> Model { Model { cols: [[0.0; 4]; 4] } }
    pub struct IconRenderCameraPose { pub position: [f64; 3], pub target: [f64; 3], pub up: [f64; 3], pub zoom: f64, pub fov: f64, pub parallel: bool }
}
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/🎥️view/🦀️.rs"] mod view;
#[test]
fn shared_vectors() {
    let cases: &[(&str, [f64; 3], [f64; 3], [f64; 3], [f64; 3], f64, bool)] = &[("large-perspective", [-10000.0,-10000.0,-10000.0], [10000.0,10000.0,10000.0], [0.0,-51229.76703712551,0.0], [0.0,0.0,0.0], 1.0, false),
("large-orthographic-translated", [990000.0,1990000.0,-1010000.0], [1010000.0,2010000.0,-990000.0], [1000000.0,1982679.3919243112,-1000000.0], [1000000.0,2000000.0,-1000000.0], 0.005912066756501768, true),
("distant-orthographic", [-1.0,-1.0,-1.0], [1.0,1.0,1.0], [0.0,-30000.0,0.0], [0.0,0.0,0.0], 59.12066756501768, true),
("small-perspective", [-1.0,-1.0,-1.0], [1.0,1.0,1.0], [0.0,-5.122976703712551,0.0], [0.0,0.0,0.0], 1.0, false)];
    for &(id, minimum, maximum, position, target, zoom, parallel) in cases {
        let camera = request::IconRenderCameraPose { position, target, up: [0.0,0.0,1.0], zoom, fov: 50.0, parallel };
        let matrix = view::camera_view_projection(&camera, (256, 256), true);
        for x in [minimum[0],maximum[0]] { for y in [minimum[1],maximum[1]] { for z in [minimum[2],maximum[2]] {
            let clip = view::transform_clip_coordinates(matrix,[x,y,z,1.0]);
            assert!(clip[3] > 0.0 && (0..3).all(|axis| clip[axis].abs() <= clip[3]), "{id}: {clip:?}");
        } } }
    }
}
#[test]
fn manual_frustum_remains_fixed() {
    let camera = request::IconRenderCameraPose { position: [0.0,-30000.0,0.0], target: [0.0;3], up: [0.0,0.0,1.0], zoom: 1.0, fov: 50.0, parallel: true };
    let matrix = view::camera_view_projection(&camera,(256,256),false);
    let clip = view::transform_clip_coordinates(matrix,[0.0,0.0,0.0,1.0]);
    assert!(clip[2] > clip[3]);
}
