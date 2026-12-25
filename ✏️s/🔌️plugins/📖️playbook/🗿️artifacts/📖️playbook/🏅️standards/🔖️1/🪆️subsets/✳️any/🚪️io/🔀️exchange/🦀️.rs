//! 🔁️ Playbook files in and out: the one mapping between a composed playbook and the document exchange model. A playbook
//! is a heading per playbook, step and block, each followed by a list of its attributes and then its prose (a step's
//! description, a block's text). Json is the whole composed playbook. What a file cannot hold comes back as a [`PlaybookNotice`].

use crate::{PlaybookBlock, PlaybookBlockOption, PlaybookBlockRules, PlaybookBlockScore, PlaybookExpr, PlaybookSpec, PlaybookStep, PlaybookVectorField, PLAYBOOK_DOCUMENT_SCHEMA};
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_exchange_document::{export_document, import_document, DocBlock, DocListItem, DocRun, DocumentFormat, Language, Loss, LossKind, Losses, SemioDocumentSnapshot};
use std::collections::BTreeSet;

const PREAMBLE_KEYS: &[&str] = &["id", "version", "schema", "title"];
const STEP_KEYS: &[&str] = &["id", "title", "description", "condition"];
const BLOCK_KEYS: &[&str] = &["id", "kind", "label", "description", "required", "placeholder", "default", "min", "max", "step", "unit", "text", "options", "fields", "schema", "src", "accept", "exampleId", "params", "condition", "rules", "appearance", "allowOther", "rows", "alt", "expression", "score"];
const EMPTY_HEADING: &str = "\u{2014}";

/// 🩺️ One thing a file could not hold, in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaybookNotice {
    pub code: String,
    pub english: String,
    pub german: String,
}

impl PlaybookNotice {
    fn from_loss(loss: &Loss) -> Self {
        Self { code: loss.code().to_string(), english: loss.message(Language::En), german: loss.message(Language::De) }
    }
}

fn notices_of(losses: &[Loss]) -> Vec<PlaybookNotice> {
    losses.iter().map(PlaybookNotice::from_loss).collect()
}

/// ⛔️ Why a file could not be written or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaybookExchangeError(pub String);

impl std::fmt::Display for PlaybookExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PlaybookExchangeError {}

fn failure(error: impl std::fmt::Display) -> PlaybookExchangeError {
    PlaybookExchangeError(error.to_string())
}

/// 📁️ The formats a playbook is exported to; every one but PDF is also imported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybookFileFormat {
    Docx,
    Html,
    Json,
    Md,
    Pdf,
    Txt,
}

impl PlaybookFileFormat {
    pub const ALL: [Self; 6] = [Self::Docx, Self::Html, Self::Json, Self::Md, Self::Pdf, Self::Txt];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Html => "html",
            Self::Json => "json",
            Self::Md => "md",
            Self::Pdf => "pdf",
            Self::Txt => "txt",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Html => "text/html",
            Self::Json => "application/json",
            Self::Md => "text/markdown",
            Self::Pdf => "application/pdf",
            Self::Txt => "text/plain",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "docx" => Some(Self::Docx),
            "html" | "htm" => Some(Self::Html),
            "json" => Some(Self::Json),
            "md" | "markdown" => Some(Self::Md),
            "pdf" => Some(Self::Pdf),
            "txt" => Some(Self::Txt),
            _ => None,
        }
    }

    fn document_format(self) -> Option<DocumentFormat> {
        match self {
            Self::Docx => Some(DocumentFormat::Docx),
            Self::Html => Some(DocumentFormat::Html),
            Self::Md => Some(DocumentFormat::Md),
            Self::Pdf => Some(DocumentFormat::Pdf),
            Self::Txt => Some(DocumentFormat::Txt),
            Self::Json => None,
        }
    }
}

/// 📤️ One written file.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaybookExportedFile {
    pub name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
    pub notices: Vec<PlaybookNotice>,
}

/// 📥️ One read file.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaybookImportedFile {
    pub spec: PlaybookSpec,
    pub notices: Vec<PlaybookNotice>,
}

//#region 🔖️Values
/// 🧵️ Double blanks escaped, so a format that collapses white space keeps a json literal intact.
fn squeeze(mut json: String) -> String {
    while json.contains("  ") {
        json = json.replace("  ", " \\u0020");
    }
    json
}

fn literal(value: &str) -> String {
    squeeze(semio_framework_pack_json::to_json_string(&value.to_string()))
}

fn plain(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.starts_with('"') && !value.contains("  ") && !value.chars().any(char::is_control)
}

fn scalar(value: &str) -> String {
    if plain(value) { value.to_string() } else { literal(value) }
}

fn part(value: &str) -> String {
    if plain(value) && !value.contains(';') { value.to_string() } else { literal(value) }
}

fn unquote(value: &str) -> Option<String> {
    if value.starts_with('"') {
        semio_framework_pack_json::from_json_str::<String>(value, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
    } else {
        Some(value.to_string())
    }
}

fn split_attribute(line: &str) -> Option<(&str, &str)> {
    match line.split_once(": ") {
        Some((key, value)) => Some((key, value)),
        None => line.strip_suffix(':').map(|key| (key, "")),
    }
}

/// 🔎️ Whether a line reads as an attribute, so prose holding it has to travel as an attribute value instead.
fn looks_attribute(line: &str) -> bool {
    line.starts_with("value=") || line.starts_with("key=") || split_attribute(line).is_some_and(|(key, _)| PREAMBLE_KEYS.contains(&key) || STEP_KEYS.contains(&key) || BLOCK_KEYS.contains(&key))
}

fn prose_lines(value: &str) -> Option<Vec<&str>> {
    let lines: Vec<&str> = value.split('\n').collect();
    lines.iter().all(|line| plain(line) && !looks_attribute(line)).then_some(lines)
}

fn record(entries: &[(&str, Option<String>)]) -> String {
    entries.iter().filter_map(|(key, value)| value.as_ref().map(|value| format!("{key}={value}"))).collect::<Vec<_>>().join("; ")
}

fn parse_record(line: &str) -> Option<Vec<(String, String)>> {
    let mut rest = line;
    let mut entries = Vec::new();
    while !rest.is_empty() {
        let (key, after) = rest.split_once('=')?;
        let end = if after.starts_with('"') {
            let mut escaped = false;
            after.char_indices().skip(1).find(|(_, character)| {
                let closing = *character == '"' && !escaped;
                escaped = *character == '\\' && !escaped;
                closing
            })?.0 + 1
        } else {
            after.find("; ").unwrap_or(after.len())
        };
        entries.push((key.to_string(), unquote(&after[..end])?));
        rest = after[end..].strip_prefix("; ").unwrap_or(&after[end..]);
    }
    Some(entries)
}
//#endregion 🔖️Values

//#region 🔖️Write
fn paragraph(text: impl Into<String>) -> DocBlock {
    DocBlock::Paragraph { style_id: None, runs: vec![DocRun::plain(text.into())] }
}

fn list(items: Vec<Vec<DocBlock>>) -> DocBlock {
    DocBlock::List { ordered: false, items: items.into_iter().map(|blocks| DocListItem { blocks }).collect() }
}

#[derive(Default)]
struct Attributes(Vec<Vec<DocBlock>>);

impl Attributes {
    fn add(&mut self, key: &str, value: String) {
        self.0.push(vec![paragraph(format!("{key}: {value}"))]);
    }

    fn optional(&mut self, key: &str, value: Option<String>) {
        if let Some(value) = value {
            self.add(key, value);
        }
    }

    fn nested(&mut self, key: &str, rows: Vec<String>) {
        let mut blocks = vec![paragraph(format!("{key}:"))];
        if !rows.is_empty() {
            blocks.push(list(rows.into_iter().map(|row| vec![paragraph(row)]).collect()));
        }
        self.0.push(blocks);
    }
}

/// 🏷️ The heading of `text` and, when a heading cannot carry it exactly, the literal the attribute list repeats it as.
fn heading(level: u8, text: &str) -> (DocBlock, Option<String>) {
    let exact = plain(text) && !looks_attribute(text) && text != EMPTY_HEADING;
    let shown = if exact { text.to_string() } else { text.split_whitespace().collect::<Vec<_>>().join(" ") };
    let shown = if shown.is_empty() { EMPTY_HEADING.to_string() } else if looks_attribute(&shown) { format!("{EMPTY_HEADING} {shown}") } else { shown };
    (DocBlock::Heading { level, style_id: None, runs: vec![DocRun::plain(shown)] }, (!exact).then(|| literal(text)))
}

/// 📝️ The prose paragraphs of `value`, or nothing when it has to travel as the attribute `key`.
fn prose(attributes: &mut Attributes, key: &str, value: Option<&str>) -> Vec<DocBlock> {
    match value.map(|value| (value, prose_lines(value))) {
        Some((_, Some(lines))) => lines.into_iter().map(paragraph).collect(),
        Some((value, None)) => {
            attributes.add(key, literal(value));
            Vec::new()
        }
        None => Vec::new(),
    }
}

fn json_of(value: &impl semio_framework_value::ToValue) -> String {
    squeeze(semio_framework_pack_json::to_json_string(value))
}

fn write_block(block: &PlaybookBlock, out: &mut Vec<DocBlock>) {
    let (title, override_label) = heading(3, &block.label);
    let mut attributes = Attributes::default();
    attributes.add("id", scalar(&block.id));
    attributes.add("kind", scalar(&block.kind));
    attributes.optional("label", override_label);
    attributes.optional("description", block.description.as_deref().map(scalar));
    attributes.optional("required", block.required.map(|value| value.to_string()));
    attributes.optional("placeholder", block.placeholder.as_deref().map(scalar));
    attributes.optional("default", block.default.as_ref().map(json_of));
    attributes.optional("min", block.min.map(|value| value.to_string()));
    attributes.optional("max", block.max.map(|value| value.to_string()));
    attributes.optional("step", block.step.map(|value| value.to_string()));
    attributes.optional("unit", block.unit.as_deref().map(scalar));
    let text = prose(&mut attributes, "text", block.text.as_deref());
    if let Some(options) = &block.options {
        attributes.nested("options", options.iter().map(|option| record(&[("value", Some(part(&option.value))), ("label", Some(part(&option.label))), ("src", option.src.as_deref().map(part))])).collect());
    }
    if let Some(fields) = &block.fields {
        attributes.nested("fields", fields.iter().map(|field| record(&[("key", Some(part(&field.key))), ("label", field.label.as_deref().map(part)), ("value", field.value.map(|value| value.to_string()))])).collect());
    }
    attributes.optional("schema", block.schema.as_deref().map(scalar));
    attributes.optional("src", block.src.as_deref().map(scalar));
    attributes.optional("accept", block.accept.as_deref().map(scalar));
    attributes.optional("exampleId", block.example_id.as_deref().map(scalar));
    attributes.optional("params", block.params.as_ref().map(json_of));
    attributes.optional("condition", block.condition.as_ref().map(json_of));
    attributes.optional("rules", block.rules.as_ref().map(json_of));
    attributes.optional("appearance", block.appearance.as_deref().map(scalar));
    attributes.optional("allowOther", block.allow_other.map(|value| value.to_string()));
    if let Some(rows) = &block.rows {
        attributes.nested("rows", rows.iter().map(|row| record(&[("value", Some(part(&row.value))), ("label", Some(part(&row.label))), ("src", row.src.as_deref().map(part))])).collect());
    }
    attributes.optional("alt", block.alt.as_deref().map(scalar));
    attributes.optional("expression", block.expression.as_ref().map(json_of));
    attributes.optional("score", block.score.as_ref().map(json_of));
    out.push(title);
    out.push(list(attributes.0));
    out.extend(text);
}

/// 🧾️ The exchange document of a composed playbook.
pub fn playbook_document(spec: &PlaybookSpec) -> SemioDocumentSnapshot {
    let mut blocks = Vec::new();
    let mut attributes = Attributes::default();
    let title = spec.title.as_deref().map(|title| heading(1, title));
    attributes.add("id", scalar(&spec.id));
    attributes.add("version", scalar(&spec.version));
    if spec.schema != PLAYBOOK_DOCUMENT_SCHEMA {
        attributes.add("schema", scalar(&spec.schema));
    }
    if let Some((title, override_title)) = title {
        blocks.push(title);
        attributes.optional("title", override_title);
    }
    blocks.push(list(attributes.0));
    for step in &spec.steps {
        let (title, override_title) = heading(2, &step.title);
        let mut attributes = Attributes::default();
        attributes.add("id", scalar(&step.id));
        attributes.optional("title", override_title);
        attributes.optional("condition", step.condition.as_ref().map(json_of));
        let description = prose(&mut attributes, "description", step.description.as_deref());
        blocks.push(title);
        blocks.push(list(attributes.0));
        blocks.extend(description);
        step.blocks.iter().for_each(|block| write_block(block, &mut blocks));
    }
    SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() }
}
//#endregion 🔖️Write

//#region 🔖️Read
struct Line {
    heading: Option<u8>,
    text: String,
    listed: bool,
}

fn linearize(blocks: &[DocBlock], listed: bool, out: &mut Vec<Line>, losses: &mut Losses) {
    let push = |out: &mut Vec<Line>, heading: Option<u8>, text: &str, listed: bool| {
        out.extend(text.split('\n').map(str::trim).filter(|line| !line.is_empty()).map(|line| Line { heading, text: line.to_string(), listed }));
    };
    for block in blocks {
        match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => {
                for run in runs {
                    if run.style.bold || run.style.italic || run.style.underline || run.style.color.is_some() || run.style.size.is_some() || run.style.font.is_some() {
                        losses.add(LossKind::FormattingDropped, "");
                    }
                    if run.style.link.as_deref().is_some_and(|link| !link.ends_with(&run.text)) {
                        losses.add(LossKind::LinkTargetDropped, "");
                    }
                }
                let text: String = runs.iter().map(|run| run.text.as_str()).collect();
                match block {
                    DocBlock::Heading { level, .. } => push(out, Some(*level), &text, false),
                    _ => push(out, None, &text, listed),
                }
            }
            DocBlock::List { items, .. } => items.iter().for_each(|item| linearize(&item.blocks, true, out, losses)),
            DocBlock::Table { rows } => {
                losses.add(LossKind::LayoutDropped, "table");
                for row in rows {
                    let mut cells = Vec::new();
                    for cell in &row.cells {
                        let mut inner = Vec::new();
                        linearize(&cell.blocks, false, &mut inner, losses);
                        cells.push(inner.into_iter().map(|line| line.text).collect::<Vec<_>>().join(" "));
                    }
                    push(out, None, &cells.join(" | "), false);
                }
            }
            DocBlock::Code { text, .. } => {
                losses.add(LossKind::FormattingDropped, "code");
                push(out, None, text, false);
            }
            DocBlock::Quote { blocks } => {
                losses.add(LossKind::FormattingDropped, "quote");
                linearize(blocks, listed, out, losses);
            }
            DocBlock::Image { alt, .. } => {
                losses.add(LossKind::ImageDropped, "");
                push(out, None, alt, false);
            }
            DocBlock::PageBreak => {}
        }
    }
}

/// 🧭️ Restores the headings of a flat text: a line followed by an `id:` line is a heading, its level told by the attributes.
fn infer_headings(lines: &mut [Line]) {
    if lines.iter().any(|line| line.heading.is_some()) {
        return;
    }
    for index in 0..lines.len().saturating_sub(1) {
        if !lines[index + 1].text.starts_with("id: ") || looks_attribute(&lines[index].text) {
            continue;
        }
        let keys: Vec<&str> = lines[index + 1..].iter().map_while(|line| looks_attribute(&line.text).then(|| split_attribute(&line.text).map_or("", |(key, _)| key))).collect();
        lines[index].heading = Some(if keys.contains(&"version") { 1 } else if keys.contains(&"kind") { 3 } else { 2 });
    }
}

#[derive(Default)]
struct Section {
    heading: Option<String>,
    attributes: Vec<(String, String)>,
    rows: Vec<(String, Vec<(String, String)>)>,
    prose: Vec<String>,
}

impl Section {
    fn take(&mut self, key: &str) -> Option<String> {
        let position = self.attributes.iter().position(|(name, _)| name == key)?;
        Some(self.attributes.remove(position).1)
    }

    fn text(&mut self, key: &str, losses: &mut Losses, place: &str) -> Option<String> {
        let raw = self.take(key)?;
        let value = unquote(&raw);
        if value.is_none() {
            losses.add(LossKind::UnsupportedBlock, &format!("{place}: {key}"));
        }
        value
    }

    fn parsed<T>(&mut self, key: &str, losses: &mut Losses, place: &str, parse: impl FnOnce(&str) -> Option<T>) -> Option<T> {
        let raw = self.take(key)?;
        let value = parse(&raw);
        if value.is_none() {
            losses.add(LossKind::UnsupportedBlock, &format!("{place}: {key}"));
        }
        value
    }

    fn rows_of(&mut self, key: &str) -> Vec<Vec<(String, String)>> {
        self.rows.iter().filter(|(name, _)| name == key).map(|(_, row)| row.clone()).collect()
    }
}

fn json_value<T: semio_framework_value::FromValue>(raw: &str) -> Option<T> {
    semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

fn section(heading: Option<String>, lines: &[Line], keys: &[&str], losses: &mut Losses) -> Section {
    let mut section = Section { heading, ..Section::default() };
    let mut index = 0;
    while let Some(line) = lines.get(index) {
        let Some((key, value)) = split_attribute(&line.text).filter(|(key, _)| keys.contains(key) && !section.attributes.iter().any(|(name, _)| name == key)) else { break };
        section.attributes.push((key.to_string(), value.to_string()));
        index += 1;
        if key == "options" || key == "fields" {
            let prefix = if key == "options" { "value=" } else { "key=" };
            while let Some(row) = lines.get(index).filter(|line| line.text.starts_with(prefix)).and_then(|line| parse_record(&line.text)) {
                section.rows.push((key.to_string(), row));
                index += 1;
            }
        }
    }
    for line in &lines[index..] {
        if line.listed {
            losses.add(LossKind::ListFlattened, "");
        }
        section.prose.push(line.text.clone());
    }
    section
}

fn mint(wanted: Option<String>, name: &str, taken: &mut BTreeSet<String>, losses: &mut Losses) -> String {
    let base = wanted.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| {
        let slug: String = name.to_lowercase().split(|character: char| !character.is_alphanumeric()).filter(|piece| !piece.is_empty()).collect::<Vec<_>>().join("-");
        if slug.is_empty() { "item".to_string() } else { slug }
    });
    let mut id = base.clone();
    let mut suffix = 2;
    while !taken.insert(id.clone()) {
        id = format!("{base}-{suffix}");
        suffix += 1;
    }
    if wanted.is_some_and(|wanted| wanted != id) {
        losses.add(LossKind::UnsupportedBlock, &format!("duplicate id {base}"));
    }
    id
}

fn joined(override_value: Option<String>, prose: &[String]) -> Option<String> {
    match (override_value, prose.is_empty()) {
        (value, true) => value,
        (Some(value), false) => Some(format!("{value}\n{}", prose.join("\n"))),
        (None, false) => Some(prose.join("\n")),
    }
}

fn read_block(mut section: Section, taken: &mut BTreeSet<String>, losses: &mut Losses) -> PlaybookBlock {
    let heading = section.heading.clone().unwrap_or_default();
    let place = heading.clone();
    let label = section.text("label", losses, &place).unwrap_or(heading);
    let id = section.text("id", losses, &place);
    let text = section.text("text", losses, &place);
    let mut choices = |key: &str| section.take(key).map(|_| {
        section.rows_of(key).into_iter().map(|row| {
            let of = |key: &str| row.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone());
            PlaybookBlockOption { value: of("value").unwrap_or_default(), label: of("label").unwrap_or_default(), src: of("src") }
        }).collect::<Vec<_>>()
    });
    let (options, rows) = (choices("options"), choices("rows"));
    let fields = section.take("fields").map(|_| {
        section.rows_of("fields").into_iter().map(|row| {
            let of = |key: &str| row.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone());
            PlaybookVectorField { key: of("key").unwrap_or_default(), label: of("label"), value: of("value").and_then(|value| value.parse().ok()) }
        }).collect::<Vec<_>>()
    });
    let number = |section: &mut Section, key: &str, losses: &mut Losses| section.parsed(key, losses, &place, |raw| raw.parse::<f64>().ok().filter(|value| value.is_finite()));
    PlaybookBlock {
        id: mint(id, &label, taken, losses),
        kind: section.text("kind", losses, &place).unwrap_or_else(|| "note".into()),
        description: section.text("description", losses, &place),
        required: section.parsed("required", losses, &place, |raw| raw.parse::<bool>().ok()),
        placeholder: section.text("placeholder", losses, &place),
        default: section.parsed("default", losses, &place, json_value::<DslValue>),
        min: number(&mut section, "min", losses),
        max: number(&mut section, "max", losses),
        step: number(&mut section, "step", losses),
        unit: section.text("unit", losses, &place),
        text: joined(text, &section.prose),
        options,
        fields,
        schema: section.text("schema", losses, &place),
        src: section.text("src", losses, &place),
        accept: section.text("accept", losses, &place),
        example_id: section.text("exampleId", losses, &place),
        params: section.parsed("params", losses, &place, json_value::<DslValue>),
        condition: section.parsed("condition", losses, &place, json_value::<PlaybookExpr>),
        rules: section.parsed("rules", losses, &place, json_value::<PlaybookBlockRules>),
        appearance: section.text("appearance", losses, &place),
        allow_other: section.parsed("allowOther", losses, &place, |raw| raw.parse::<bool>().ok()),
        rows,
        alt: section.text("alt", losses, &place),
        expression: section.parsed("expression", losses, &place, json_value::<PlaybookExpr>),
        score: section.parsed("score", losses, &place, json_value::<PlaybookBlockScore>),
        label,
    }
}

fn default_step(taken: &mut BTreeSet<String>, losses: &mut Losses) -> PlaybookStep {
    PlaybookStep { id: mint(None, "steps", taken, losses), title: "Steps".into(), description: None, blocks: Vec::new(), condition: None }
}

/// 🌱️ The playbook of an exchange document.
pub fn playbook_from_document(document: &SemioDocumentSnapshot) -> (PlaybookSpec, Vec<Loss>) {
    let mut losses = Losses::default();
    let mut lines = Vec::new();
    linearize(&document.blocks, false, &mut lines, &mut losses);
    infer_headings(&mut lines);
    let mut starts: Vec<usize> = lines.iter().enumerate().filter(|(_, line)| line.heading.is_some()).map(|(index, _)| index).collect();
    let first = starts.first().copied().unwrap_or(lines.len());
    let titled = lines.get(first).is_some_and(|line| line.heading == Some(1));
    let preamble_end = if titled { starts.get(1).copied().unwrap_or(lines.len()) } else { first };
    let preamble_lines: Vec<Line> = lines[..preamble_end].iter().enumerate().filter(|(index, _)| !titled || *index != first).map(|(_, line)| Line { heading: None, text: line.text.clone(), listed: line.listed }).collect();
    let mut preamble = section(titled.then(|| lines[first].text.clone()), &preamble_lines, PREAMBLE_KEYS, &mut losses);
    if titled {
        starts.remove(0);
    }
    let title = preamble.text("title", &mut losses, "title").or_else(|| preamble.heading.clone());
    let mut spec = PlaybookSpec {
        schema: preamble.text("schema", &mut losses, "schema").unwrap_or_else(|| PLAYBOOK_DOCUMENT_SCHEMA.into()),
        id: preamble.text("id", &mut losses, "id").unwrap_or_else(|| "playbook".into()),
        version: preamble.text("version", &mut losses, "version").unwrap_or_else(|| "1".into()),
        title,
        steps: Vec::new(),
    };
    let mut step_ids = BTreeSet::new();
    let mut block_ids = BTreeSet::new();
    if !preamble.prose.is_empty() {
        let mut step = default_step(&mut step_ids, &mut losses);
        let intro = Section { heading: Some("Introduction".into()), prose: preamble.prose, ..Section::default() };
        step.blocks.push(read_block(intro, &mut block_ids, &mut losses));
        spec.steps.push(step);
    }
    for (position, start) in starts.iter().copied().enumerate() {
        let end = starts.get(position + 1).copied().unwrap_or(lines.len());
        let level = lines[start].heading.unwrap_or(2);
        let heading = Some(lines[start].text.clone());
        let body = &lines[start + 1..end];
        if level >= 3 {
            if spec.steps.is_empty() {
                let step = default_step(&mut step_ids, &mut losses);
                spec.steps.push(step);
            }
            let block = read_block(section(heading, body, BLOCK_KEYS, &mut losses), &mut block_ids, &mut losses);
            if let Some(step) = spec.steps.last_mut() {
                step.blocks.push(block);
            }
        } else {
            let mut section = section(heading, body, STEP_KEYS, &mut losses);
            let place = section.heading.clone().unwrap_or_default();
            let title = section.text("title", &mut losses, &place).unwrap_or_else(|| place.clone());
            let id = section.text("id", &mut losses, &place);
            let description = section.text("description", &mut losses, &place);
            let condition = section.parsed("condition", &mut losses, &place, json_value::<PlaybookExpr>);
            spec.steps.push(PlaybookStep { id: mint(id, &title, &mut step_ids, &mut losses), title, description: joined(description, &section.prose), blocks: Vec::new(), condition });
        }
    }
    (spec, losses.into_vec())
}
//#endregion 🔖️Read

//#region 🔖️Files
fn file_stem(spec: &PlaybookSpec) -> String {
    let stem: String = spec.id.chars().filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ')).collect();
    let stem = stem.trim().trim_matches('.');
    if stem.is_empty() { "playbook".to_string() } else { stem.to_string() }
}

/// 📤️ Writes a composed playbook as a file of `format`.
pub fn export_file(spec: &PlaybookSpec, format: PlaybookFileFormat) -> Result<PlaybookExportedFile, PlaybookExchangeError> {
    let (bytes, notices) = match format.document_format() {
        None => (semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(spec))).into_bytes(), Vec::new()),
        Some(target) => {
            let exported = export_document(&playbook_document(spec), target).map_err(failure)?;
            (exported.bytes, notices_of(&exported.losses))
        }
    };
    Ok(PlaybookExportedFile { name: format!("{}.{}", file_stem(spec), format.extension()), media_type: format.media_type(), bytes, notices })
}

/// 📥️ Reads a file of `format`.
pub fn import_bytes(bytes: &[u8], format: PlaybookFileFormat) -> Result<PlaybookImportedFile, PlaybookExchangeError> {
    if format == PlaybookFileFormat::Pdf {
        return Err(failure("a PDF keeps no chapters or blocks and cannot be imported"));
    }
    let Some(source) = format.document_format() else {
        let text = std::str::from_utf8(bytes).map_err(|_| failure("the file is not UTF-8 text"))?;
        let spec: PlaybookSpec = semio_framework_pack_json::from_json_str(text.strip_prefix('\u{feff}').unwrap_or(text), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(failure)?;
        if spec.schema != PLAYBOOK_DOCUMENT_SCHEMA {
            return Err(failure(format!("the json is not a {PLAYBOOK_DOCUMENT_SCHEMA} document")));
        }
        return Ok(PlaybookImportedFile { spec, notices: Vec::new() });
    };
    let read = import_document(bytes, source).map_err(failure)?;
    if read.document.blocks.is_empty() {
        return Err(failure("the file holds no content"));
    }
    let (spec, losses) = playbook_from_document(&read.document);
    let mut notices = notices_of(&read.losses);
    notices.extend(notices_of(&losses));
    Ok(PlaybookImportedFile { spec, notices })
}

/// 📥️ Reads a file by its name's extension.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<PlaybookImportedFile, PlaybookExchangeError> {
    let format = name.rsplit_once('.').and_then(|(_, extension)| PlaybookFileFormat::from_extension(extension)).ok_or_else(|| failure(format!("\"{name}\" is not a docx, html, json, md or txt file")))?;
    import_bytes(bytes, format)
}
//#endregion 🔖️Files

//#region 🔖️Leaves
/// 🩺️ The notices as io diagnostics, for the leaves.
pub fn diagnostics(notices: &[PlaybookNotice]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    use semio_framework_diagnostic::{Diagnostic, FaultCode, Severity, TextSpan};
    notices.iter().map(|notice| Diagnostic { code: FaultCode::new(notice.code.clone()), severity: Severity::Warning, span: TextSpan::at(1, 1), message: notice.english.clone(), expected: None, scope: Default::default() }).collect()
}

/// ⛔️ A leaf's refusal.
pub fn io_refusal(leaf: &str, error: impl std::fmt::Display) -> semio_framework::io_schema::IoError {
    semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{leaf}: {error}")))
}

/// 📤️ The file a serializer leaf writes: the steps of an unedited `flow` child come from the catalogue, an archived child is
/// refused because a leaf cannot decode it, so no export ever silently loses or invents steps.
pub fn leaf_file(snapshot: &crate::PlaybookSnapshot, children: &semio_os_kernel::io::io_mechanism::ArchiveChildren, format: PlaybookFileFormat) -> Result<PlaybookExportedFile, PlaybookExchangeError> {
    let child = snapshot.flow.child_id.as_str();
    if children.envelope(crate::PLAYBOOK_FLOW_SLOT, child).is_some() {
        return Err(failure("this playbook's steps are stored in an edited child document; export it from the editor"));
    }
    let content = crate::playbook_genesis_flow(child).ok_or_else(|| failure("this playbook's steps are not available; export it from the editor"))?;
    let steps = crate::steps_from_flow_content(&content).map_err(failure)?;
    export_file(&PlaybookSpec { schema: snapshot.schema.clone(), id: snapshot.id.clone(), version: snapshot.version.clone(), title: snapshot.title.clone(), steps }, format)
}

/// 📥️ A deserializer leaf's outcome: a snapshot naming the catalogue child that holds exactly the file's steps; other steps
/// are refused, because a leaf returns no child content.
pub fn leaf_snapshot(bytes: &[u8], format: PlaybookFileFormat) -> Result<semio_framework::io_schema::IoOutcome<crate::PlaybookSnapshot>, semio_framework::io_schema::IoError> {
    let imported = import_bytes(bytes, format).map_err(|error| io_refusal(format.extension(), error))?;
    let child = [crate::PLAYBOOK_GENESIS_FLOW_ID, crate::examples::demo::FLOW_ID]
        .into_iter()
        .find(|child| crate::playbook_genesis_flow(child).and_then(|content| crate::steps_from_flow_content(&content).ok()).is_some_and(|steps| steps == imported.spec.steps))
        .ok_or_else(|| io_refusal(format.extension(), "the file's steps need a child document; import it in the editor"))?;
    let PlaybookSpec { schema, id, version, title, .. } = imported.spec;
    let value = crate::PlaybookSnapshot { schema, id, version, title, flow: semio_s_artifact_playbook_playbook_snapshot::playbook_flow_child(child) };
    Ok(semio_framework::io_schema::IoOutcome { value, diagnostics: diagnostics(&imported.notices) })
}
//#endregion 🔖️Leaves

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
