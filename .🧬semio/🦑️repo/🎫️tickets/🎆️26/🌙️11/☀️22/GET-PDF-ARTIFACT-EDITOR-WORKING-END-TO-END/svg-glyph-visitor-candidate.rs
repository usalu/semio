pub fn visit_glyph_segments<E>(layer: &Value, mut visit: impl FnMut(TrueTypeOutlineSegment) -> Result<(), E>) -> Result<(), E> {
    let content = layer["text"]["content"].as_str().unwrap_or_default();
    let matrix = numbers::<6>(&layer["transform"]).unwrap_or(PDF_IDENTITY_MATRIX);
    let face = match layer["text"]["fontFamily"].as_str() { Some("Share Tech Mono") => 1, Some("Kelly Slab") => 2, _ => 0 };
    let (Some((x, baseline, size, extent)), Some(font)) = (text_line(layer, matrix), substitutes()[face].as_ref().or(substitutes()[0].as_ref())) else { return Ok(()) };
    let lookup = |character: char| font.unicode_map.get(&u32::from(character)).copied();
    let advance = |glyph: Option<u16>| glyph.map_or(500.0, |glyph| font.advance_1000(glyph)) * size / 1000.0;
    let natural: f64 = content.chars().map(|character| advance(lookup(character))).sum();
    if natural <= 0.0 { return Ok(()); }
    let stretch = if extent > 0.0 { extent / natural } else { 1.0 };
    let unit = size / f64::from(font.units_per_em.max(1));
    let mut pen = x;
    for character in content.chars() {
        let glyph = lookup(character);
        let place = |[px, py]: [f64; 2]| [pen + px * unit * stretch, baseline - py * unit];
        for segment in glyph.and_then(|glyph| font.glyph_outline(glyph)).unwrap_or_default() {
            use TrueTypeOutlineSegment::*;
            visit(match segment {
                MoveTo(to) => MoveTo(place(to)),
                LineTo(to) => LineTo(place(to)),
                QuadraticTo { control, to } => QuadraticTo { control: place(control), to: place(to) },
                CubicTo { first, second, to } => CubicTo { first: place(first), second: place(second), to: place(to) },
                Close => Close,
            })?;
        }
        pen += advance(glyph) * stretch;
    }
    Ok(())
}

fn glyph_segments(layer: &Value) -> Vec<Value> {
    let mut found = Vec::new();
    let result: Result<(), std::convert::Infallible> = visit_glyph_segments(layer, |segment| {
        use TrueTypeOutlineSegment::*;
        found.push(match segment {
            MoveTo(to) => json!({ "kind": "move", "to": to }),
            LineTo(to) => json!({ "kind": "line", "to": to }),
            QuadraticTo { control, to } => json!({ "kind": "cubic", "ctrl1": control, "to": to }),
            CubicTo { first, second, to } => json!({ "kind": "cubic", "ctrl1": first, "ctrl2": second, "to": to }),
            Close => json!({ "kind": "close" }),
        });
        Ok(())
    });
    match result { Ok(()) => found, Err(never) => match never {} }
}
