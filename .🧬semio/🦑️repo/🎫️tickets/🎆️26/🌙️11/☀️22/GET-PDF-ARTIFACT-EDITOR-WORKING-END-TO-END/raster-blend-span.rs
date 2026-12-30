struct BlendSpan {
    next: usize,
}

impl BlendSpan {
    fn new() -> Self { Self { next: 0 } }

    /// 🎨 Visits a fixed subset of the held layer mask in the original compositing order.
    fn advance(
        &mut self,
        picture: &mut Picture,
        mask: &Mask,
        clips: &[Mask],
        multiply: bool,
        maximum_cells: usize,
        paint: impl Fn(usize, usize) -> Option<[f64; 4]>,
    ) -> (usize, bool) {
        let start = self.next;
        let end = start.saturating_add(maximum_cells).min(mask.values.len());
        for (index, covered) in (start..end).zip(&mask.values[start..end]).filter(|(_, covered)| **covered > 0.0) {
            let (x, y) = (mask.left + index % mask.width, mask.top + index / mask.width);
            let clipped = clips.iter().fold(1.0, |share, clip| share * clip.at(x, y).min(1.0));
            if clipped <= 0.0 { continue; }
            let Some([r, g, b, a]) = paint(x, y) else { continue };
            let alpha = (covered.min(1.0) * a * clipped).clamp(0.0, 1.0);
            for (channel, value) in picture.pixels[y * picture.width + x].iter_mut().zip([r, g, b]) {
                let over = if multiply { *channel * value } else { value };
                *channel += (over - *channel) * alpha;
            }
        }
        self.next = end;
        (end - start, end == mask.values.len())
    }
}
