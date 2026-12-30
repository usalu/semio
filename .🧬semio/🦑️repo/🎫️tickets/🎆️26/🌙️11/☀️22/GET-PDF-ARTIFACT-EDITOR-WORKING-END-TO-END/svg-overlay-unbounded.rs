/// 🫥️ The words of page `index` as invisible SVG text laid over the glyph outlines, so the drawing stays exact and its words can be selected, searched and read aloud.
fn text_overlay(snapshot: &PdfSnapshot, index: usize, viewport: PageViewport) -> String {
    let Some(page) = snapshot.pages.get(index) else { return String::new() };
    let mut metrics = FontMeasurements::new(snapshot);
    let visible = Layers::new(snapshot, "");
    page_texts(snapshot, index, page, &mut metrics, Some(&visible)).into_iter().filter(|object| !object.text.trim().is_empty()).map(|object| {
        let [origin, along, _, above] = object.quad.map(|(x, y)| viewport.point(x, y));
        let (width, height) = ((along.0 - origin.0).hypot(along.1 - origin.1), (above.0 - origin.0).hypot(above.1 - origin.1));
        let angle = (along.1 - origin.1).atan2(along.0 - origin.0).to_degrees();
        format!("<text transform=\"translate({} {}) rotate({angle})\" font-size=\"{height}\" textLength=\"{width}\" lengthAdjust=\"spacingAndGlyphs\" fill-opacity=\"0\" xml:space=\"preserve\">{}</text>", origin.0, origin.1, escaped(&object.text))
    }).collect()
}

