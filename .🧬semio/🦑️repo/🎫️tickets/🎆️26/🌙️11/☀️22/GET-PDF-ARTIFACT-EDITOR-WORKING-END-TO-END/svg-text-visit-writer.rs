fn text_overlay(snapshot: &PdfSnapshot, index: usize, viewport: PageViewport, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let Some(page) = snapshot.pages.get(index) else { return Ok(String::new()) };
    let mut metrics = FontMeasurements::new(snapshot);
    let visible = Layers::new(snapshot, "");
    let mut out = SvgBuffer { maximum, ..Default::default() };
    visit_page_texts(snapshot, index, page, &mut metrics, Some(&visible), |object| {
        if object.text.trim().is_empty() { return Ok(()); }
        let [origin, along, _, above] = object.quad.map(|(x, y)| viewport.point(x, y));
        let (width, height) = ((along.0 - origin.0).hypot(along.1 - origin.1), (above.0 - origin.0).hypot(above.1 - origin.1));
        let angle = (along.1 - origin.1).atan2(along.0 - origin.0).to_degrees();
        write!(&mut out, "<text transform=\"translate({} {}) rotate({angle})\" font-size=\"{height}\" textLength=\"{width}\" lengthAdjust=\"spacingAndGlyphs\" fill-opacity=\"0\" xml:space=\"preserve\">{}</text>", origin.0, origin.1, escaped(&object.text))
            .map_err(|_| out.failure.take().unwrap_or_else(|| fault("the SVG text could not be collected")))
    })?;
    Ok(out.output)
}
