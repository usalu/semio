//! 📤️ Serializes `WriterSnapshot` into `s.stdio.semio@v1/text`: Markdown marks become run marks, block structure stays as literal line prefixes.

use crate::standards::v1::subsets::any::io::rich_text::{push_run, read_inlines, Losses, MarkedRun};
use crate::{writer_text, WriterSnapshot};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_stdio_md::schema::snapshot::MdBlock;
use semio_s_artifact_stdio_md::MdSnapshot;
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::{SemioTextMark, SemioTextMarkKind, SemioTextRun, SemioTextSnapshot};

pub const SEMIO_TEXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("text") };

fn flatten(blocks: &[MdBlock], separator: &str, runs: &mut Vec<MarkedRun>, losses: &mut Losses) {
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            push_run(runs, MarkedRun::plain(separator));
        }
        match block {
            MdBlock::Heading { inlines, .. } => {
                losses.note("writer.io.heading-level-dropped", "Text runs have no headings.");
                read_inlines(inlines, &MarkedRun::default(), "\n", runs, losses);
            }
            MdBlock::Paragraph { inlines } => read_inlines(inlines, &MarkedRun::default(), "\n", runs, losses),
            MdBlock::List { ordered, start, items, .. } => {
                for (number, item) in (start.unwrap_or(1)..).zip(items.iter()) {
                    if number > start.unwrap_or(1) {
                        push_run(runs, MarkedRun::plain("\n"));
                    }
                    let marker = if *ordered { format!("{number}. ") } else { "- ".to_string() };
                    push_run(runs, MarkedRun::plain(marker.clone()));
                    flatten(item, &format!("\n{}", " ".repeat(marker.len())), runs, losses);
                }
            }
            MdBlock::CodeBlock { info, literal } => {
                if info.is_some() {
                    losses.note("writer.io.code-language-dropped", "Text runs have no code language.");
                }
                push_run(runs, MarkedRun { code: true, ..MarkedRun::plain(literal.clone()) });
            }
            MdBlock::BlockQuote { blocks } => {
                losses.note("writer.io.quote-dropped", "Text runs have no block quotes.");
                flatten(blocks, separator, runs, losses);
            }
            MdBlock::ThematicBreak => losses.note("writer.io.thematic-break-dropped", "Text runs have no horizontal rule."),
            MdBlock::HtmlBlock { raw } => {
                losses.note("writer.io.html-as-text", "Raw HTML is kept as literal text.");
                push_run(runs, MarkedRun::plain(raw.clone()));
            }
        }
    }
}

/// 🔠️ The marked runs a Markdown text reads as.
pub fn markdown_runs(text: &str, losses: &mut Losses) -> Vec<MarkedRun> {
    let mut runs = Vec::new();
    flatten(&MdSnapshot::from_text(text).blocks, "\n\n", &mut runs, losses);
    runs
}

fn text_run(run: MarkedRun) -> SemioTextRun {
    let mark = |kind| SemioTextMark { kind, href: String::new() };
    let mut marks = Vec::new();
    if run.bold {
        marks.push(mark(SemioTextMarkKind::Bold));
    }
    if run.italic {
        marks.push(mark(SemioTextMarkKind::Italic));
    }
    if run.code {
        marks.push(mark(SemioTextMarkKind::Code));
    }
    if let Some(href) = run.link {
        marks.push(SemioTextMark { kind: SemioTextMarkKind::Link, href });
    }
    SemioTextRun { language: String::new(), content: run.text, marks }
}

/// 🔤️ The text a Writer snapshot stands for.
pub fn writer_runs(from: &WriterSnapshot, losses: &mut Losses) -> SemioTextSnapshot {
    losses.identity();
    let text = writer_text(from);
    let runs = if from.language_id == "markdown" {
        markdown_runs(&text, losses)
    } else {
        if !matches!(from.language_id.as_str(), "" | "plaintext") {
            losses.note("writer.io.language-id-dropped", "Text runs carry natural languages, not the Writer language id.");
        }
        let mut runs = Vec::new();
        push_run(&mut runs, MarkedRun::plain(text));
        runs
    };
    SemioTextSnapshot { runs: runs.into_iter().map(text_run).collect(), ..SemioTextSnapshot::default() }
}

//#region 🔖️Serializer
pub struct WriterIntoSemioText;
impl Serializer<WriterSnapshot> for WriterIntoSemioText {
    const INTO: Dialect = SEMIO_TEXT_DIALECT;
    /// 🪧️ Lossy: text runs carry no Writer identity.
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &WriterSnapshot, _: &ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let mut losses = Losses::default();
        let text = writer_runs(from, &mut losses);
        Ok(IoOutcome { value: IoPayload::Binary(<SemioTextSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&text)), diagnostics: losses.into_diagnostics() })
    }
}
//#endregion 🔖️Serializer
