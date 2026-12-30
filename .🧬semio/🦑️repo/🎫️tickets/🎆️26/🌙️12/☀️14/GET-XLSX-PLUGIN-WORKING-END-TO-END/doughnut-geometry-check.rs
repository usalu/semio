#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs"]
mod pie;
fn main() {
    for (input, expected) in [(None, Some(10)), (Some("1"), Some(1)), (Some("90%"), Some(90)), (Some("00060%"), Some(60)), (Some("0"), None), (Some("91"), None), (Some("-1"), None), (Some("1.0"), None), (Some(""), None)] {
        assert_eq!(pie::hole_size(input), expected);
    }
    for hole in [1, 10, 60, 90] {
        let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\">");
        pie::render_doughnut(&mut svg, &[1.0, 2.0, 1.0], hole);
        println!("{svg}</svg>");
    }
}
