//! 📊️ Stored responses as statistics, as a table and one at a time, searched, sorted and windowed.

#[path = "🫧️transient/🦀️.rs"]
pub mod transient;

use crate::editor::forms::support::{forms_action, ui_admit, ui_label, ui_text_value, ui_value_map, ui_value_text};
use crate::editor::forms::terminology::{forms_play_labels, FormsLabels};
use crate::schema::response::report::{answer_text, column_index, definition_columns, extend_columns, readable_timestamp, report, QuestionSummary, ReportColumn, ReportQuery, ReportWords, ResponseReport};
use crate::schema::response::report::scoring::score;
use crate::schema::response::FormsAnswer;
use crate::FormsSnapshot;
use semio_plugin::app::{row_action, row_target, table_window_row, TableWindowKit};
use semio_plugin::tree_window_item;
use semio_plugin::BuiltNode;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::RowActionPlacement;
use semio_plugin::SurfaceKind;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract as ui;
use semio_ui_locale::{Locale, LocalizedLabel};
use transient::FormsResultsWindowTransient;
use ui::{Buildable, HasBase, HasChildren, HasStackLayout};

pub const WINDOW: &str = "forms-responses";
pub const BODY: &str = "forms.play.responses";
pub const ROOT: &str = "forms-responses";
pub const QUESTIONS: &str = "forms-responses.questions";
pub const ANSWERS: &str = "forms-responses.answers";
/// 🧮️ Response-by-question cells a render may fold itself; larger sets are computed by the command with progress.
pub const INLINE_CELL_BUDGET: usize = 20_000;
pub const TABLE_COLUMNS_SHOWN: usize = 8;
/// 🎚️ Questions the sort choice holds beside the submission time, bounded by the contract's select items.
const SORT_CHOICES: usize = semio_ui_contract::UI_FIXED_LIST_ITEMS - 1;

pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(), label: LocalizedLabel::native("Responses", "Antworten"), body_key: BODY.into(), surface_kind: SurfaceKind::Table,
        icon_id: "list-checks".into(), options: WindowOptions::default(), actions: Vec::new(), utilities: Vec::new(),
        params_schema: None, artifact_snapshot_schema: None, input_event_schema: None, output_schema: None, capabilities: Vec::new(), interactions: Vec::new(),
    }
}

pub fn report_words(labels: &FormsLabels, locale: Locale) -> ReportWords<'_> {
    ReportWords { yes: labels.yes.as_str(), no: labels.no.as_str(), signature: labels.signature.as_str(), day_first: locale == Locale::De }
}

pub fn query_of(state: &FormsResultsWindowTransient) -> ReportQuery {
    ReportQuery { search: state.search.clone(), sort: state.sort.clone(), descending: !state.oldest_first }
}

fn view_of(state: &FormsResultsWindowTransient) -> &str {
    if state.view.is_empty() { "summary" } else { &state.view }
}

/// 🪪️ Identifies the committed document and query that produced the report.
fn stamp(revision: &[u8; 32], state: &FormsResultsWindowTransient, locale: Locale) -> String {
    format!("{revision:02x?}|{:?}|{:?}|{}|{locale:?}", state.search, state.sort, state.oldest_first)
}

pub fn fits_inline(spec: &FormsSnapshot) -> bool {
    let asked = spec.responses.len().saturating_mul(spec.definition.steps.iter().map(|step| step.blocks.len()).sum::<usize>().max(1));
    asked.max(spec.responses.iter().map(|response| response.answers.len()).sum()) <= INLINE_CELL_BUDGET
}

static CHRONOLOGY: std::sync::Mutex<Vec<([u8; 32], bool, bool)>> = std::sync::Mutex::new(Vec::new());

fn needs_order(spec: &FormsSnapshot, state: &FormsResultsWindowTransient, revision: Option<&[u8; 32]>) -> bool {
    if !state.search.is_empty() || !state.sort.is_empty() { return true; }
    if let Some(revision) = revision {
        if let Some((_, ascending, strict)) = CHRONOLOGY.lock().unwrap_or_else(|error| error.into_inner()).iter().find(|(key, _, _)| key == revision) {
            return if state.oldest_first { !ascending } else { !strict };
        }
    }
    let mut ascending = true;
    let mut strict = true;
    for pair in spec.responses.windows(2) {
        ascending &= pair[0].submitted_at <= pair[1].submitted_at;
        strict &= pair[0].submitted_at < pair[1].submitted_at;
        if !ascending { break; }
    }
    if let Some(revision) = revision {
        let mut cache = CHRONOLOGY.lock().unwrap_or_else(|error| error.into_inner());
        if cache.len() >= 16 { cache.remove(0); }
        cache.push((*revision, ascending, strict));
    }
    if state.oldest_first { !ascending } else { !strict }
}

/// ❔️ Whether this view cannot be drawn without statistics that are not computed yet.
pub fn needs_report(spec: &FormsSnapshot, revision: &[u8; 32], state: &FormsResultsWindowTransient, locale: Locale) -> bool {
    !fits_inline(spec) && state.stamp != stamp(revision, state, locale) && (view_of(state) == "summary" || needs_order(spec, state, Some(revision)))
}

/// 🎛️ Applies one control change. An unknown field leaves the state as it is.
pub fn change(spec: &FormsSnapshot, revision: &[u8; 32], mut state: FormsResultsWindowTransient, field: Option<&str>, value: Option<&str>, id: Option<&str>, locale: Locale) -> FormsResultsWindowTransient {
    let value = value.unwrap_or_default();
    match field.unwrap_or_default() {
        "view" if matches!(value, "summary" | "table" | "single") => state.view = value.into(),
        "search" => { state.search = value.chars().take(200).collect(); state.index = 0; }
        "sort" => { state.sort = if value == "submitted" { String::new() } else { value.into() }; state.index = 0; }
        "oldestFirst" => { state.oldest_first = value == "true"; state.index = 0; }
        "index" => state.index = value.parse().unwrap_or(state.index),
        "column" => state.column = value.parse().unwrap_or(state.column),
        "sortPage" => state.sort_page = value.parse().unwrap_or(state.sort_page),
        "open" => {
            if let Some(position) = id.and_then(|id| spec.responses.iter().position(|response| response.id == id)) {
                let cached = state.stamp == stamp(revision, &state, locale) && !state.report.is_empty();
                let ordered = cached || needs_order(spec, &state, Some(revision));
                let listed = Some(state.matched.as_str()).filter(|_| cached && ordered && !fits_inline(spec));
                let at = match listed {
                    Some(matched) => (0..matched.len() / POSITION_DIGITS).find(|at| position_at(matched, *at) == position),
                    None if !ordered => Some(if state.oldest_first { position } else { spec.responses.len() - 1 - position }),
                    None => computed(spec, &state, locale).and_then(|report| report.matched.iter().position(|item| *item as usize == position)),
                };
                if let Some(at) = at {
                    state.index = at as u32;
                    state.view = "single".into();
                }
            }
        }
        _ => {}
    }
    state
}

fn stored(state: &FormsResultsWindowTransient) -> Option<ResponseReport> {
    (!state.report.is_empty()).then(|| semio_framework_pack_json::from_json_str(&state.report, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).flatten()
}

fn computed(spec: &FormsSnapshot, state: &FormsResultsWindowTransient, locale: Locale) -> Option<ResponseReport> {
    let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    fits_inline(spec).then(|| report(&spec.definition, &spec.responses, query_of(state), &report_words(forms_play_labels(&view), locale)))
}

const POSITION_DIGITS: usize = 8;

/// 🔢️ Matched positions at a fixed width, so a render reads only the rows it shows.
fn encoded(matched: &[u32]) -> String {
    matched.iter().map(|position| format!("{position:08x}")).collect()
}

fn position_at(matched: &str, at: usize) -> usize {
    matched.get(at * POSITION_DIGITS..(at + 1) * POSITION_DIGITS).and_then(|digits| usize::from_str_radix(digits, 16).ok()).unwrap_or_default()
}

/// 📥️ Keeps a finished report for the state it was computed from; the matched positions are kept apart from the summaries.
pub fn keep(revision: &[u8; 32], mut state: FormsResultsWindowTransient, report: &ResponseReport, locale: Locale) -> FormsResultsWindowTransient {
    state.stamp = stamp(revision, &state, locale);
    state.matched = encoded(&report.matched);
    state.report = semio_framework_pack_json::to_json_string(&ResponseReport { total: report.total, matched: Vec::new(), questions: report.questions.clone() });
    state
}

/// 📚️ The shown order: positions from the report, or arithmetic when nothing is searched or sorted.
struct Order<'a> {
    listed: Option<std::borrow::Cow<'a, str>>,
    total: usize,
    oldest_first: bool,
}

impl<'a> Order<'a> {
    fn new(spec: &FormsSnapshot, state: &'a FormsResultsWindowTransient, current: Option<&ResponseReport>, ordered: bool) -> Self {
        let listed = current.filter(|_| ordered).map(|report| if fits_inline(spec) { std::borrow::Cow::Owned(encoded(&report.matched)) } else { std::borrow::Cow::Borrowed(state.matched.as_str()) });
        let total = listed.as_ref().map_or(if ordered { 0 } else { spec.responses.len() }, |listed| listed.len() / POSITION_DIGITS);
        Self { listed, total, oldest_first: state.oldest_first }
    }

    fn position(&self, at: usize) -> usize {
        match &self.listed {
            Some(listed) => position_at(listed, at),
            None if self.oldest_first => at,
            None => self.total - 1 - at,
        }
    }
}

struct Controls<'a> {
    view: &'a semio_plugin::ViewModel,
}

impl Controls<'_> {
    fn args(&self, field: &str, value: Option<&str>) -> UiAssemblyResult<ui::UiValue> {
        let window = self.view.window_id.as_deref().unwrap_or(WINDOW);
        let mut entries = vec![("windowId", ui_value_text(window)?), ("windowKindId", ui_value_text(WINDOW)?), ("field", ui_value_text(field)?)];
        if let Some(value) = value { entries.push(("value", ui_value_text(value)?)); }
        ui_value_map(entries)
    }

    fn bind(&self, mut node: BuiltNode, key: &str, trigger: ui::Trigger, action: &str, args: ui::UiValue) -> UiAssemblyResult<BuiltNode> {
        node.key = ui_text_value(key)?;
        let (action, args) = forms_action(action, Some(args))?;
        ui_admit(node.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }))?;
        Ok(node)
    }

    fn button(&self, key: &str, label: &str, icon: &str, disabled: bool, field: &str, value: Option<&str>) -> UiAssemblyResult<BuiltNode> {
        self.bind(ui::button(ui_label(label)?).icon(ui_text_value(icon)?).disabled(disabled).into(), key, ui::Trigger::Activate, "showResponses", self.args(field, value)?)
    }
}

fn clip(value: &str) -> String {
    let mut end = value.len().min(240);
    while !value.is_char_boundary(end) { end -= 1; }
    if end < value.len() { format!("{}…", &value[..end]) } else { value.to_string() }
}

fn text(key: &str, value: &str, emphasize: bool) -> UiAssemblyResult<BuiltNode> {
    let mut node: BuiltNode = ui::text(ui_label(clip(value))?).emphasize(emphasize).into();
    node.key = ui_text_value(key)?;
    Ok(node)
}

fn stack(key: &str, axis: ui::Axis, children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let mut node = ui_admit(ui_admit(ui::stack(axis).wrap(axis == ui::Axis::Horizontal).try_children(children))?.try_build())?;
    node.key = ui_text_value(key)?;
    Ok(node)
}

/// 🗃️ One page of the sort choice: the page, the number of pages and the offered column positions. Every question is on
/// exactly one page, and the sorted question is offered on every page.
pub fn sort_choices(total: usize, page: usize, selected: Option<usize>) -> (usize, usize, Vec<usize>) {
    let size = if total > SORT_CHOICES { SORT_CHOICES - 1 } else { SORT_CHOICES };
    let pages = total.div_ceil(size).max(1);
    let page = page.min(pages - 1);
    let range = page * size..total.min((page + 1) * size);
    let kept = selected.filter(|at| *at < total && !range.contains(at));
    (page, pages, kept.into_iter().chain(range).collect())
}

fn toolbar(has_responses: bool, state: &FormsResultsWindowTransient, labels: &FormsLabels, controls: &Controls<'_>, columns: &[ReportColumn]) -> UiAssemblyResult<BuiltNode> {
    let shown = view_of(state);
    let mut views = Vec::new();
    for (name, label, icon) in [("summary", labels.view_summary.as_str(), "bar-chart-3"), ("table", labels.view_table.as_str(), "table-2"), ("single", labels.view_single.as_str(), "file")] {
        views.push(controls.button(&format!("{ROOT}.view-{name}"), label, icon, shown == name, "view", Some(name))?);
    }
    let mut rows = vec![stack(&format!("{ROOT}.views"), ui::Axis::Horizontal, views)?];
    if has_responses {
        let search = ui::input(ui::InputKind::Text).value(ui_text_value(&state.search)?).placeholder(ui_label(labels.search_responses.as_str())?);
        let mut search = controls.bind(search.into(), &format!("{ROOT}.search"), ui::Trigger::Change, "showResponses", controls.args("search", None)?)?;
        search.accessibility.label = Some(ui_label(labels.search_responses.as_str())?);
        let mut sort = ui::select(ui_text_value(if state.sort.is_empty() { "submitted" } else { &state.sort })?);
        sort = ui_admit(sort.try_item(ui_text_value("submitted")?, ui_label(labels.submitted_at.as_str())?))?;
        let (page, pages, offered) = sort_choices(columns.len(), state.sort_page as usize, columns.iter().position(|column| column.id == state.sort));
        for column in offered.into_iter().map(|at| &columns[at]) {
            sort = ui_admit(sort.try_item(ui_text_value(&column.id)?, ui_label(clip(&column.label))?))?;
        }
        let mut sort = controls.bind(sort.into(), &format!("{ROOT}.sort"), ui::Trigger::Change, "showResponses", controls.args("sort", None)?)?;
        sort.accessibility.label = Some(ui_label(labels.sort_by.as_str())?);
        let direction = controls.button(&format!("{ROOT}.direction"), if state.oldest_first { labels.oldest_first.as_str() } else { labels.newest_first.as_str() }, "list-filter", false, "oldestFirst", Some(if state.oldest_first { "false" } else { "true" }))?;
        let mut query = vec![search, sort, direction];
        if pages > 1 {
            query.insert(1, controls.button(&format!("{ROOT}.sort-back"), labels.previous_sort_choices.as_str(), "chevron-left", page == 0, "sortPage", Some(&page.saturating_sub(1).to_string()))?);
            query.insert(3, controls.button(&format!("{ROOT}.sort-next"), labels.next_sort_choices.as_str(), "chevron-right", page + 1 >= pages, "sortPage", Some(&(page + 1).to_string()))?);
        }
        let mut exports = Vec::new();
        for (format, label) in [("csv", labels.export_csv.as_str()), ("json", labels.export_json.as_str()), ("xlsx", labels.export_xlsx.as_str())] {
            exports.push(controls.bind(ui::button(ui_label(label)?).icon(ui_text_value("download")?).into(), &format!("{ROOT}.export-{format}"), ui::Trigger::Activate, "exportResponses", ui_value_map([("format", ui_value_text(format)?)])?)?);
        }
        rows.push(stack(&format!("{ROOT}.query"), ui::Axis::Horizontal, query)?);
        rows.push(stack(&format!("{ROOT}.exports"), ui::Axis::Horizontal, exports)?);
    }
    let mut tables = Vec::new();
    for (key, format, table, label) in [("questions-table", "csv", "definition", labels.export_questions_table.as_str()), ("responses-table", "csv", "responses", labels.export_responses_table.as_str()), ("spreadsheet", "xlsx", "definition", labels.export_spreadsheet.as_str())] {
        tables.push(controls.bind(ui::button(ui_label(label)?).icon(ui_text_value("download")?).into(), &format!("{ROOT}.export-{key}"), ui::Trigger::Activate, "exportTable", ui_value_map([("format", ui_value_text(format)?), ("table", ui_value_text(table)?)])?)?);
    }
    tables.push(controls.bind(ui::button(ui_label(labels.import_table.as_str())?).icon(ui_text_value("import")?).into(), &format!("{ROOT}.import"), ui::Trigger::Activate, "importTableRequest", ui_value_map([])?)?);
    rows.push(stack(&format!("{ROOT}.tables"), ui::Axis::Horizontal, tables)?);
    stack(&format!("{ROOT}.toolbar"), ui::Axis::Vertical, rows)
}

fn decimal(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if rounded.fract() == 0.0 { format!("{}", rounded as i64) } else { rounded.to_string() }
}

enum SummaryRow {
    Note(String),
    Bar(String, u32),
}

fn summary_row(question: &QuestionSummary, position: usize, row: &SummaryRow) -> UiAssemblyResult<BuiltNode> {
    let key = format!("{}.{position}", question.id);
    match row {
        SummaryRow::Note(note) => ui_admit(ui_admit(ui::tree_item(ui_label(clip(note))?).try_id(&key))?.try_build()),
        SummaryRow::Bar(label, count) => {
            let percent = if question.answered == 0 { 0 } else { (u64::from(*count) * 100 + u64::from(question.answered) / 2) / u64::from(question.answered) };
            let line = format!("{label}: {count} ({percent} %)");
            let bar = ui_admit(ui::progress(f64::from(*count), ui_label(clip(&line))?).total(f64::from(question.answered.max(1))).try_id(format!("{key}.bar")))?;
            let item = ui_admit(ui::tree_item(ui_label(clip(&line))?).try_id(&key))?.default_open(true);
            ui_admit(ui_admit(item.try_child(ui_admit(bar.try_build())?))?.try_build())
        }
    }
}

fn summary(current: &ResponseReport, matched: usize, labels: &FormsLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new(format!("{ROOT}.summary"))?
        .window_section_or_placeholder(windows, QUESTIONS, Some(ui_label(format!("{}: {}", labels.responses.as_str(), matched))?), true, &current.questions, |question| {
            let mut rows = Vec::new();
            if let Some(number) = &question.number {
                rows.push(SummaryRow::Note(format!("{}: {} · {}: {} · {}: {} – {}", labels.average.as_str(), decimal(number.average), labels.median.as_str(), decimal(number.median), labels.range.as_str(), if number.min_text.is_empty() { decimal(number.min) } else { number.min_text.clone() }, if number.max_text.is_empty() { decimal(number.max) } else { number.max_text.clone() })));
            }
            rows.extend(question.bars.iter().map(|bar| SummaryRow::Bar(bar.label.clone(), bar.count)));
            rows.extend(question.latest.iter().map(|latest| SummaryRow::Note(latest.clone())));
            let numbered: Vec<(usize, SummaryRow)> = rows.into_iter().enumerate().collect();
            let item = ui_admit(ui::tree_item(ui_label(clip(&question.label))?).try_id(&question.id))?.description(UiText::clipped(&format!("{}: {}", labels.answered.as_str(), question.answered)));
            tree_window_item(windows, item, &question.id, true, &numbered, |(position, row)| summary_row(question, *position, row))
        }, labels.no_responses.as_str())?
        .build()
}

fn table(spec: &FormsSnapshot, state: &FormsResultsWindowTransient, order: &Order<'_>, words: &ReportWords<'_>, labels: &FormsLabels, controls: &Controls<'_>, windows: &TreeWindows<'_>, columns: &[ReportColumn]) -> UiAssemblyResult<Vec<BuiltNode>> {
    let first = (state.column as usize).min(columns.len().saturating_sub(1) / TABLE_COLUMNS_SHOWN * TABLE_COLUMNS_SHOWN);
    let shown = &columns[first..columns.len().min(first + TABLE_COLUMNS_SHOWN)];
    let index = column_index(shown);
    let headers: Vec<String> = std::iter::once(labels.submitted_at.as_str().to_string()).chain(shown.iter().map(|column| clip(&column.label))).collect();
    let headers: Vec<&str> = headers.iter().map(String::as_str).collect();
    let mut children = Vec::new();
    if columns.len() > TABLE_COLUMNS_SHOWN {
        children.push(stack(&format!("{ROOT}.columns"), ui::Axis::Horizontal, vec![
            controls.button(&format!("{ROOT}.columns-back"), labels.previous_columns.as_str(), "chevron-left", first == 0, "column", Some(&first.saturating_sub(TABLE_COLUMNS_SHOWN).to_string()))?,
            controls.button(&format!("{ROOT}.columns-next"), labels.next_columns.as_str(), "chevron-right", first + TABLE_COLUMNS_SHOWN >= columns.len(), "column", Some(&(first + TABLE_COLUMNS_SHOWN).to_string()))?,
        ])?);
    }
    children.push(TableWindowKit::render_indexed_rows(windows, labels.responses.as_str(), &headers, Some(labels.actions.as_str()), order.total, |at| {
        let response = &spec.responses[order.position(at)];
        let mut cells = vec![String::new(); headers.len()];
        cells[0] = readable_timestamp(response.submitted_at, words.day_first);
        for answer in &response.answers {
            if let Some(position) = index.get(&answer.question_id) { cells[position + 1] = clip(&answer_text(&shown[*position], &answer.value, words)); }
        }
        let cells: Vec<&str> = cells.iter().map(String::as_str).collect();
        let window = controls.view.window_id.as_deref().unwrap_or(WINDOW);
        let args = ui_value_map([("id", ui_value_text(&response.id)?), ("windowId", ui_value_text(window)?), ("windowKindId", ui_value_text(WINDOW)?), ("field", ui_value_text("open")?)])?;
        let discard = row_action("trash-2", labels.discard_response.as_str(), "discardResponse", RowActionPlacement::Menu)?;
        table_window_row(&response.id, &cells, [discard], Some(row_target(crate::editor::forms::support::FORMS_PLAY_APP_ID, Some(args), Some("showResponses"))?))
    })?);
    Ok(children)
}

fn answer_row(answer: &FormsAnswer, column: Option<&ReportColumn>, words: &ReportWords<'_>, labels: &FormsLabels) -> UiAssemblyResult<BuiltNode> {
    let captured = ReportColumn { id: answer.question_id.clone(), label: answer.label.clone(), kind: answer.kind.clone(), ..Default::default() };
    let mut value = answer_text(column.unwrap_or(&captured), &answer.value, words);
    if value.is_empty() { value = labels.unanswered.as_str().to_string(); }
    let item = ui_admit(ui::tree_item(ui_label(clip(&answer.label))?).try_id(&answer.question_id))?.description(UiText::clipped(&value));
    let item = if value.len() > semio_ui_contract::UI_TEXT_MAX_BYTES {
        let mut scene = semio_plugin::TextEditorScene::base(value, None, None);
        scene.settings_json = Some(semio_framework_pack_json::to_json_string(&semio_framework_pack_json::json!({ "readOnly": true, "label": answer.label })));
        ui_admit(item.default_open(true).try_child(semio_plugin::scene_surface(&format!("{}.answer", answer.question_id), ui::SurfaceKind::TextEditor, &scene, &answer.label, None)?))?
    } else { item };
    ui_admit(item.try_build())
}

fn single(spec: &FormsSnapshot, state: &FormsResultsWindowTransient, order: &Order<'_>, words: &ReportWords<'_>, labels: &FormsLabels, controls: &Controls<'_>, windows: &TreeWindows<'_>, columns: &[ReportColumn]) -> UiAssemblyResult<Vec<BuiltNode>> {
    let at = (state.index as usize).min(order.total - 1);
    let response = &spec.responses[order.position(at)];
    let index = column_index(columns);
    let discard = controls.bind(ui::button(ui_label(labels.discard_response.as_str())?).icon(ui_text_value("trash-2")?).into(), &format!("{ROOT}.discard"), ui::Trigger::Activate, "discardResponse", ui_value_map([("id", ui_value_text(&response.id)?)])?)?;
    let navigation = stack(&format!("{ROOT}.navigation"), ui::Axis::Horizontal, vec![
        controls.button(&format!("{ROOT}.previous"), labels.previous_response.as_str(), "chevron-left", at == 0, "index", Some(&at.saturating_sub(1).to_string()))?,
        controls.button(&format!("{ROOT}.next"), labels.next_response.as_str(), "chevron-right", at + 1 >= order.total, "index", Some(&(at + 1).to_string()))?,
        discard,
    ])?;
    let scored = score(&spec.definition, &response.answers).map_or_else(String::new, |score| format!(" · {}: {} / {}{}", labels.score.as_str(), score.points, score.maximum, score.result.map(|result| format!(" · {result}")).unwrap_or_default()));
    let heading = format!("{} {} / {} · {}: {}{scored}", labels.response.as_str(), at + 1, order.total, labels.submitted_at.as_str(), readable_timestamp(response.submitted_at, words.day_first));
    let answers = PanelTreeBuilder::new(format!("{ROOT}.single"))?
        .window_section_or_placeholder(windows, ANSWERS, Some(ui_label(labels.answers.as_str())?), true, &response.answers, |answer| answer_row(answer, index.get(&answer.question_id).map(|position| &columns[*position]), words, labels), labels.unanswered.as_str())?
        .build()?;
    Ok(vec![text(&format!("{ROOT}.position"), &heading, true)?, navigation, answers])
}

pub fn render(spec: &FormsSnapshot, revision: Option<&[u8; 32]>, state: &FormsResultsWindowTransient, labels: &FormsLabels, view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let windows = TreeWindows::for_body(view, BODY);
    let controls = Controls { view };
    let words = report_words(labels, view.locale);
    let mut columns = definition_columns(&spec.definition);
    if fits_inline(spec) {
        let mut index = column_index(&columns);
        for response in &spec.responses { extend_columns(&mut columns, &mut index, response); }
    }
    let shown = view_of(state);
    let cached = revision.is_some_and(|revision| state.stamp == stamp(revision, state, view.locale)) && !state.report.is_empty();
    let ordered = cached || needs_order(spec, state, revision);
    let current = if !(shown == "summary" || ordered) {
        None
    } else if fits_inline(spec) {
        Some(report(&spec.definition, &spec.responses, query_of(state), &words))
    } else {
        revision.filter(|revision| state.stamp == stamp(revision, state, view.locale)).and_then(|_| stored(state))
    };
    let has_responses = !spec.responses.is_empty();
    let mut children = vec![toolbar(has_responses, state, labels, &controls, &columns)?];
    let order = Order::new(spec, state, current.as_ref(), ordered);
    let status_only = if !has_responses {
        children.push(text(&format!("{ROOT}.empty"), labels.no_responses.as_str(), false)?);
        children.push(controls.bind(ui::button(ui_label(labels.window_try.as_str())?).icon(ui_text_value("play")?).into(), &format!("{ROOT}.fill"), ui::Trigger::Activate, "openFill", ui_value_map([])?)?);
        true
    } else if current.is_none() && (shown == "summary" || ordered) {
        children.push(text(&format!("{ROOT}.pending"), &format!("{} ({})", labels.statistics_pending.as_str(), spec.responses.len()), false)?);
        children.push(controls.button(&format!("{ROOT}.calculate"), labels.calculate_statistics.as_str(), "rotate-ccw", false, "calculate", None)?);
        true
    } else if ordered && order.total == 0 {
        children.push(text(&format!("{ROOT}.no-match"), labels.no_matches.as_str(), false)?);
        true
    } else {
        match (shown, &current) {
            ("summary", Some(current)) => children.push(summary(current, order.total, labels, &windows)?),
            ("table", _) => children.extend(table(spec, state, &order, &words, labels, &controls, &windows, &columns)?),
            _ => children.extend(single(spec, state, &order, &words, labels, &controls, &windows, &columns)?),
        }
        false
    };
    let mut root = stack(ROOT, ui::Axis::Vertical, children)?;
    if status_only {
        root.layout = ui::LayoutSpec::Scroll(ui::ScrollLayout { axes: ui::ScrollAxes::Vertical, sizing: ui::Sizing::Fill, ..Default::default() });
    }
    if let ui::Component::Container(props) = &mut root.component {
        props.role = ui::ContainerRole::Section;
        props.label = Some(ui_label(labels.responses.as_str())?);
    }
    Ok(root)
}
