    fn blend(&mut self, mask: &Mask, clips: &[Mask], multiply: bool, paint: impl Fn(usize, usize) -> Option<[f64; 4]>) {
        for (index, covered) in mask.values.iter().enumerate().filter(|(_, covered)| **covered > 0.0) {
            let (x, y) = (mask.left + index % mask.width, mask.top + index / mask.width);
            let clipped = clips.iter().fold(1.0, |share, clip| share * clip.at(x, y).min(1.0));
            if clipped <= 0.0 { continue; }
            let Some([r, g, b, a]) = paint(x, y) else { continue };
            let alpha = (covered.min(1.0) * a * clipped).clamp(0.0, 1.0);
            for (channel, value) in self.pixels[y * self.width + x].iter_mut().zip([r, g, b]) {
                let over = if multiply { *channel * value } else { value };
                *channel += (over - *channel) * alpha;
            }
        }
    }
