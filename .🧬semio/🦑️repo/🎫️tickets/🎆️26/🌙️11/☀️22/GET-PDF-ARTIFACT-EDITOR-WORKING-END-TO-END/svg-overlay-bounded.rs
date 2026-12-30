#[derive(Default)]
struct SvgTextBuffer {
    output: String,
    maximum: usize,
    failure: Option<Fault>,
}

impl std::fmt::Write for SvgTextBuffer {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let required = self.output.len().checked_add(value.len()).filter(|&size| size <= self.maximum);
        let Some(required) = required else {
            self.failure = Some(refuse(PdfFault::SvgExportLimit, "the SVG export exceeds the download size limit"));
            return Err(std::fmt::Error);
        };
        if required > self.output.capacity() {
            let target = self.output.capacity().saturating_mul(2).max(64).max(required).min(self.maximum);
            if self.output.try_reserve_exact(target - self.output.len()).is_err() {
                self.failure = Some(fault("there is not enough memory to collect the SVG text"));
                return Err(std::fmt::Error);
            }
        }
        self.output.push_str(value);
        Ok(())
    }
}

/// 🫥️ The visible words of page index as selectable SVG text, admitted before their encoded bytes are appended.
fn text_overlay(snapshot: &PdfSnapshot, index: usize, viewport: PageViewport, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let Some(page) = snapshot.pages.get(index) else { return Ok(String::new()) };
    let mut metrics = FontMeasurements::new(snapshot);
    let visible = Layers::new(snapshot, "");
    let mut out = SvgTextBuffer { maximum, ..Default::default() };
    for object in page_texts(snapshot, index, page, &mut metrics, Some(&visible)).into_iter().filter(|object| !object.text.trim().is_empty()) {
        let [origin, along, _, above] = object.quad.map(|(x, y)| viewport.point(x, y));
        let (width, height) = ((along.0 - origin.0).hypot(along.1 - origin.1), (above.0 - origin.0).hypot(above.1 - origin.1));
        let angle = (along.1 - origin.1).atan2(along.0 - origin.0).to_degrees();
        if write!(&mut out, "<text transform=\"translate({} {}) rotate({angle})\" font-size=\"{height}\" textLength=\"{width}\" lengthAdjust=\"spacingAndGlyphs\" fill-opacity=\"0\" xml:space=\"preserve\">{}</text>", origin.0, origin.1, escaped(&object.text)).is_err() {
            return Err(out.failure.unwrap_or_else(|| fault("the SVG text could not be collected")));
        }
    }
    Ok(out.output)
}

