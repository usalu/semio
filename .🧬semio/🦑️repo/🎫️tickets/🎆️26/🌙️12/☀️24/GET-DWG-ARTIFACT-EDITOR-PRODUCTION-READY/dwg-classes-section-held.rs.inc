/// 📑️ Restores the first AC1024 Classes section in bounded physical turns.
pub struct DwgClassesSectionRead<Bytes> {
    bytes: Bytes,
    maximum_decoded_bytes: usize,
    directory: Option<R2004Directory>,
    section: Option<DwgRawSection>,
    output: Vec<u8>,
    page: usize,
    decoder: R2004DrawingPage,
    complete: bool,
}

impl<Bytes: AsRef<[u8]>> DwgClassesSectionRead<Bytes> {
    pub fn open(bytes: Bytes, maximum_decoded_bytes: usize) -> Result<Self, String> {
        let directory = R2004Directory::open(bytes.as_ref(), |name| name == "AcDb:Classes")?;
        Ok(Self { bytes, maximum_decoded_bytes, directory: Some(directory), section: None, output: Vec::new(), page: 0, decoder: Default::default(), complete: false })
    }

    pub fn step(&mut self) -> Result<std::task::Poll<Vec<u8>>, String> {
        use std::task::Poll;
        if self.complete { return Err("DWG Classes section was already consumed".into()); }
        if let Some(directory) = &mut self.directory {
            if let Some(sections) = directory.step(self.bytes.as_ref())? {
                require_decoded_section_limit(&sections, self.maximum_decoded_bytes)?;
                self.section = Some(sections.into_iter().find(|section| section.name == "AcDb:Classes").ok_or("DWG Classes section missing")?);
                self.directory = None;
            }
            return Ok(Poll::Pending);
        }
        let section = self.section.as_ref().ok_or("DWG Classes section missing")?;
        let length = usize::try_from(section.declared_size).ok().filter(|length| *length <= 1 << 30)
            .ok_or_else(|| format!("section {} declares {} bytes", section.name, section.declared_size))?;
        let page = section.pages.get(self.page);
        let start = page.map_or(length, |page| page.start_offset.min(section.declared_size) as usize);
        if start > self.output.len() {
            let padding = (start - self.output.len()).min(32 * 1024);
            self.output.try_reserve(padding).map_err(|_| "DWG section allocation failed")?;
            self.output.resize(self.output.len() + padding, 0);
            return Ok(Poll::Pending);
        }
        if let Some(page) = page {
            let contextualize = |error| format!("section {} page {}: {error}", section.name, page.page_number);
            if self.decoder.step(self.bytes.as_ref(), page, section, &mut self.output, start, length - start).map_err(contextualize)? {
                self.decoder = Default::default();
                self.page += 1;
            }
            return Ok(Poll::Pending);
        }
        self.complete = true;
        Ok(Poll::Ready(std::mem::take(&mut self.output)))
    }
}
