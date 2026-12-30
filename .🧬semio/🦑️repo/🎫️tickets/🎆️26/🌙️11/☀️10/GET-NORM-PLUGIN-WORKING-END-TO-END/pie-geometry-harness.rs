#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs"]
mod pie_geometry;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs"]
mod cartesian_geometry;

fn main() {
    for (value, expected) in [(None, Some(10)), (Some("1"), Some(1)), (Some("90%"), Some(90)), (Some("0"), None), (Some("91"), None), (Some("x"), None)] {
        assert_eq!(pie_geometry::hole_size(value), expected);
    }
    let mut pie = String::new();
    pie_geometry::render(&mut pie, &[1.0, 1.0, 2.0]);
    println!("<svg xmlns=\"http://www.w3.org/2000/svg\">{pie}</svg>");
    let mut full = String::new();
    pie_geometry::render(&mut full, &[0.0, 1.0]);
    println!("<svg xmlns=\"http://www.w3.org/2000/svg\">{full}</svg>");
    let mut ring = String::new();
    pie_geometry::render_doughnut(&mut ring, &[1.0, 2.0, 1.0], 60);
    println!("<svg xmlns=\"http://www.w3.org/2000/svg\">{ring}</svg>");
    let values = [-3.0, 2.0, 6.0, -1.0];
    let scale = cartesian_geometry::Scale::new(&values);
    assert_eq!(scale.y(0.0), 100.0);
    let mut area = String::new();
    cartesian_geometry::area(&mut area, &values, scale);
    assert!(area.contains("M20.000 100.000 L20.000 140.000 L113.333 73.333 L206.667 20.000 L300.000 113.333 L300.000 100.000 Z"));
    println!("<svg xmlns=\"http://www.w3.org/2000/svg\">{area}</svg>");
    let mut scatter = String::new();
    cartesian_geometry::scatter(&mut scatter, &[-10.0, 2.0, 100.0], &[9.0, -3.0, 3.0]);
    println!("<svg xmlns=\"http://www.w3.org/2000/svg\">{scatter}</svg>");
}
