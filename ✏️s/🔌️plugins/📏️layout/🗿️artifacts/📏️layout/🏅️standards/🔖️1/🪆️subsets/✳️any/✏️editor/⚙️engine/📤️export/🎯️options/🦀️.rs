//! 🎯️ What an export is asked for: the pages it writes, the raster resolution and the names of its files, and the refusals of each. See [`super`].

use super::{MAX_LAYOUT_EXPORT_DIMENSION, MAX_LAYOUT_EXPORT_OUTPUT_BYTES, MAX_LAYOUT_EXPORT_PAGES};
use semio_plugin::{Fault, FaultCode, FaultOrigin};

/// 🖨️ The resolutions an export may be asked for by name, 72 of them being one pixel per page unit.
pub const LAYOUT_EXPORT_DPI: [u32; 4] = [72, 150, 300, 600];
/// 🔍️ The largest raster scale an export may be asked for.
pub const MAX_LAYOUT_EXPORT_SCALE: f64 = 16.0;
/// 📄️ A page choice that names no page of the document.
pub const LAYOUT_EXPORT_PAGES_INVALID: &str = "layout.export.pages-invalid";
/// 📐️ A resolution that is neither a known dpi nor a scale.
pub const LAYOUT_EXPORT_RESOLUTION_INVALID: &str = "layout.export.resolution-invalid";
/// 🐘️ A raster beyond what one download holds.
pub const LAYOUT_EXPORT_RASTER_TOO_LARGE: &str = "layout.export.raster-dimension-limit";

/// 🗜️ The compressed PNG bytes one download holds: three quarters of the cap for base64, less room for the records of an archive.
pub const MAX_LAYOUT_EXPORT_PNG_BYTES: usize = MAX_LAYOUT_EXPORT_OUTPUT_BYTES / 4 * 3 - 16_384;
const PROJECTION_MARGIN: f64 = 0.95;
const MAX_PAGE_CHOICE_BYTES: usize = 2_048;
const ENTRY_STEM_CHARS: usize = 64;
/// 📛️ The longest name of one page file inside a multi-page download.
pub const PAGE_ENTRY_NAME_BYTES: usize = 80;
const PAGE_SET_WORDS: usize = MAX_LAYOUT_EXPORT_PAGES.div_ceil(64);
static PAGE_PROGRESS: std::sync::Mutex<std::collections::BTreeMap<(usize, usize), &'static [u8]>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// 📣️ The localized preview naming the one-based `page` of `total` an export is working on; empty outside that range.
pub fn page_progress_preview(page: usize, total: usize) -> &'static [u8] {
    if page == 0 || page > total || total > MAX_LAYOUT_EXPORT_PAGES {
        return b"";
    }
    let mut previews = PAGE_PROGRESS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *previews.entry((page, total)).or_insert_with(|| format!(r#"{{"en":"Page {page} of {total}","de":"Seite {page} von {total}"}}"#).into_bytes().leak())
}

/// 📚️ A set of document pages by index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageSet([u64; PAGE_SET_WORDS]);

impl PageSet {
    /// 📄️ The set holding `index` alone.
    pub fn single(index: usize) -> Self {
        Self::range(index, index + 1)
    }

    /// 📚️ The set holding the first `count` pages.
    pub fn first(count: usize) -> Self {
        Self::range(0, count)
    }

    fn range(from: usize, to: usize) -> Self {
        let mut set = Self::default();
        for index in from..to.min(MAX_LAYOUT_EXPORT_PAGES) {
            set.0[index / 64] |= 1 << (index % 64);
        }
        set
    }

    pub fn union(mut self, other: Self) -> Self {
        for (word, added) in self.0.iter_mut().zip(other.0) {
            *word |= added;
        }
        self
    }

    pub fn contains(&self, index: usize) -> bool {
        index < MAX_LAYOUT_EXPORT_PAGES && self.0[index / 64] & (1 << (index % 64)) != 0
    }

    pub fn count(&self) -> usize {
        self.0.iter().map(|word| word.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }

    /// 🔢️ The page index of the `ordinal`-th page of the set, in document order.
    pub fn nth(&self, ordinal: usize) -> Option<usize> {
        (0..MAX_LAYOUT_EXPORT_PAGES).filter(|index| self.contains(*index)).nth(ordinal)
    }
}

/// 📄️ Reads `all`, `active` or a list such as `1-3, 5` (one-based) into a page set; `None` when it names no page or one the document does not have.
pub fn page_selection(choice: &str, active: usize, count: usize) -> Option<PageSet> {
    let choice = choice.trim();
    if count == 0 || count > MAX_LAYOUT_EXPORT_PAGES || choice.len() > MAX_PAGE_CHOICE_BYTES {
        return None;
    }
    if ["all", "alle"].iter().any(|word| choice.eq_ignore_ascii_case(word)) {
        return Some(PageSet::first(count));
    }
    if ["active", "aktiv"].iter().any(|word| choice.eq_ignore_ascii_case(word)) {
        return (active < count).then(|| PageSet::single(active));
    }
    let number = |text: &str| {
        let text = text.trim();
        text.bytes().all(|byte| byte.is_ascii_digit()).then(|| text.parse::<usize>().ok()).flatten().filter(|page| (1..=count).contains(page))
    };
    let mut pages = PageSet::default();
    for part in choice.split(',') {
        let (first, last) = match part.split_once(['-', '–']) {
            Some((first, last)) => (number(first)?, number(last)?),
            None => (number(part)?, number(part)?),
        };
        if first > last {
            return None;
        }
        pages = pages.union(PageSet::range(first - 1, last));
    }
    Some(pages)
}

/// 🔍️ The pixels per page unit of a scale or a dpi; `None` for both at once or a value no export offers.
pub fn raster_scale(scale: Option<f64>, dpi: Option<u32>) -> Option<f64> {
    match (scale, dpi) {
        (None, None) => Some(1.0),
        (Some(scale), None) => (scale.is_finite() && scale > 0.0 && scale <= MAX_LAYOUT_EXPORT_SCALE).then_some(scale),
        (None, Some(dpi)) => LAYOUT_EXPORT_DPI.contains(&dpi).then(|| f64::from(dpi) / 72.0),
        (Some(_), Some(_)) => None,
    }
}

/// 📏️ The pixels of one page at `scale`; `None` when a side is beyond what the PNG encoder takes.
pub fn raster_size(width: f64, height: f64, scale: f64) -> Option<(u32, u32)> {
    let side = |units: f64| {
        let pixels = (units * scale - 1e-6).ceil().max(1.0);
        (units.is_finite() && units > 0.0 && pixels <= f64::from(MAX_LAYOUT_EXPORT_DIMENSION)).then_some(pixels as u32)
    };
    Some((side(width)?, side(height)?))
}

/// 📐️ The largest scale at which no side of `pages` (in page units) is beyond the encoder.
pub fn max_side_scale(pages: impl Iterator<Item = (f64, f64)>) -> f64 {
    pages.fold(MAX_LAYOUT_EXPORT_SCALE, |scale, (width, height)| scale.min(f64::from(MAX_LAYOUT_EXPORT_DIMENSION) / width.max(height)))
}

/// 📉️ The scale whose compressed size should fit, projected from `written` bytes for `painted` of `total` pixels at `scale`.
pub fn projected_scale(scale: f64, written: u64, painted: u64, total: u64) -> f64 {
    let projected = written as f64 * total.max(1) as f64 / painted.max(1) as f64;
    scale * (MAX_LAYOUT_EXPORT_PNG_BYTES as f64 / projected.max(1.0)).sqrt().min(1.0) * PROJECTION_MARGIN
}

/// 🚫️ The refusal of a PNG beyond one download, naming the largest resolution these pages allow.
pub fn raster_fault(largest: f64) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(LAYOUT_EXPORT_RASTER_TOO_LARGE), "layout-export-raster-dimension-limit")
        .with_param("dpi", ((largest * 72.0 + 1e-6).floor() as u32).to_string())
        .with_param("scale", format!("{:.2}", (largest * 100.0 + 1e-6).floor() / 100.0))
}

/// 🚦️ Refuses before any work what no compression can save: a page side beyond the encoder.
pub fn check_raster(pages: impl Iterator<Item = (f64, f64)> + Clone, scale: f64) -> Result<(), Fault> {
    if pages.clone().all(|(width, height)| raster_size(width, height, scale).is_some()) {
        return Ok(());
    }
    Err(raster_fault(max_side_scale(pages)))
}

/// 🐘️ A file grown past what one download holds, at a page of a paged format.
pub const LAYOUT_EXPORT_OUTPUT_LIMIT: &str = "layout.export.output-limit";
/// 🐘️ A whole-document file beyond what one download holds.
pub const LAYOUT_EXPORT_FILE_TOO_LARGE: &str = "layout.export.file-too-large";

/// 🚫️ The refusal of a file past the download cap, naming the one-based `page` it grew past it at, when the format has pages.
pub fn output_fault(page: Option<usize>) -> Fault {
    let code = if page.is_some() { LAYOUT_EXPORT_OUTPUT_LIMIT } else { LAYOUT_EXPORT_FILE_TOO_LARGE };
    let fault = Fault::new(FaultOrigin::App, FaultCode::new(code), "layout-export-output-limit");
    match page {
        Some(page) => fault.with_param("page", page.to_string()),
        None => fault,
    }
}

/// 🚫️ The refusal of a page choice the document cannot serve.
pub fn pages_fault(choice: &str, count: usize) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(LAYOUT_EXPORT_PAGES_INVALID), "layout-export-pages-invalid")
        .with_param("pages", choice.chars().take(32).collect::<String>())
        .with_param("count", count.to_string())
}

/// 🚫️ The refusal of a resolution no export offers.
pub fn resolution_fault() -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(LAYOUT_EXPORT_RESOLUTION_INVALID), "layout-export-resolution-invalid")
}

/// 📛️ Writes `<document>-page-NN.<extension>` for the one-based document page `page` and returns its length.
pub fn page_entry_name(document: &str, page: usize, extension: &str, name: &mut [u8; PAGE_ENTRY_NAME_BYTES]) -> usize {
    use std::io::Write;
    let mut length = 0;
    for character in document.chars().take(ENTRY_STEM_CHARS) {
        name[length] = if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') { character as u8 } else { b'-' };
        length += 1;
    }
    if length == 0 {
        name[..6].copy_from_slice(b"layout");
        length = 6;
    }
    let mut rest = &mut name[length..];
    let room = rest.len();
    write!(rest, "-page-{page:02}.{extension}").expect("the page suffix fits behind the bounded stem");
    length + room - rest.len()
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
