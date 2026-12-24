//! 📄️ The natural file of the BIM editor: an IFC file. Opening reads IFC 2x3, IFC4 or IFC 4.3 into a model, saving writes IFC4.
//! What the importer could not take over is kept in the model as the issue [`REPORT_ID`], so it is listed with the other issues until the person resolves or deletes it.
//!
//! @see ../📥️import/🏗️ifc — the importer this module calls.

use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::export_ifc4;
use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::stream::IfcCursor;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ClashRef, IssuePriority, IssueStatus, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Issue, ModelSnapshot, View};
use semio_plugin::{MediaError, NaturalFileCodec, NaturalFileStream, NATURAL_FILE_PORT};
use std::collections::BTreeMap;

/// 🪪️ The natural file declaration: IFC, the format the shell routes `.ifc` files by.
pub const CODEC: NaturalFileCodec = NaturalFileCodec { format_kind: "s.stdio.ifc@4", extension: ".ifc", media_type: "application/x-ifc", binary: true };
/// 📏️ The largest IFC file taken through the paged route; see the measured memory per file byte in the ticket.
pub const PAGED_MAXIMUM_BYTES: u32 = 96 * 1024 * 1024;
/// 🧾️ The id of the issue that lists what an import left out.
pub const REPORT_ID: &str = "ifc-import-report";
/// 📏️ The most notes the report spells out; the rest is counted.
pub const REPORT_LINES: usize = 200;
/// 🔢️ The most entity classes the headline of the report names.
pub const REPORT_KINDS: usize = 6;

fn refused(message: impl Into<String>) -> MediaError {
    MediaError::Payload(NATURAL_FILE_PORT.to_string(), message.into())
}

/// 🧮️ How many items the notes leave out and of which entity classes: a note of the form `CLASS: 3 not imported …` counts three, every other note one.
fn summary(notes: &[String]) -> (usize, String) {
    let mut kinds = BTreeMap::<&str, usize>::new();
    for note in notes {
        let mut words = note.split([' ', ':']).filter(|word| !word.is_empty());
        let kind = words.next().unwrap_or_default();
        let count = words.next().and_then(|word| word.parse::<usize>().ok()).filter(|_| note.starts_with(&format!("{kind}: "))).unwrap_or(1);
        *kinds.entry(kind).or_default() += count;
    }
    let total = kinds.values().sum();
    let mut listed = kinds.iter().take(REPORT_KINDS).map(|(kind, count)| format!("{kind} {count}")).collect::<Vec<_>>().join(", ");
    if kinds.len() > REPORT_KINDS {
        listed.push_str(", …");
    }
    (total, listed)
}

fn report(model: &mut ModelSnapshot, notes: &[String]) {
    if notes.is_empty() {
        return;
    }
    let mut description = notes.iter().take(REPORT_LINES).cloned().collect::<Vec<_>>().join("\n");
    if notes.len() > REPORT_LINES {
        description.push_str(&format!("\n… +{}", notes.len() - REPORT_LINES));
    }
    let (total, kinds) = summary(notes);
    model.issues.cold_insert(
        REPORT_ID.to_string(),
        Issue {
            title: format!("IFC import: {total} not imported ({kinds}) / IFC-Import: {total} nicht übernommen ({kinds})"),
            description,
            status: IssueStatus::Open,
            priority: IssuePriority::Low,
            assignee: String::new(),
            author: "IFC".to_string(),
            created: "1970-01-01".to_string(),
            labels: vec!["IFC".to_string()],
            elements: Vec::new(),
            clash: None::<ClashRef>,
            viewpoint: None,
        },
    );
}

/// 🗺️ Gives every storey without a floor plan one named after it, so an opened file shows its plan.
fn plan_views(model: &mut ModelSnapshot) {
    let bare: Vec<(String, String, String)> = model.storeys.iter().filter(|(id, _)| !model.views.values().any(|view| view.kind == ViewKind::Plan && view.storey.as_ref() == Some(*id))).map(|(id, storey)| (id.clone(), storey.building.clone(), storey.name.clone())).collect();
    for (storey, building, name) in bare {
        let free = |base: String, joined: fn(&str, usize) -> String, taken: &dyn Fn(&str) -> bool| std::iter::once(base.clone()).chain((2..).map(|count| joined(&base, count))).find(|candidate| !taken(candidate)).unwrap_or(base);
        let id = free(format!("v-plan-{storey}"), |base, count| format!("{base}-{count}"), &|id| model.views.contains_key(id));
        let title = free(name, |base, count| format!("{base} ({count})"), &|title| model.views.values().any(|view| view.building == building && view.name == title));
        model.views.cold_insert(id, View::of_storey(&building, &title, ViewKind::Plan, &storey));
    }
}

/// 📥️ The model of the bytes of an IFC 2x3, IFC4 or IFC 4.3 file, with the import report when something was left out; the file is read by the incremental [`IfcCursor`].
pub fn decode(bytes: &[u8]) -> Result<ModelSnapshot, MediaError> {
    let mut stream = IfcStream::default();
    stream.push(bytes)?;
    loop {
        if let Some(model) = stream.finish()? {
            return Ok(model);
        }
    }
}

/// 🌊️ The IFC parser the natural decode routes feed slice by slice.
#[derive(Default)]
pub struct IfcStream(IfcCursor);

/// 🌱️ A fresh parser for one file.
pub fn stream() -> Box<dyn NaturalFileStream<ModelSnapshot>> {
    Box::<IfcStream>::default()
}

impl NaturalFileStream<ModelSnapshot> for IfcStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        self.0.push(chunk).map_err(refused)
    }

    fn finish(&mut self) -> Result<Option<ModelSnapshot>, MediaError> {
        Ok(self.0.finish_step().map_err(refused)?.map(|(mut model, notes)| {
            report(&mut model, &notes);
            plan_views(&mut model);
            model
        }))
    }
}

/// 📤️ The IFC4 file of `model`.
pub fn encode(model: &ModelSnapshot) -> Result<Vec<u8>, MediaError> {
    export_ifc4(model).map(|(bytes, _)| bytes).map_err(refused)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
