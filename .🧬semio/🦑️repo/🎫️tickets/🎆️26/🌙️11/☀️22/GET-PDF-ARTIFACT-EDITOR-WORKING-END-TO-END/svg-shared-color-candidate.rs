struct SvgColor<'a>(&'a Value);

impl std::fmt::Display for SvgColor<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let channel = |index: usize| (number(&self.0[index]).clamp(0.0, 1.0) * 255.0).round() as u8;
        write!(out, "#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2))
    }
}

fn rgb(color: &Value) -> (SvgColor<'_>, f64) {
    (SvgColor(color), color[3].as_f64().unwrap_or(1.0))
}

