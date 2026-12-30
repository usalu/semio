struct SvgGlyphPoint([f64; 2]);

impl std::fmt::Display for SvgGlyphPoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
        write!(out, "{} {}", finite(self.0[0]), finite(self.0[1]))
    }
}

fn svg_glyph_path(layer: &Value, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;
    use TrueTypeOutlineSegment::*;

    let mut data = SvgBuffer { maximum, ..Default::default() };
    let result = visit_glyph_segments(layer, |segment| match segment {
        MoveTo(to) => write!(&mut data, "M{}", SvgGlyphPoint(to)),
        LineTo(to) => write!(&mut data, "L{}", SvgGlyphPoint(to)),
        QuadraticTo { control, to } => write!(&mut data, "Q{} {}", SvgGlyphPoint(control), SvgGlyphPoint(to)),
        CubicTo { first, second, to } => write!(&mut data, "C{} {} {}", SvgGlyphPoint(first), SvgGlyphPoint(second), SvgGlyphPoint(to)),
        Close => data.write_char('Z'),
    });
    result.map_err(|_| data.failure.take().unwrap_or_else(|| fault("the SVG path could not be collected")))?;
    Ok(data.output)
}
