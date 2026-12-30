#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs"]
mod cartesian;
fn main() {
    for values in [&[-3.0, 2.0, 6.0, -1.0][..], &[2.0, 4.0][..], &[-4.0, -2.0][..], &[0.0, 0.0][..], &[-1e100, 1e100][..]] {
        let scale = cartesian::Scale::new(values);
        let mut svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" data-baseline=\"{:.3}\">", scale.y(0.0));
        cartesian::area(&mut svg, values, scale);
        println!("{svg}</svg>");
    }
}
