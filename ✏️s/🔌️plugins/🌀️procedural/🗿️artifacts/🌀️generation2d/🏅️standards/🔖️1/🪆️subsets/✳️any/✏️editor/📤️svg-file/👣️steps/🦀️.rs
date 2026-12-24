//! 👣️ The turns of one retained export: one wire, one rendered drawing or one writer turn each, over the captured
//! evaluation channels. Releasing it at any turn is how a cancelled export ends.

use semio_framework_artifact_flow_flow::FlowHostSnapshot;
use semio_os_flow::neural::EvalChannels;

use crate::formats::{DrawingWriter, ExportFormat, ExportSource, ExportedFile, Noticed, WriterStep};
use crate::selector::delivered_drawing_handles;

/// 🚫️ The evaluation the export reads did not complete.
pub const EVALUATION_FAILED: &str = "evaluation of the committed drawing failed / die Auswertung der gespeicherten Zeichnung ist fehlgeschlagen";
/// 🫙️ No wire delivers a drawing into an output widget.
pub const NO_DRAWING: &str = "the committed document evaluates to no drawing / das gespeicherte Dokument ergibt keine Zeichnung";

/// 👣️ The progress of one export and the writer holding its file.
#[derive(Default)]
pub struct ExportSteps {
    wire: usize,
    handles: Vec<String>,
    rendered: usize,
    writer: Option<Box<dyn DrawingWriter>>,
}

impl ExportSteps {
    /// 📶️ The stage id and its English and German preview for a graph of `wires` wires.
    pub fn stage(&self, wires: usize) -> (&'static str, &'static [u8]) {
        if self.wire < wires {
            ("export-collect", br#"{"en":"Collecting drawings","de":"Zeichnungen werden gesammelt"}"#)
        } else if self.rendered < self.handles.len() {
            ("export-render", br#"{"en":"Rendering drawings","de":"Zeichnungen werden aufbereitet"}"#)
        } else {
            ("export-write", br#"{"en":"Writing the file","de":"Datei wird geschrieben"}"#)
        }
    }

    /// ⏭️ The delivered handle the next turn renders, once every wire is collected.
    pub fn next_handle(&self, snapshot: &FlowHostSnapshot) -> Option<&str> {
        (self.wire >= snapshot.synapses.len()).then(|| self.handles.get(self.rendered).map(String::as_str)).flatten()
    }

    /// ✂️ How many shapes of the delivered drawings were too large to read from their owner.
    pub fn omitted(&self) -> usize {
        self.handles.iter().filter_map(|handle| semio_os_flow::drawing_scene_read(handle)).map(|read| read.omitted).sum()
    }

    /// ▶️ One turn; `scene` renders a delivered handle. The file arrives with the last turn.
    pub fn turn(&mut self, format: &ExportFormat, snapshot: &FlowHostSnapshot, channels: &EvalChannels, scene: impl FnOnce(&str) -> String) -> Result<Option<Noticed<ExportedFile>>, String> {
        if self.wire < snapshot.synapses.len() {
            delivered_drawing_handles(snapshot, channels, self.wire, &mut self.handles)?;
            self.wire += 1;
            return Ok(None);
        }
        if self.handles.is_empty() {
            return Err(NO_DRAWING.into());
        }
        let ExportSource::Drawing(writer) = format.source else { return Err(NO_DRAWING.into()) };
        let writer = self.writer.get_or_insert_with(writer);
        if let Some(handle) = self.handles.get(self.rendered) {
            writer.push_scene(&scene(handle))?;
            self.rendered += 1;
            return Ok(None);
        }
        Ok(match writer.step()? {
            WriterStep::Progress => None,
            WriterStep::Done(file) => Some(file),
        })
    }

    /// 📏️ Bytes of the handles and of the buffers the writer holds.
    pub fn held_bytes(&self) -> usize {
        self.handles.capacity() * size_of::<String>() + self.handles.iter().map(String::capacity).sum::<usize>() + self.writer.as_ref().map_or(0, |writer| writer.held_bytes())
    }

    /// 📦️ Whether anything is left to release.
    pub fn holds_output(&self) -> bool {
        self.handles.capacity() > 0 || self.writer.is_some()
    }

    /// ♻️ Drops the handles and the writer.
    pub fn release(&mut self) {
        self.handles = Vec::new();
        self.writer = None;
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
