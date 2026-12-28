use zeno::{Cap, Format, Join, Mask, Stroke, Style, Transform};
#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/📦️shelf-reservation/🦀️.rs"]
mod shelf;
fn configured(path: &str, scale: f32) -> Mask<'_, 'static, &str> {
    let mut stroke = Stroke::new(1.0); stroke.join(Join::Round); stroke.cap(Cap::Round);
    let mut mask = Mask::new(path);
    mask.style(Style::Stroke(stroke)).transform(Some(Transform::scale(scale, scale))).format(Format::Alpha);
    mask
}
fn main() {
    for (path, scale) in [("M0 0 L10 5 L20 0", 1.0), ("M0 0 L10 5 L20 0", 2.5), ("", 1.0)] {
        let (expected, prior) = configured(path, scale).render();
        let mut mask = configured(path, scale);
        let mut dims = (0, 0);
        mask.inspect(|_, width, height| dims = (width, height));
        let mut buffer = vec![0; dims.0 as usize * dims.1 as usize];
        let placement = mask.render_into(&mut buffer, None);
        assert_eq!((placement.left, placement.top, placement.width, placement.height), (prior.left, prior.top, prior.width, prior.height));
        assert_eq!(buffer, expected);
    }
    let mut mask = configured("M0 0 L10 5 L20 0", 1.0);
    let mut dims = (0, 0);
    mask.inspect(|_, width, height| dims = (width, height));
    let bytes = dims.0 as usize * dims.1 as usize;
    let full = shelf::Shelf { width: 12, height: 18, x: 11, y: 1, row_height: 16 };
    assert!(matches!(shelf::reserve(full, dims.0, dims.1, 1, bytes, 216), Err(shelf::GlyphAdmissionRefusal::Full)));
    let mut probe = vec![0; bytes];
    let placement = mask.render_into(&mut probe, None);
    assert_eq!((placement.width, placement.height), dims);
    assert!(probe.iter().any(|byte| *byte != 0));
}
