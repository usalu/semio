//! 🔠️ What the Writer conversions to and from `s.stdio.semio` share: marked runs over Markdown inlines and typed loss diagnostics.

use semio_framework::io_schema::{IoError, IoPayload};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_md::schema::snapshot::{MdBlock, MdInline};
use semio_s_artifact_stdio_md::{MdSnapshot, STDIO_MD_DOCUMENT_SCHEMA};
use std::collections::BTreeMap;

/// 🧾️ One typed warning per kind of information a conversion drops.
#[derive(Default)]
pub struct Losses(BTreeMap<&'static str, &'static str>);

impl Losses {
    /// 📌️ Records a kind of loss once.
    pub fn note(&mut self, code: &'static str, message: &'static str) {
        self.0.insert(code, message);
    }

    /// 🪪️ The Writer identity never leaves the Writer snapshot.
    pub fn identity(&mut self) {
        self.note("writer.io.identity-dropped", "The Writer schema, id and uri have no place in the target.");
    }

    /// 📤️ The recorded kinds as diagnostics, ordered by code.
    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.0.into_iter().map(|(code, message)| Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: message.into(), expected: None, scope: FaultScope::default() }).collect()
    }
}

/// 🖊️ A run of literal text with the marks Markdown can spell.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkedRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: Option<String>,
}

impl MarkedRun {
    /// ✍️ An unmarked run.
    pub fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }

    /// 🔎️ Whether any mark is set.
    pub fn is_marked(&self) -> bool {
        self.bold || self.italic || self.code || self.link.is_some()
    }

    fn same_marks(&self, other: &Self) -> bool {
        self.bold == other.bold && self.italic == other.italic && self.code == other.code && self.link == other.link
    }
}

/// 🧲️ Appends a run, joining it to the previous one when their marks agree.
pub fn push_run(runs: &mut Vec<MarkedRun>, run: MarkedRun) {
    if run.text.is_empty() {
        return;
    }
    match runs.last_mut() {
        Some(last) if last.same_marks(&run) => last.text.push_str(&run.text),
        _ => runs.push(run),
    }
}

/// 📏️ Moves every line break into its own unmarked run and joins equal neighbours.
pub fn normalize_runs(runs: &[MarkedRun]) -> Vec<MarkedRun> {
    let mut out = Vec::new();
    for run in runs {
        for (index, line) in run.text.split('\n').enumerate() {
            if index > 0 {
                push_run(&mut out, MarkedRun::plain("\n"));
            }
            push_run(&mut out, MarkedRun { text: line.into(), ..run.clone() });
        }
    }
    out
}

/// 📥️ Flattens Markdown inlines into marked runs; `soft_break` is what a soft line break becomes.
pub fn read_inlines(inlines: &[MdInline], marks: &MarkedRun, soft_break: &str, runs: &mut Vec<MarkedRun>, losses: &mut Losses) {
    let with = |text: &str| MarkedRun { text: text.into(), ..marks.clone() };
    for inline in inlines {
        match inline {
            MdInline::Text { text } => push_run(runs, with(text)),
            MdInline::Emphasis { inlines } => read_inlines(inlines, &MarkedRun { italic: true, ..marks.clone() }, soft_break, runs, losses),
            MdInline::Strong { inlines } => read_inlines(inlines, &MarkedRun { bold: true, ..marks.clone() }, soft_break, runs, losses),
            MdInline::Code { literal } => push_run(runs, MarkedRun { code: true, ..with(literal) }),
            MdInline::Link { text, url, title } => {
                if title.is_some() {
                    losses.note("writer.io.link-title-dropped", "Link titles have no place in the target.");
                }
                read_inlines(text, &MarkedRun { link: Some(url.clone()), ..marks.clone() }, soft_break, runs, losses);
            }
            MdInline::Image { alt, url, .. } => {
                losses.note("writer.io.image-reference-only", "A Markdown image carries no image data; it became a link with its alternative text.");
                push_run(runs, MarkedRun { link: Some(url.clone()), ..with(if alt.is_empty() { url } else { alt }) });
            }
            MdInline::SoftBreak => push_run(runs, MarkedRun::plain(soft_break)),
            MdInline::HardBreak => push_run(runs, MarkedRun::plain("\n")),
            MdInline::HtmlInline { raw } => {
                losses.note("writer.io.html-as-text", "Raw HTML is kept as literal text.");
                push_run(runs, with(raw));
            }
        }
    }
}

/// 📤️ Spells one line-break-free run as Markdown inlines. Bold italic nests `_` inside `**`, since the CommonMark codec reads `***` wrongly.
fn write_inline(run: &MarkedRun) -> MdInline {
    let mut node = if run.code { MdInline::Code { literal: run.text.clone() } } else { MdInline::Text { text: run.text.clone() } };
    node = match (run.bold, run.italic) {
        (true, true) => MdInline::Strong { inlines: vec![MdInline::Text { text: "_".into() }, node, MdInline::Text { text: "_".into() }] },
        (true, false) => MdInline::Strong { inlines: vec![node] },
        (false, true) => MdInline::Emphasis { inlines: vec![node] },
        (false, false) => node,
    };
    match &run.link {
        Some(url) => MdInline::Link { text: vec![node], url: url.clone(), title: None },
        None => node,
    }
}

/// 📤️ Spells normalized runs as Markdown inlines, line breaks as hard breaks.
pub fn write_inlines(runs: &[MarkedRun]) -> Vec<MdInline> {
    let mut out = Vec::new();
    for run in normalize_runs(runs) {
        for (index, line) in run.text.split('\n').enumerate() {
            if index > 0 {
                out.push(MdInline::HardBreak);
            }
            if !line.is_empty() {
                out.push(write_inline(&MarkedRun { text: line.into(), ..run.clone() }));
            }
        }
    }
    out
}

/// 🖨️ Renders Markdown blocks through the CommonMark codec.
pub fn render_markdown(blocks: Vec<MdBlock>) -> String {
    MdSnapshot { schema: STDIO_MD_DOCUMENT_SCHEMA.into(), blocks }.to_text()
}

/// 📨️ Reads the pack bytes of a native or hub payload.
pub fn packed<'a>(payload: &'a IoPayload, who: &str) -> Result<&'a [u8], IoError> {
    match payload {
        IoPayload::Binary(bytes) => Ok(bytes),
        IoPayload::Text(_) => Err(refused(format!("{who}: expected a binary payload"))),
    }
}

/// 🚫️ A typed refusal for an unreadable payload.
pub fn refused(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}
