//! 📚️ The pages one export writes: the chosen set, the raster of each, and the stored archive a multi-page PNG or SVG download is. See [`super`].

use super::*;
use super::pdf_png_and_package_encoding::zip;

impl LayoutExportJob {
    /// 📄️ Writes the pages of `pages` instead of the default of the format.
    pub fn with_pages(mut self, pages: PageSet) -> Self {
        self.pages = pages;
        self
    }

    /// 🔍️ Draws a PNG at `scale` pixels per page unit.
    pub fn with_raster_scale(mut self, scale: f64) -> Self {
        self.raster_scale = scale;
        self
    }

    /// 🗂️ The page set of this export: the chosen one, else the target page for PNG, SVG, STEP and a PDF naming it, and every page otherwise.
    pub(super) fn selection(&self) -> PageSet {
        if !self.pages.is_empty() {
            return self.pages;
        }
        let Some(request) = self.request.as_ref() else { return PageSet::default() };
        let single = matches!(request.kind, LayoutExportKind::Png | LayoutExportKind::Svg | LayoutExportKind::Step) || request.kind == LayoutExportKind::Pdf && request.page_id.is_some();
        match self.target_page {
            Some(index) if single => PageSet::single(index),
            _ => PageSet::first(request.snapshot.pages.len()),
        }
    }

    /// 📦️ Whether the download is an archive holding one file per page.
    pub(super) fn bundled(&self) -> bool {
        self.pages.count() > 1 && self.request.as_ref().is_some_and(|request| matches!(request.kind, LayoutExportKind::Png | LayoutExportKind::Svg))
    }

    /// 🔐️ Whether the file is published as base64.
    pub(super) fn binary_output(&self) -> bool {
        self.request.as_ref().is_some_and(|request| request.kind.binary()) || self.bundled()
    }

    /// 👣️ The document page the encoder is writing.
    pub(super) fn encoding_page(&self) -> Option<usize> {
        let pictured = self.request.as_ref().is_some_and(|request| matches!(request.kind, LayoutExportKind::Png | LayoutExportKind::Svg));
        self.selection().nth(if pictured { self.pdf_cursor } else { 0 })
    }

    /// 🧩️ The first plan item of the page being encoded and the one after its last.
    pub(super) fn page_items(&self) -> (usize, usize) {
        self.pdf_pages.get(self.pdf_cursor).map_or((0, usize::MAX), |plan| (plan.first_item, plan.first_item + plan.items))
    }

    pub(super) fn raster_page_size(&self) -> Result<(u32, u32), String> {
        let page = self.page()?;
        raster_size(page.width, page.height, self.raster_scale).ok_or_else(|| "layout-export-raster-dimension-limit".into())
    }

    /// 📏️ The bytes of the widest row of the chosen pages, held once for all of them.
    pub(super) fn raster_row_capacity(&self) -> usize {
        let Some(request) = self.request.as_ref() else { return 0 };
        let selection = self.selection();
        request.snapshot.pages.iter().enumerate().filter(|(index, _)| selection.contains(*index)).filter_map(|(_, page)| raster_size(page.width, page.height, self.raster_scale)).map(|(width, _)| width as usize * 4 + 1).max().unwrap_or(0)
    }

    /// 🚦️ Refuses a PNG beyond one download before any page is planned.
    pub(super) fn check_raster_selection(&self) -> Result<(), Fault> {
        let Some(request) = self.request.as_ref().filter(|request| request.kind == LayoutExportKind::Png) else { return Ok(()) };
        let selection = self.selection();
        check_raster(request.snapshot.pages.iter().enumerate().filter(|(index, _)| selection.contains(*index)).map(|(_, page)| (page.width, page.height)), self.raster_scale)
    }

    /// 🐘️ Stops a PNG that compressed past the download cap, naming the resolution its bytes so far project.
    pub(super) fn raster_cap_fault(&self) -> Fault {
        let selection = self.selection();
        let Some(request) = self.request.as_ref() else { return raster_fault(self.raster_scale) };
        let chosen = || request.snapshot.pages.iter().enumerate().filter(move |(index, _)| selection.contains(*index)).map(|(_, page)| (page.width, page.height));
        let total = chosen().filter_map(|(width, height)| raster_size(width, height, self.raster_scale)).map(|(width, height)| u64::from(width) * u64::from(height)).sum();
        let row = self.raster_page_size().map_or(0, |(width, _)| u64::from(width));
        raster_fault(projected_scale(self.raster_scale, (self.output.len + self.png_page.len()) as u64, self.png_painted + row, total).min(max_side_scale(chosen())))
    }

    /// 📄️ The one-based page the export is working on and how many it writes, for exports of several pages.
    pub fn page_progress(&self) -> Option<(usize, usize)> {
        let total = self.selection().count();
        let kind = self.request.as_ref()?.kind;
        let at = match self.stage {
            ExportStage::Plan => self.pdf_page_cursor,
            ExportStage::Encode if matches!(kind, LayoutExportKind::Png | LayoutExportKind::Svg) => self.pdf_cursor,
            ExportStage::Encode if kind == LayoutExportKind::Pdf && matches!(self.pdf_section, PdfSection::PageObject | PdfSection::PageResources | PdfSection::PageGraphicsStates | PdfSection::ContentBegin | PdfSection::ContentItem | PdfSection::ContentEnd | PdfSection::ContentLength) => self.pdf_cursor,
            _ => return None,
        };
        (total > 1).then(|| (at.min(total - 1) + 1, total))
    }

    /// 🔢️ The one-based document page a paged format is writing, for a refusal to name.
    pub(super) fn current_page(&self) -> Option<usize> {
        let request = self.request.as_ref()?;
        match request.kind {
            LayoutExportKind::Png | LayoutExportKind::Svg => self.encoding_page().map(|index| index + 1),
            LayoutExportKind::Pdf => {
                let ordinal = match self.pdf_section {
                    PdfSection::ImageBegin | PdfSection::ImageRgb | PdfSection::ImageRgbEnd | PdfSection::ImageAlphaBegin | PdfSection::ImageAlpha | PdfSection::ImageAlphaEnd => (0..self.pdf_pages.len()).find(|at| self.pdf_pages.get(*at).is_some_and(|plan| self.pdf_item_cursor < plan.first_item + plan.items))?,
                    _ => self.pdf_cursor.min(self.pdf_pages.len().saturating_sub(1)),
                };
                self.selection().nth(ordinal).map(|index| index + 1)
            }
            _ => None,
        }
    }

    /// 📄️ Starts the SVG or PNG file of the page at the encoder's position.
    pub(super) fn open_page(&mut self, work: &mut OutputWork) -> Result<(), String> {
        let (first, _) = self.page_items();
        if let Some(fidelity) = self.fidelity.as_mut() {
            (fidelity.svg_phase, fidelity.svg_segment, fidelity.svg_byte) = (0, 0, 0);
            fidelity.reset_sample();
        }
        match self.request.as_ref().ok_or("layout-export-request-missing")?.kind {
            LayoutExportKind::Svg => {
                let page = self.page()?;
                let width = finite_dimension(page.width)?;
                let height = finite_dimension(page.height)?;
                self.encode_cursor = first;
                self.output.append_format(format_args!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/>"), work)
            }
            LayoutExportKind::Png => {
                self.encode_cursor = 0;
                self.png_row_section = PngRowSection::Initialize;
                (self.png_shape_cursor, self.png_fill_x) = (first, 0);
                self.begin_png()
            }
            _ => Err("layout-export-page-kind".into()),
        }
    }

    /// ✅️ Ends the file of one page; a single file goes on to `done`, an archive to its next page.
    pub(super) fn finish_page(&mut self, done: ExportStage, work: &mut OutputWork) -> Result<(), String> {
        if !self.bundled() {
            self.stage = done;
            return Ok(());
        }
        if !zip::page_finish(&mut self.page_zip, &mut self.page_records, &mut self.output, work)? {
            return Err("layout-output-package-not-funded".into());
        }
        self.pdf_cursor += 1;
        Ok(())
    }

    fn entry_name(&self, page: usize, name: &mut [u8; PAGE_ENTRY_NAME_BYTES]) -> Result<usize, String> {
        let request = self.request.as_ref().ok_or("layout-export-request-missing")?;
        Ok(page_entry_name(&request.snapshot.name, page, request.kind.extension(), name))
    }

    /// 🗃️ One archive turn between page files: the next page's record, a central-directory record, or the end of the archive.
    pub(super) fn encode_archive_one(&mut self, work: &mut OutputWork) -> Result<(), String> {
        let mut name = [0; PAGE_ENTRY_NAME_BYTES];
        if !work.byte_buffer(&mut self.page_records, self.pages.count() * zip::PAGE_RECORD_BYTES)? {
            return Ok(());
        }
        let funded = if let Some(index) = self.pages.nth(self.pdf_cursor) {
            let length = self.entry_name(index + 1, &mut name)?;
            let page = u16::try_from(index + 1).map_err(|_| "layout-export-page-missing")?;
            let funded = zip::page_begin(&mut self.page_zip, &mut self.output, page, &name[..length], work)?;
            if funded {
                self.open_page(work)?;
            }
            funded
        } else if let Some(entry) = self.page_zip.pending_central(&self.page_records) {
            let length = self.entry_name(usize::from(entry.page), &mut name)?;
            zip::page_central(&mut self.page_zip, &self.page_records, &mut self.output, &name[..length], work)?
        } else {
            let funded = zip::page_end(&self.page_zip, &mut self.output, work)?;
            self.stage = ExportStage::Base64;
            funded
        };
        if funded { Ok(()) } else { Err("layout-output-package-not-funded".into()) }
    }

    /// 🔎️ Whether a loss about `subject`, a page, frame or link id, concerns a chosen page.
    pub(super) fn concerns_selection(&self, subject: &str) -> bool {
        let Some(request) = self.request.as_ref() else { return true };
        let selection = self.selection();
        if selection == PageSet::first(request.snapshot.pages.len()) {
            return true;
        }
        let shows = |frame: &Frame| frame.id() == subject || frame.link_id() == Some(subject);
        request.snapshot.pages.iter().enumerate().filter(|(index, _)| selection.contains(*index)).any(|(_, page)| {
            page.id == subject
                || page.frames.iter().any(shows)
                || request.snapshot.parent_pages.iter().filter(|parent| page.parent_page_id.as_deref() == Some(parent.id.as_str())).any(|parent| parent.frames.iter().any(shows))
        })
    }
}
