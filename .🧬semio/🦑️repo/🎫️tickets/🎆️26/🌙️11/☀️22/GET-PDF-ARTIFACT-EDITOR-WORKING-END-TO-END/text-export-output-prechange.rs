pub fn export_text(snapshot: &PdfSnapshot, pages: std::ops::Range<usize>) -> String {
    let mut metrics = FontMeasurements::new(snapshot);
    let texts: Vec<String> = pages.filter_map(|index| snapshot.pages.get(index).map(|page| (index, page))).map(|(index, page)| {
        let (mut out, mut baseline) = (String::new(), None::<f64>);
        for object in page_texts(snapshot, index, page, &mut metrics, None) {
            let at = object.quad[0].1;
            if baseline.is_some_and(|last| (last - at).abs() > object.font_size.abs() * 0.5) {
                out.push('\n');
            } else if baseline.is_some() && !out.ends_with(char::is_whitespace) && !object.text.starts_with(char::is_whitespace) {
                out.push(' ');
            }
            out.push_str(&object.text);
            baseline = Some(at);
        }
        out.push('\n');
        out
    }).collect();
    texts.join("\u{c}")
}

struct TextExport {
    pages: std::iter::Enumerate<std::vec::IntoIter<usize>>,
    body: String,
    name: String,
}

impl TextExport {
    fn new(pages: Vec<usize>) -> Self {
        let name = match pages.as_slice() {
            [page] => format!("page-{}.txt", page_number(*page)),
            _ => "document.txt".to_owned(),
        };
        Self { pages: pages.into_iter().enumerate(), body: String::new(), name }
    }

    fn advance(&mut self, snapshot: &PdfSnapshot, maximum: usize) -> Result<Option<OutputFile>, Fault> {
        if let Some((index, page)) = self.pages.next() {
            let text = export_text(snapshot, page..page + 1);
            let additional = text.len().saturating_add(usize::from(index != 0));
            if additional > maximum.saturating_sub(self.body.len()) {
                return Err(fault("the text export exceeds the download size limit"));
            }
            self.body.try_reserve(additional).map_err(|_| fault("there is not enough memory to export the text"))?;
            if index != 0 {
                self.body.push('\u{c}');
            }
            self.body.push_str(&text);
        }
        Ok((self.pages.len() == 0).then(|| OutputFile {
            name: std::mem::take(&mut self.name),
            mime_type: "text/plain",
            bytes: std::mem::take(&mut self.body).into_bytes(),
        }))
    }
}

