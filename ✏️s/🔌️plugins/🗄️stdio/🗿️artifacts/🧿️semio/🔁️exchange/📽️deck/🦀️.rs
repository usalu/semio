//! 🔁️ Slide decks (pptx, pdf, md) to bytes and back, each through the stdio codec that owns the format.

#[path = "🧱️paragraphs/🦀️.rs"]
mod paragraphs;
#[path = "🎞️pptx/🦀️.rs"]
mod presentation_ml;
#[path = "📖️pdf/🦀️.rs"]
mod portable;
#[path = "📝️md/🦀️.rs"]
mod markdown;

pub use semio_s_artifact_stdio_exchange_table::{ExchangeError, Exported, Language, Loss, LossKind};
pub use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
pub use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocListItem, DocRun, DocTableCell, DocTableRow, RunStyle};
pub use semio_s_artifact_stdio_semio_presentation_snapshot::schema::snapshot::{PlaceholderKind, SemioPresentationSnapshot, Slide, SlideFrame, SlideLayout, SlideMaster, SlidePictureImage, SlideShape, SlideTableCell, SlideTableRow, STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA};

use semio_s_artifact_stdio_exchange_table::Losses;

pub use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
pub use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::PptxSnapshot;

/// 📐️ English Metric Units per point; slide frames are in EMU.
const EMU_PER_POINT: f64 = 12_700.0;

/// 🗂️ The deck formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckFormat {
    Pptx,
    Pdf,
    Md,
}

impl DeckFormat {
    pub const ALL: [DeckFormat; 3] = [Self::Pptx, Self::Pdf, Self::Md];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Pptx => "pptx",
            Self::Pdf => "pdf",
            Self::Md => "md",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Pptx => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            Self::Pdf => "application/pdf",
            Self::Md => "text/markdown",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        let extension = extension.trim_start_matches('.').to_ascii_lowercase();
        Self::ALL.into_iter().find(|format| format.extension() == extension || (extension == "markdown" && *format == Self::Md))
    }

    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Pptx, Language::En) => "PowerPoint presentation (PPTX)",
            (Self::Pptx, Language::De) => "PowerPoint-Präsentation (PPTX)",
            (Self::Pdf, Language::En) => "PDF document",
            (Self::Pdf, Language::De) => "PDF-Dokument",
            (Self::Md, Language::En) => "Markdown outline",
            (Self::Md, Language::De) => "Markdown-Gliederung",
        }
    }
}

/// 📥️ A decoded deck and what could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedDeck {
    pub deck: SemioPresentationSnapshot,
    pub losses: Vec<Loss>,
}

/// 📍️ The name of a slide in a diagnostic.
fn place(index: usize) -> String {
    format!("slide {}", index + 1)
}

/// 🧱️ A deck of the given slides without masters and layouts.
fn deck_of(slides: Vec<Slide>) -> SemioPresentationSnapshot {
    SemioPresentationSnapshot { slides, ..SemioPresentationSnapshot::default() }
}

/// 🧾️ The losses every export starts with: what masters and layouts draw.
fn template_losses(deck: &SemioPresentationSnapshot) -> Losses {
    let mut losses = Losses::default();
    for master in deck.masters.iter().filter(|master| !master.shapes.is_empty()) {
        losses.add(LossKind::LayoutDropped, &format!("master {}", master.id));
    }
    for layout in deck.layouts.iter().filter(|layout| !layout.shapes.is_empty()) {
        losses.add(LossKind::LayoutDropped, &format!("layout {}", layout.id));
    }
    losses
}

/// 📤️ Writes a deck in one format.
pub fn export_deck(deck: &SemioPresentationSnapshot, format: DeckFormat) -> Result<Exported, ExchangeError> {
    let mut losses = template_losses(deck);
    let bytes = match format {
        DeckFormat::Pptx => presentation_ml::write(deck, &mut losses)?,
        DeckFormat::Pdf => portable::write(deck, &mut losses)?,
        DeckFormat::Md => markdown::write(deck, &mut losses),
    };
    Ok(Exported { bytes, losses: losses.into_vec() })
}

/// 📥️ Reads a deck of one format.
pub fn import_deck(bytes: &[u8], format: DeckFormat) -> Result<ImportedDeck, ExchangeError> {
    let mut losses = Losses::default();
    let deck = match format {
        DeckFormat::Pptx => presentation_ml::read(bytes, &mut losses)?,
        DeckFormat::Pdf => portable::read(bytes, &mut losses)?,
        DeckFormat::Md => markdown::read(semio_s_artifact_stdio_exchange_table::utf8(bytes)?, &mut losses),
    };
    Ok(ImportedDeck { deck, losses: losses.into_vec() })
}

/// 🎞️ The pptx document of a deck, before it is packed into bytes.
pub fn deck_to_pptx(deck: &SemioPresentationSnapshot) -> Result<(PptxSnapshot, Vec<Loss>), ExchangeError> {
    let mut losses = template_losses(deck);
    let snapshot = presentation_ml::compose(deck, &mut losses)?;
    Ok((snapshot, losses.into_vec()))
}

/// 🎞️ The deck of an opened pptx document.
pub fn deck_from_pptx(snapshot: &PptxSnapshot) -> Result<ImportedDeck, ExchangeError> {
    let mut losses = Losses::default();
    let deck = presentation_ml::lift(snapshot, &mut losses)?;
    Ok(ImportedDeck { deck, losses: losses.into_vec() })
}

/// 📖️ The pdf document of a deck, before it is written as bytes.
pub fn deck_to_pdf(deck: &SemioPresentationSnapshot) -> Result<(PdfSnapshot, Vec<Loss>), ExchangeError> {
    let mut losses = template_losses(deck);
    let snapshot = portable::compose(deck, &mut losses)?;
    Ok((snapshot, losses.into_vec()))
}

/// 📖️ The deck of an opened pdf document: the text of each page.
pub fn deck_from_pdf(snapshot: &PdfSnapshot) -> Result<ImportedDeck, ExchangeError> {
    let mut losses = Losses::default();
    let deck = portable::lift(snapshot, &mut losses)?;
    Ok(ImportedDeck { deck, losses: losses.into_vec() })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
