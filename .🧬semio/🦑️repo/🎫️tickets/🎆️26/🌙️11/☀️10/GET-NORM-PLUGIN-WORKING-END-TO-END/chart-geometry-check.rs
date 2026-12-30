#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs"]
mod cartesian_geometry;
fn main() {
    let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\">");
    cartesian_geometry::scatter(&mut svg, &[(&[1.0, 2.0], &[2.0, 4.0]), (&[3.0, 4.0], &[1.0, 3.0])], true, true);
    cartesian_geometry::category_labels(&mut svg, &["A & <B>".into(), "C".into()], true);
    cartesian_geometry::series_legend(&mut svg, &["One".into(), "Two".into()], true);
    svg.push_str("</svg>");
    print!("{svg}");
}
