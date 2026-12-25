//! 🫧️ Ephemeral Layout interaction state bound to one exact Blueprint or Preview window.

use crate::canvas::gesture::LayoutPointerGesture;
use crate::modes::edit::tools::transform::LayoutTransformToolState;
use semio_s_artifact_layout_layout_model::LayoutDropPreviewState;
use semio_framework_value_derive::{FromValue, ToValue};

/// 📦️ The most kinds of loss one export report keeps.
pub const LAYOUT_EXPORT_LOSS_ROWS: usize = 8;

/// ⚠️ One kind of content an export changed or lost: its diagnostic code, the first link or frame concerned and how many.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutExportLoss {
    pub code: String,
    pub subject: String,
    pub count: u32,
    #[value(default)]
    pub en: String,
    #[value(default)]
    pub de: String,
}

/// 📋️ What the last export changed or lost: at most [`LAYOUT_EXPORT_LOSS_ROWS`] kinds and the number of kinds left out.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutExportReport {
    pub losses: Vec<LayoutExportLoss>,
    pub more: u32,
}

impl LayoutExportReport {
    /// 🧮️ Groups `(code, subject)` losses by code in first-seen order; `None` for a clean export.
    pub fn of(losses: impl IntoIterator<Item = (String, String)>) -> Option<Self> {
        let mut rows: Vec<LayoutExportLoss> = Vec::new();
        for (code, subject) in losses {
            match rows.iter_mut().find(|row| row.code == code) {
                Some(row) => row.count = row.count.saturating_add(1),
                None => rows.push(LayoutExportLoss { code, subject, count: 1, en: String::new(), de: String::new() }),
            }
        }
        let more = rows.len().saturating_sub(LAYOUT_EXPORT_LOSS_ROWS) as u32;
        rows.truncate(LAYOUT_EXPORT_LOSS_ROWS);
        (!rows.is_empty()).then_some(Self { losses: rows, more })
    }

    /// 💬️ Adds to every refused card what the card itself says about why, in both languages.
    pub fn explained(mut self, issue: impl Fn(&str) -> Option<(String, String)>) -> Self {
        for row in self.losses.iter_mut().filter(|row| row.code.starts_with("layout.export.card-refused.")) {
            (row.en, row.de) = issue(&row.subject).unwrap_or_default();
        }
        self
    }

    /// 🗣️ The report as display lines in the window's language.
    pub fn lines(&self, locale: semio_plugin::Locale) -> Vec<String> {
        let pick = |en: &'static str, de: &'static str| if matches!(locale, semio_plugin::Locale::De) { de } else { en };
        let export = self.losses.iter().any(|row| row.code.starts_with("layout.export."));
        let heading = if export { pick("⚠ The last export changed or lost content", "⚠ Der letzte Export hat Inhalte verändert oder verloren") } else { pick("⚠ The last import changed or left out content", "⚠ Der letzte Import hat Inhalte verändert oder ausgelassen") };
        let mut lines = vec![heading.to_owned()];
        for row in &self.losses {
            if let Some(issue) = row.code.strip_prefix("layout.export.card-refused.") {
                let label = pick("Card could not be drawn, exported as a gray cross", "Karte konnte nicht gezeichnet werden, als graues Kreuz exportiert");
                let reason = match if matches!(locale, semio_plugin::Locale::De) { &row.de } else { &row.en } {
                    text if text.is_empty() => format!("{} {issue}", pick("error code", "Fehlercode")),
                    text => text.clone(),
                };
                let others = if row.count > 1 { format!(" (+{})", row.count - 1) } else { String::new() };
                lines.push(format!("{label}: {}{others} – {reason}", row.subject));
                continue;
            }
            let label = match row.code.as_str() {
                "layout.export.image-placeholder" => pick("Image without preview, shown as a placeholder", "Bild ohne Vorschau, als Platzhalter dargestellt"),
                "layout.export.image-downscaled" => pick("Image reduced to the resolution of the export", "Bild auf die Auflösung des Exports verkleinert"),
                "layout.export.image-unreadable" => pick("Image could not be read at export, shown as a placeholder", "Bild konnte beim Export nicht gelesen werden, als Platzhalter dargestellt"),
                "layout.export.image-dropped" => pick("Image not carried by this format", "Bild wird von diesem Format nicht übernommen"),
                "layout.export.card-geometry-only" => pick("Card exported as geometry only", "Karte nur als Geometrie exportiert"),
                "layout.export.card-outlines" => pick("Card exported as outlines", "Karte als Umrisse exportiert"),
                "layout.export.card-picture" => pick("Card exported as a picture", "Karte als Bild exportiert"),
                "layout.export.original-unavailable" => pick("Original unavailable, exported from the preview", "Original nicht verfügbar, aus der Vorschau exportiert"),
                "layout.export.groups-labelled" => pick("Groups are kept as page labels, other applications show the frames ungrouped", "Gruppen bleiben als Seitenbezeichnung erhalten, andere Programme zeigen die Rahmen ungruppiert"),
                "layout.export.layers-flattened" => pick("The layers of a page are merged into one", "Die Ebenen einer Seite werden zu einer zusammengeführt"),
                "layout.export.other-pages-omitted" => pick("Only one page exported, the others are left out", "Nur eine Seite exportiert, die übrigen fehlen"),
                "layout.import.drawing-as-picture" => pick("Drawing placed as a vector picture, its objects cannot be edited", "Zeichnung als Vektorbild platziert, ihre Objekte sind nicht bearbeitbar"),
                "layout.import.drawing-adjusted" => pick("Parts of the drawing were adjusted or left out", "Teile der Zeichnung wurden angepasst oder ausgelassen"),
                "layout.pdf.editable-projection" => pick("PDF converted to editable content; fonts, effects and annotations need checking", "PDF in bearbeitbare Inhalte umgewandelt; Schriften, Effekte und Anmerkungen prüfen"),
                "layout.pdf.rotated-graphics" => pick("Graphics on rotated PDF pages were left out", "Grafiken auf gedrehten PDF-Seiten wurden ausgelassen"),
                "layout.pdf.compositing" => pick("Transparency effects were simplified", "Transparenzeffekte wurden vereinfacht"),
                "layout.pdf.image" => pick("A PDF image was left out", "Ein PDF-Bild wurde ausgelassen"),
                "layout.pdf.form-xobject" => pick("Reused PDF content was left out", "Wiederverwendete PDF-Inhalte wurden ausgelassen"),
                "layout.pdf.rectangle" => pick("A PDF rectangle was simplified", "Ein PDF-Rechteck wurde vereinfacht"),
                "layout.pdf.path-order" => pick("PDF paths became a page drawing below the frames", "PDF-Pfade wurden zu einer Seitenzeichnung unter den Rahmen"),
                "layout.pdf.unmapped-glyph" => pick("Some characters could not be read", "Einige Zeichen konnten nicht gelesen werden"),
                "layout.pdf.text-matrix" => pick("Skewed or scaled text was simplified", "Geneigter oder skalierter Text wurde vereinfacht"),
                "layout.pdf.empty" => pick("The PDF has no pages", "Das PDF hat keine Seiten"),
                "layout.idml.subset" => pick("Only the supported IDML content was taken", "Nur unterstützte IDML-Inhalte wurden übernommen"),
                "layout.idml.unsupported-item" => pick("An IDML object was left out", "Ein IDML-Objekt wurde ausgelassen"),
                "layout.idml.geometry" => pick("IDML geometry was simplified", "IDML-Geometrie wurde vereinfacht"),
                "layout.idml.groups-dropped" => pick("The frame groups of a page could not be read", "Die Rahmengruppen einer Seite konnten nicht gelesen werden"),
                "layout.idml.groups-pruned" => pick("Frames that were not imported left their groups", "Nicht importierte Rahmen wurden aus ihren Gruppen entfernt"),
                "layout.step.annotation" => pick("STEP annotations were taken as text", "STEP-Anmerkungen wurden als Text übernommen"),
                "layout.step.edge-projection" | "layout.step.xy-projection" => pick("STEP geometry was projected onto the page", "STEP-Geometrie wurde auf die Seite projiziert"),
                "layout.step.geometry" => pick("Some STEP geometry was left out", "Ein Teil der STEP-Geometrie wurde ausgelassen"),
                "layout.step.source-schema" => pick("Unfamiliar STEP schema, please check the result", "Unbekanntes STEP-Schema, bitte Ergebnis prüfen"),
                other => other,
            };
            let others = if row.count > 1 { format!(" (+{})", row.count - 1) } else { String::new() };
            lines.push(format!("{label}: {}{others}", row.subject));
        }
        if self.more > 0 {
            lines.push(format!("+{} {}", self.more, pick("further kinds", "weitere Arten")));
        }
        lines
    }
}

semio_framework_value::artifact_retire_struct!(LayoutExportLoss { code, subject, count, en, de });
semio_framework_value::artifact_retire_struct!(LayoutExportReport { losses, more });

/// 👯️ The last duplication of a window: the copied frames and their copies, pairwise.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutDuplicateRun {
    pub sources: Vec<String>,
    pub copies: Vec<String>,
}

semio_framework_value::artifact_retire_struct!(LayoutDuplicateRun { sources, copies });

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LayoutWindowTransient {
    pub drop_preview: LayoutDropPreviewState,
    /// 🛠️ The Blueprint window's in-flight transform-tool gesture: statechart configuration and open transaction,
    /// persisted between dispatches so one streamed gumball gesture stays ONE transaction; `None` at rest. Boxed: the
    /// window transient publishes through the ephemeral ownership transfer, whose inline bound an inline state exceeds.
    #[value(default)]
    pub transform_tool: Option<Box<LayoutTransformToolState>>,
    /// 📋️ What the last export changed or lost; shown in the Blueprint window until the next export.
    #[value(default)]
    pub export_report: Option<Box<LayoutExportReport>>,
    /// 🔤️ The window's text edit session, empty while nothing was typed.
    #[value(default)]
    pub text_edit: String,
    /// 👯️ The last duplication, whose offset the next one repeats.
    #[value(default)]
    pub duplicate_run: Option<Box<LayoutDuplicateRun>>,
    /// 🖐️ The Blueprint window's pointer gesture from press to release; `None` at rest.
    #[value(default)]
    pub pointer: Option<Box<LayoutPointerGesture>>,
}

semio_framework_value::artifact_retire_struct!(LayoutWindowTransient { drop_preview, transform_tool, export_report, duplicate_run, pointer, text_edit });

semio_plugin::transient_root! {
    state: LayoutWindowTransient,
    mutation: LayoutWindowTransientMutation,
    diff: LayoutWindowTransientDiff,
    owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📐️blueprint/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Layout Window Transient",
    payload_schema: "layout.windowtransient",
    envelope: "s.layout.layout.windowtransient",
    extension: "layoutwindowtransient",
    fields: { drop_preview: LayoutDropPreviewState, transform_tool: Option<Box<LayoutTransformToolState>>, export_report: Option<Box<LayoutExportReport>>, duplicate_run: Option<Box<LayoutDuplicateRun>>, pointer: Option<Box<LayoutPointerGesture>>, text_edit: String },
}

semio_plugin::window_transient_owners! {
    state: LayoutWindowTransient,
    mutation: LayoutWindowTransientMutation,
    windows: {
        LayoutBlueprintWindowTransientOwner => super::LAYOUT_PLAY_WINDOW_BLUEPRINT,
        LayoutPreviewWindowTransientOwner => crate::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW,
    },
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
