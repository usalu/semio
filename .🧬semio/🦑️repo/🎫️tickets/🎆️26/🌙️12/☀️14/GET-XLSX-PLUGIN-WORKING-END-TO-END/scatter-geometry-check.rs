#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs"]
mod cartesian;
fn main() {
    for (x, y) in [(&[-10.0, 2.0, 100.0][..], &[9.0, -3.0, 3.0][..]), (&[5.0, 5.0][..], &[-1.0, 3.0][..]), (&[-2.0, 4.0][..], &[0.0, 0.0][..]), (&[-1e100, 1e100][..], &[1e100, -1e100][..]), (&[7.0][..], &[9.0][..])] {
        let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\">");
        cartesian::scatter(&mut svg, &[(x, y)], false, true);
        println!("{svg}</svg>");
    }
    let mut invalid = String::new();
    cartesian::scatter(&mut invalid, &[(&[1.0], &[])], false, true);
    assert!(invalid.is_empty());
}
