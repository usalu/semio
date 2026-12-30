#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs"]
mod pie;
fn main() {
    for values in [&[1.0, 1.0, 2.0][..], &[0.0, 4.0, 0.0][..], &[1e-100, 1e100][..]] {
        let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\">");
        pie::render(&mut svg, values);
        println!("{svg}</svg>");
    }
}
