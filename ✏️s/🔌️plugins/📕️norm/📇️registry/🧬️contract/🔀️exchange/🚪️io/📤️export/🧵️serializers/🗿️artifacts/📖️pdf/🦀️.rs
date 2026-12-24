//! 📖️ The verification report as PDF.

use crate::report::{Block, Report};
use crate::ExchangeError;
use semio_s_artifact_stdio_pdf_inferences::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources;
use semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::io::export::{encode_pdf, text_document, PdfTextLayout};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfFont;

const SPELLED: &[(char, &str)] = &[
    ('α', "alpha"), ('β', "beta"), ('γ', "gamma"), ('δ', "delta"), ('ε', "epsilon"), ('ζ', "zeta"), ('η', "eta"), ('θ', "theta"), ('κ', "kappa"), ('λ', "lambda"), ('μ', "µ"), ('ν', "nu"), ('ξ', "xi"), ('π', "pi"), ('ρ', "rho"), ('σ', "sigma"), ('τ', "tau"), ('φ', "phi"), ('ϕ', "phi"), ('χ', "chi"), ('ψ', "psi"), ('ω', "omega"),
    ('Δ', "Delta"), ('Σ', "Sum"), ('Φ', "Phi"), ('Ψ', "Psi"), ('Ω', "Omega"), ('∑', "sum"), ('√', "sqrt"), ('≤', "<="), ('≥', ">="), ('≠', "!="), ('≈', "~"), ('∞', "inf"), ('→', "->"), ('−', "-"), ('⋅', "·"), ('∙', "·"),
    ('₀', "0"), ('₁', "1"), ('₂', "2"), ('₃', "3"), ('₄', "4"), ('₅', "5"), ('₆', "6"), ('₇', "7"), ('₈', "8"), ('₉', "9"), ('ₐ', "a"), ('ₑ', "e"), ('⁰', "^0"), ('⁴', "^4"), ('⁵', "^5"), ('⁶', "^6"), ('⁻', "-"),
];

/// 🔤️ `text` in the Latin alphabet of the standard PDF faces; the count names the replaced characters.
pub fn latin(text: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut replaced = 0;
    for character in text.chars() {
        if (' '..='~').contains(&character) || ('\u{a0}'..='\u{ff}').contains(&character) || "–—‘’‚“”„•…€‰‹›Œœ\n".contains(character) {
            out.push(character);
            continue;
        }
        replaced += 1;
        out.push_str(SPELLED.iter().find(|(from, _)| *from == character).map_or("?", |(_, to)| to));
    }
    (out, replaced)
}

const PAGE: (f64, f64) = (595.0, 842.0);
const LINES: usize = 46;

/// 📤️ `report` as A4 PDF pages; the count names the symbols spelled out.
pub fn write(report: &Report) -> Result<(Vec<u8>, usize), ExchangeError> {
    let fail = |reason: String| ExchangeError::new("pdf", reason);
    let font = PdfFont::standard("F1", "Helvetica");
    let resources = NativePdfArtifactResources::default();
    let layout = PdfTextLayout::new(&font, 12.0, &resources).map_err(|error| fail(format!("{error:?}")))?;
    let width = PAGE.0 - 2.0 * (PAGE.0.min(PAGE.1) * 0.1).min(72.0);
    let mut spelled = 0;
    let mut lines = Vec::new();
    let mut push = |text: &str| {
        let (text, replaced) = latin(text);
        spelled += replaced;
        lines.extend(layout.wrap(&text, width));
    };
    push(&report.title);
    for block in &report.blocks {
        push("");
        match block {
            Block::Heading(_, text) => push(&text.to_uppercase()),
            Block::Paragraph(text) => push(text),
            Block::Table { header, rows } => {
                for row in rows {
                    push(&header.iter().zip(row).filter(|(_, value)| !value.is_empty()).map(|(name, value)| format!("{name}: {value}")).collect::<Vec<_>>().join(" | "));
                }
            }
        }
    }
    let pages: Vec<String> = lines.chunks(LINES).map(|page| page.join("\n")).collect();
    let pages: Vec<(f64, f64, &str)> = pages.iter().map(|text| (PAGE.0, PAGE.1, text.as_str())).collect();
    encode_pdf(&text_document(&pages)).map(|bytes| (bytes, spelled)).map_err(|error| fail(format!("{error:?}")))
}
