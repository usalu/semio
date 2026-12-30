/// ▫️ Fills the scanline coverage for exactly one axis-aligned rectangle.
fn rect_coverage(mask: &mut Mask, outline: &[Point]) -> bool {
    let (a, b, c, d) = match outline {
        &[a, b, c, d] => (a, b, c, d),
        &[a, b, c, d, end] if a == end => (a, b, c, d),
        _ => return false,
    };
    let (b, d) = if a.0 == b.0 { (d, b) } else { (b, d) };
    if ![a, b, c, d].iter().all(|&(x,y)| x.is_finite() && y.is_finite()) ||
        a.0 == c.0 || a.1 == c.1 || a.1 != b.1 || b.0 != c.0 || c.1 != d.1 || d.0 != a.0
    {
        return false;
    }
    let from = (a.0.min(c.0) - mask.left as f64).clamp(0.0, mask.width as f64);
    let to = (a.0.max(c.0) - mask.left as f64).clamp(0.0, mask.width as f64);
    if to <= from { return true; }
    let first = from.floor() as usize;
    let last = to.ceil() as usize - 1;
    let subrows = mask.height * SUBROWS;
    let row_of = |y: f64| ((y - mask.top as f64) * SUBROWS as f64 - 0.5).ceil().clamp(0.0, subrows as f64) as usize;
    let start = row_of(a.1.min(c.1));
    let end = row_of(a.1.max(c.1));
    for (row, line) in mask.values.chunks_mut(mask.width).enumerate() {
        let local = row * SUBROWS;
        let covered = end.min(local + SUBROWS).saturating_sub(start.max(local));
        if covered == 0 { continue; }
        let edge_coverage = |column: usize| {
            let width = to.min(column as f64 + 1.0) - from.max(column as f64);
            (0..covered).fold(0.0, |sum, _| sum + width / SUBROWS as f64)
        };
        if first < last {
            line[first + 1..last].fill(covered as f64 / SUBROWS as f64);
            line[last] = edge_coverage(last);
        }
        line[first] = edge_coverage(first);
    }
    true
}
