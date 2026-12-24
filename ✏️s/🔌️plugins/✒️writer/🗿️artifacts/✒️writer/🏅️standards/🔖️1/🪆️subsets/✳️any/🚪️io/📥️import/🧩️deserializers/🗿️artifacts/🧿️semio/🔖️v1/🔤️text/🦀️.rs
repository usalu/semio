//! 📥️ Deserializes `WriterSnapshot` from `s.stdio.semio@v1/text`: unmarked runs become plain text, marked runs become Markdown text.

use crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1::text::{markdown_runs, SEMIO_TEXT_DIALECT};
use crate::standards::v1::subsets::any::io::rich_text::{normalize_runs, packed, refused, render_markdown, write_inlines, Losses, MarkedRun};
use crate::{writer_snapshot_with_text, WriterSnapshot, WRITER_DOCUMENT_SCHEMA};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_stdio_md::schema::snapshot::MdBlock;
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::{SemioTextMarkKind, SemioTextRun, SemioTextSnapshot};

fn marked_run(run: &SemioTextRun, losses: &mut Losses) -> MarkedRun {
    if !run.language.is_empty() {
        losses.note("writer.io.run-language-dropped", "Writer text has no per-run natural language.");
    }
    let mut marked = MarkedRun::plain(run.content.clone());
    for mark in &run.marks {
        match mark.kind {
            SemioTextMarkKind::Bold => marked.bold = true,
            SemioTextMarkKind::Italic => marked.italic = true,
            SemioTextMarkKind::Code => marked.code = true,
            SemioTextMarkKind::Link => marked.link = Some(mark.href.clone()),
        }
    }
    marked
}

/// 🧵️ Spells runs line by line, so line prefixes and blank lines stay as written.
fn markdown_text(runs: &[MarkedRun]) -> String {
    let mut lines = vec![Vec::new()];
    for run in runs {
        for (index, line) in run.text.split('\n').enumerate() {
            if index > 0 {
                lines.push(Vec::new());
            }
            if let Some(current) = lines.last_mut() {
                current.push(MarkedRun { text: line.into(), ..run.clone() });
            }
        }
    }
    lines.iter().map(|line| render_markdown(vec![MdBlock::Paragraph { inlines: write_inlines(line) }])).collect::<Vec<_>>().join("\n")
}

/// 🗒️ The smallest Writer document holding the runs.
pub fn text_writer(text: &SemioTextSnapshot, losses: &mut Losses) -> WriterSnapshot {
    let runs: Vec<MarkedRun> = text.runs.iter().map(|run| marked_run(run, losses)).collect();
    let (body, language_id) = if runs.iter().any(MarkedRun::is_marked) {
        let body = markdown_text(&runs);
        if normalize_runs(&markdown_runs(&body, &mut Losses::default())) != normalize_runs(&runs) {
            losses.note("writer.io.markdown-literal-reinterpreted", "Some literal characters or spaces read as Markdown syntax in the Writer text.");
        }
        (body, "markdown")
    } else {
        (runs.iter().map(|run| run.text.as_str()).collect(), "plaintext")
    };
    writer_snapshot_with_text(WRITER_DOCUMENT_SCHEMA, "text-import", language_id, "writer://text-import", &body)
}

//#region 🔖️Deserializer
pub struct SemioTextIntoWriter;
impl Deserializer<WriterSnapshot> for SemioTextIntoWriter {
    const FROM: Dialect = SEMIO_TEXT_DIALECT;
    /// 🪧️ Lossy: per-run natural languages have no place in Writer text.
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<WriterSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let bytes = packed(payload, "SemioTextIntoWriter")?;
        let text = <SemioTextSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(format!("SemioTextIntoWriter: {error}")))?;
        let mut losses = Losses::default();
        let value = text_writer(&text, &mut losses);
        Ok(IoOutcome { value, diagnostics: losses.into_diagnostics() })
    }
}
//#endregion 🔖️Deserializer
