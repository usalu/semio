//! 📑️ The verification report of one norm document: summary, governing check, results with clause references and inputs; the DOCX and PDF leaves write it.

use crate::io::export;
use crate::leaves::{cell_text, flatten, path_text, Schema};
use crate::{ExchangeError, ExchangeFile};
use semio_framework_value::DslValue;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, Quantity};
pub use semio_ui_locale::Locale;

/// 🧱️ One block of a report, rendered the same way into every format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(u8, String),
    Paragraph(String),
    Table { header: Vec<String>, rows: Vec<Vec<String>> },
}

/// 📑️ A report ready to be written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub title: String,
    pub blocks: Vec<Block>,
}

/// 🔤️ The formats a report is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportFormat {
    Docx,
    Pdf,
}

impl ReportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Pdf => "pdf",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Pdf => "application/pdf",
        }
    }

    pub fn of_name(name: &str) -> Option<Self> {
        let extension = name.rsplit('.').next().unwrap_or(name).to_ascii_lowercase();
        [Self::Docx, Self::Pdf].into_iter().find(|format| format.extension() == extension)
    }
}

fn say(locale: Locale, en: &'static str, de: &'static str) -> String {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
    .to_string()
}

/// 🚦️ The word for a check status.
pub fn status_text(status: CheckStatus, locale: Locale) -> String {
    match status {
        CheckStatus::Pass => say(locale, "Passed", "Erfüllt"),
        CheckStatus::Warning => say(locale, "Close to the limit", "Nahe am Grenzwert"),
        CheckStatus::Fail => say(locale, "Failed", "Nicht erfüllt"),
        CheckStatus::NotApplicable => say(locale, "Not applicable", "Nicht anwendbar"),
        CheckStatus::UnverifiedBasis => say(locale, "Unverified basis", "Ungeprüfte Grundlage"),
        CheckStatus::Info => say(locale, "Information", "Information"),
    }
}

/// 👑️ The check that governs the design: the highest utilisation among the failed checks, else among all checks that carry a verdict.
pub fn governing(report: &CheckReport) -> Option<&CheckResult> {
    let highest = |checks: Vec<&'_ CheckResult>| checks.into_iter().fold(None::<&CheckResult>, |best, check| if best.map_or(true, |best| check.utilization > best.utilization) { Some(check) } else { best });
    let rated: Vec<&CheckResult> = report.checks.iter().filter(|check| !matches!(check.status, CheckStatus::NotApplicable | CheckStatus::Info)).collect();
    let failed: Vec<&CheckResult> = rated.iter().copied().filter(|check| check.status == CheckStatus::Fail).collect();
    highest(if failed.is_empty() { rated } else { failed })
}

/// 🏗️ Assembles the verification report of `report` over `inputs`; `quantity` is the unit formatting of the norm editors.
pub fn verification_report(norm: &str, report: &CheckReport, inputs: &DslValue, schema: &Schema, locale: Locale, quantity: &dyn Fn(&Quantity) -> String) -> Report {
    let title = format!("{norm} - {}", say(locale, "Verification report", "Nachweisbericht"));
    let summary = &report.summary;
    let verdict = if summary.complies { say(locale, "All checks are satisfied.", "Alle Nachweise sind erfüllt.") } else { say(locale, "Not all checks are satisfied.", "Nicht alle Nachweise sind erfüllt.") };
    let mut blocks = vec![
        Block::Heading(1, say(locale, "Summary", "Zusammenfassung")),
        Block::Paragraph(verdict),
        Block::Table {
            header: vec![say(locale, "Result", "Ergebnis"), say(locale, "Count", "Anzahl")],
            rows: [(CheckStatus::Pass, summary.pass), (CheckStatus::Warning, summary.warning), (CheckStatus::Fail, summary.fail), (CheckStatus::UnverifiedBasis, summary.unverified), (CheckStatus::NotApplicable, summary.not_applicable), (CheckStatus::Info, summary.info)]
                .into_iter()
                .map(|(status, count)| vec![status_text(status, locale), count.to_string()])
                .collect(),
        },
        Block::Heading(1, say(locale, "Governing check", "Maßgebender Nachweis")),
    ];
    match governing(report) {
        Some(check) => {
            blocks.push(Block::Paragraph(format!("{} ({})", check.title.resolve(&locale), check.clause.text(&locale))));
            blocks.push(Block::Paragraph(format!(
                "{}: {}; {}: {}; {}: {:.3}; {}",
                say(locale, "Computed", "Vorhanden"),
                quantity(&check.computed),
                say(locale, "Limit", "Grenzwert"),
                quantity(&check.limit),
                say(locale, "Utilisation", "Ausnutzung"),
                check.utilization,
                status_text(check.status, locale)
            )));
            blocks.push(Block::Paragraph(check.explanation.resolve(&locale).to_string()));
        }
        None => blocks.push(Block::Paragraph(say(locale, "No check carries a verdict.", "Kein Nachweis hat ein Ergebnis."))),
    }
    blocks.push(Block::Heading(1, say(locale, "Results", "Ergebnisse")));
    blocks.push(Block::Table {
        header: vec![say(locale, "Clause", "Abschnitt"), say(locale, "Check", "Nachweis"), say(locale, "Subject", "Bauteil"), say(locale, "Computed", "Vorhanden"), say(locale, "Limit", "Grenzwert"), say(locale, "Utilisation", "Ausnutzung"), "Status".to_string()],
        rows: report
            .checks
            .iter()
            .map(|check| vec![check.clause.text(&locale), check.title.resolve(&locale).to_string(), check.subject.label.resolve(&locale).to_string(), quantity(&check.computed), quantity(&check.limit), format!("{:.3}", check.utilization), status_text(check.status, locale)])
            .collect(),
    });
    let unverified = report.unverified_ndps();
    if !unverified.is_empty() {
        blocks.push(Block::Heading(1, say(locale, "Unverified national parameters", "Ungeprüfte nationale Parameter")));
        blocks.push(Block::Paragraph(unverified.join(", ")));
    }
    blocks.push(Block::Heading(1, say(locale, "Inputs", "Eingaben")));
    blocks.push(Block::Table { header: vec![say(locale, "Field", "Feld"), say(locale, "Value", "Wert")], rows: flatten(inputs).into_iter().map(|(path, leaf)| vec![path_text(&path), cell_text(&leaf, schema.kind(&path))]).collect() });
    Report { title, blocks }
}

/// 🖨️ Writes `report` as `stem.<extension>`; the second value counts the symbols the format could not hold and were spelled out.
pub fn write_report(report: &Report, format: ReportFormat, stem: &str) -> Result<(ExchangeFile, usize), ExchangeError> {
    let (bytes, spelled) = match format {
        ReportFormat::Docx => export::docx::write(report)?,
        ReportFormat::Pdf => export::pdf::write(report)?,
    };
    Ok((ExchangeFile { name: format!("{stem}.{}", format.extension()), mime: format.mime(), bytes }, spelled))
}
