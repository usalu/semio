//! 📚️ Catalogue and inspection of the norm app surface: the catalogue table and the inspection render. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::spec_trace::{Realisation, SpecText, SpecTraceSection, SpecTraceTable};

//#region 🔖️Render
/// 📚️ One column in a normative reference [`CatalogueTable`].
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogueColumn {
    pub id: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
    pub unit: Option<&'static str>,
}

/// 📚️ Typed cell value for a catalogue table row.
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogueCell {
    Text(String),
    Localized { en: String, de: String },
    Checks(&'static [&'static str]),
    DesignCase(&'static str),
    Unmodelled(SpecText),
    SpecDescription { en: &'static str, de: &'static str },
    Number { value: f64, decimals: u8 },
    Empty,
}

impl CatalogueCell {
    /// 🏷️ Localized display string for a cell (numbers use fixed decimals, in German with the decimal comma; empty → em dash).
    pub fn display(&self, locale: Locale) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Localized { en, de } => chrome(en, de, locale),
            Self::Checks(fragments) => fragments.join(", "),
            Self::DesignCase(entry) => (*entry).into(),
            Self::Unmodelled(reason) => reason.resolve(&locale).into(),
            Self::SpecDescription { en, de } => chrome(en, de, locale),
            Self::Number { value, decimals } => {
                let text = format!("{value:.prec$}", prec = *decimals as usize);
                match locale {
                    Locale::En => text,
                    Locale::De => semio_s_plugin_norm_compliance::german_number(text),
                }
            }
            Self::Empty => chrome("—", "—", locale),
        }
    }

    /// 🔤 Text cell from a static label.
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// 🗣️ Text cell with one string per shell locale.
    pub fn localized(en: impl Into<String>, de: impl Into<String>) -> Self {
        Self::Localized { en: en.into(), de: de.into() }
    }

    /// 🔢 Number cell with fixed decimal places.
    pub fn number(value: f64, decimals: u8) -> Self {
        Self::Number { value, decimals }
    }
}

/// 📚️ One data row in a normative reference table.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogueRow {
    pub id: String,
    pub cells: Vec<CatalogueCell>,
}

/// 📚️ Schema-first normative reference table shown beside examples in the catalogue panel.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogueTable {
    pub id: &'static str,
    pub title_en: &'static str,
    pub title_de: &'static str,
    pub clause: ClauseId,
    pub columns: Vec<CatalogueColumn>,
    pub rows: Vec<CatalogueRow>,
}

/// 📋️ Current assessment and whether it has finished producing results.
#[derive(Clone, Copy)]
pub struct CatalogueAssessment<'a> {
    pub report: &'a CheckReport,
    pub settled: bool,
}

/// 🧭️ The spec trace of an artifact as the uniform reference table of its catalogue panel: spec id, clause, entity, realisation kind, realisation and description. With `field_meta` a list or data path is named by its label, and one without a label is left empty.
pub fn spec_trace_section_tables(trace: &SpecTraceTable, sections: &[SpecTraceSection], field_meta: Option<crate::NormFieldMetaFn>) -> Vec<CatalogueTable> {
    let named = |path: &str| match field_meta {
        _ if path.is_empty() => CatalogueCell::Empty,
        Some(meta) => meta(path).map_or(CatalogueCell::Empty, |spec| CatalogueCell::localized(spec.label.en, spec.label.de)),
        None => CatalogueCell::text(path),
    };
    let kind = |realisation: &Realisation| match realisation {
        Realisation::Check(_) => CatalogueCell::localized("Check", "Prüfung"),
        Realisation::Data(_) => CatalogueCell::localized("Data", "Daten"),
        Realisation::DesignCase(_) => CatalogueCell::localized("Design case", "Bemessungsfall"),
        Realisation::NotModelled(_) => CatalogueCell::localized("Not modelled", "Nicht modelliert"),
        Realisation::OutOfScope { .. } => CatalogueCell::localized("Out of scope", "Außerhalb des Anwendungsbereichs"),
    };
    let columns = vec![
        CatalogueColumn { id: "id", label_en: "Spec id", label_de: "Spezifikations-Id", unit: None },
        CatalogueColumn { id: "clause", label_en: "Clause", label_de: "Abschnitt", unit: None },
        CatalogueColumn { id: "entity", label_en: "Entity", label_de: "Entität", unit: None },
        CatalogueColumn { id: "kind", label_en: "Realisation", label_de: "Realisierung", unit: None },
        CatalogueColumn { id: "detail", label_en: "Check ids, data, case entry or reason", label_de: "Prüf-Ids, Daten, Fall-Eintrag oder Grund", unit: None },
        CatalogueColumn { id: "description", label_en: "Description", label_de: "Beschreibung", unit: None },
    ];
    sections.iter().map(|section| CatalogueTable {
        id: section.id,
        title_en: section.title.en,
        title_de: section.title.de,
        clause: ClauseId::new(section.designation.unwrap_or(trace.standard), "", ""),
        columns: columns.clone(),
        rows: section.rows.iter().map(|&index| {
            let item = &trace.items[index];
            CatalogueRow {
                id: item.id.into(),
                cells: vec![
                    CatalogueCell::text(item.id),
                    CatalogueCell::localized(item.clause, semio_s_plugin_norm_compliance::designator(item.clause, &Locale::De)),
                    named(item.entity),
                    kind(&item.realisation),
                    match item.realisation {
                        Realisation::Check(fragments) => CatalogueCell::Checks(fragments),
                        Realisation::DesignCase(entry) => CatalogueCell::DesignCase(entry),
                        Realisation::NotModelled(reason) => CatalogueCell::Unmodelled(reason),
                        Realisation::OutOfScope { edition, source, reason } => CatalogueCell::localized(format!("{edition} · {source} · {}", reason.en), format!("{edition} · {source} · {}", reason.de)),
                        Realisation::Data(path) => named(path),
                    },
                    CatalogueCell::SpecDescription { en: item.description.en, de: item.description.de },
                ],
            }
        }).collect(),
    }).collect()
}

fn catalogue_column_header(column: &CatalogueColumn, locale: Locale) -> String {
    let label = chrome(column.label_en, column.label_de, locale);
    match column.unit {
        Some(unit) => format!("{label} [{unit}]"),
        None => label,
    }
}

fn catalogue_row_description(table: &CatalogueTable, row: &CatalogueRow, locale: Locale, omitted: &[&str]) -> String {
    table
        .columns
        .iter()
        .enumerate()
        .filter(|(_, column)| !omitted.contains(&column.id))
        .map(|(index, column)| {
            let cell = row.cells.get(index).unwrap_or(&CatalogueCell::Empty);
            format!("{}={}", catalogue_column_header(column, locale), cell.display(locale))
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

fn catalogue_trace_row_label(table: &CatalogueTable, row: &CatalogueRow, locale: Locale) -> Option<(String, bool)> {
    let description = match row.cells.last()? {
        CatalogueCell::SpecDescription { en, de } => chrome(en, de, locale),
        _ => return None,
    };
    let cell = |column_id| {
        let index = table.columns.iter().position(|column| column.id == column_id)?;
        Some(row.cells.get(index)?.display(locale))
    };
    let (summary, truncated) = catalogue_excerpt(&description);
    Some((format!("{} · {} · {summary}", cell("clause")?, cell("kind")?), truncated))
}

fn catalogue_excerpt(description: &str) -> (String, bool) {
    const MAX_BYTES: usize = 180;
    if description.len() <= MAX_BYTES {
        return (description.to_owned(), false);
    }
    let boundary = description.floor_char_boundary(MAX_BYTES);
    let prefix = &description[..boundary];
    let end = prefix.rfind(char::is_whitespace).filter(|position| *position >= MAX_BYTES / 2).unwrap_or(boundary);
    (format!("{}…", prefix[..end].trim_end()), true)
}

fn check_trace_action(id: &str, check: &CheckResult, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let lang = protocol_locale(locale);
    let title = check.title.resolve(&lang);
    let subject = check.subject.label.resolve(&lang);
    let status = status_glyph_text(check.status, locale);
    let args = action_args_map(vec![("id", ui_value_text(&check.id)?)])?;
    let target = semio_plugin::activation_target(norm_action(controller_id, "setSelectedCheckId", Some(args))?)?;
    let (label, _) = catalogue_excerpt(&format!("{status} · {title} · {subject}"));
    let (explanation, _) = catalogue_excerpt(check.explanation.resolve(&lang).as_ref());
    let item = ui::tree_item(norm_ui_label(label)?)
        .try_id(id).map_err(|_| ui_error("ui.node.id"))?
        .try_label(check_accessible_name(check, locale)).map_err(|_| ui_error("ui.node.label"))?
        .target(target);
    let item = if explanation.is_empty() { item } else { item.description(ui_text(explanation)?) };
    item.try_build().map_err(|_| ui_error("ui.node.build"))
}

fn render_catalogue_check_row(
    table: &CatalogueTable, row: &CatalogueRow, trace: Realisation, assessment: CatalogueAssessment<'_>,
    locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>,
) -> UiAssemblyResult<BuiltNode> {
    let id = format!("norm-catalogue.table-{}.{}", table.id, row.id);
    let matching: Vec<_> = assessment.report.checks.iter().filter(|check| trace.matches_check_id(&check.id)).collect();
    let context = if !assessment.settled {
        format!("{} · {}", chrome("Assessment in progress", "Bewertung läuft", locale), matching.len())
    } else if matching.is_empty() {
        chrome("No corresponding results in this assessment", "Keine zugehörigen Ergebnisse in dieser Bewertung", locale)
    } else {
        format!("{} · {}", chrome("Assessment results", "Bewertungsergebnisse", locale), matching.len())
    };
    let (label, truncated) = catalogue_trace_row_label(table, row, locale).unwrap_or_else(|| (row.id.clone(), true));
    let omitted: &[&str] = if truncated { &["clause", "kind"] } else { &["clause", "kind", "description"] };
    let details = catalogue_row_description(table, row, locale, omitted);
    let root = ui::tree_item(norm_ui_label(label)?)
        .try_id(&id).map_err(|_| ui_error("ui.node.id"))?
        .description(ui_text(context)?);
    semio_plugin::tree_window_indexed_item(windows, root, &id, false, 1 + matching.len(), |index| {
        let Some(result_index) = index.checked_sub(1) else {
            return ui::tree_item(norm_ui_label(chrome("Clause details", "Abschnittsdetails", locale))?)
                .try_id(format!("{id}.clause-details")).map_err(|_| ui_error("ui.node.id"))?
                .default_open(true)
                .try_child(render_text_chunks(&details)?).map_err(|_| ui_error("ui.node.child"))?
                .try_build().map_err(|_| ui_error("ui.node.build"));
        };
        check_trace_action(&format!("{id}.result-{result_index}"), matching[result_index], locale, controller_id)
    })
}

fn render_catalogue_unmodelled_row(table: &CatalogueTable, row: &CatalogueRow, reason: SpecText, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("norm-catalogue.table-{}.{}", table.id, row.id);
    let (label, truncated) = catalogue_trace_row_label(table, row, locale).unwrap_or_else(|| (row.id.clone(), true));
    let root = ui::tree_item(norm_ui_label(label)?).try_id(&id).map_err(|_| ui_error("ui.node.id"))?;
    semio_plugin::tree_window_indexed_item(windows, root, &id, false, 1, |_| {
        let reason = reason.resolve(&locale);
        let description_repeats_reason = matches!(
            row.cells.last(),
            Some(CatalogueCell::SpecDescription { en, de })
                if reason == match locale { Locale::En => *en, Locale::De => *de },
        );
        let omitted: &[&str] = if truncated && !description_repeats_reason {
            &["clause", "kind", "detail"]
        } else {
            &["clause", "kind", "detail", "description"]
        };
        let details = format!("{reason}\n\n{}", catalogue_row_description(table, row, locale, omitted));
        ui::tree_item(norm_ui_label(chrome("Coverage limits", "Grenzen der Abdeckung", locale))?)
            .try_id(format!("{id}.coverage")).map_err(|_| ui_error("ui.node.id"))?
            .default_open(true)
            .try_child(render_text_chunks(&details)?).map_err(|_| ui_error("ui.node.child"))?
            .try_build().map_err(|_| ui_error("ui.node.build"))
    })
}

fn catalogue_case_subject_matches(entry_id: &str, row_id: &str, row_entry_id: &str, path: &str) -> bool {
    if entry_id != row_entry_id { return false; }
    let prefix = format!("cases[id={row_id}]");
    path.strip_prefix(&prefix).is_some_and(|suffix| suffix.is_empty() || suffix.strip_prefix('.').is_some_and(|member| !member.is_empty()))
}

fn render_catalogue_case_row(
    table: &CatalogueTable, row: &CatalogueRow, entry: &str,
    cases: &[semio_s_plugin_norm_compliance::design_case::CaseRow], assessment: Option<CatalogueAssessment<'_>>,
    locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>,
    add_case: &dyn Fn(&CatalogueTable, &CatalogueRow) -> UiAssemblyResult<Option<BuiltNode>>,
) -> UiAssemblyResult<BuiltNode> {
    let id = format!("norm-catalogue.table-{}.{}", table.id, row.id);
    let matching: Vec<_> = assessment.into_iter().flat_map(|value| &value.report.checks).filter(|check| {
        cases.iter().any(|case| catalogue_case_subject_matches(entry, &case.id, &case.entry_id, &check.subject.path))
    }).collect();
    let trace_label = catalogue_trace_row_label(table, row, locale);
    let (label, details) = match trace_label {
        Some((label, truncated)) => {
            let omitted: &[&str] = if truncated { &["clause", "kind"] } else { &["clause", "kind", "description"] };
            (label, catalogue_row_description(table, row, locale, omitted))
        }
        None => (row.id.clone(), catalogue_row_description(table, row, locale, &[])),
    };
    let root = ui::tree_item(norm_ui_label(label)?).try_id(&id).map_err(|_| ui_error("ui.node.id"))?;
    semio_plugin::tree_window_indexed_item(windows, root, &id, false, 2 + matching.len(), |index| match index {
        0 if details.len() <= 480 => tree_item_desc(format!("{id}.detail-0"), norm_ui_label(&details)?, None),
        0 => ui::tree_item(norm_ui_label(chrome("Clause details", "Abschnittsdetails", locale))?)
            .try_id(format!("{id}.detail-0")).map_err(|_| ui_error("ui.node.id"))?
            .default_open(true)
            .try_child(render_text_chunks(&details)?).map_err(|_| ui_error("ui.node.child"))?
            .try_build().map_err(|_| ui_error("ui.node.build")),
        1 => add_case(table, row)?.ok_or_else(|| ui_error("ui.catalogue.case")),
        _ => check_trace_action(&format!("{id}.result-{}", index - 2), matching[index - 2], locale, controller_id),
    })
}

fn render_catalogue_row(table: &CatalogueTable, row: &CatalogueRow, locale: Locale, column_band: &str, add_case: Option<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    const CHUNK_BYTES: usize = 480;
    let id = format!("norm-catalogue.table-{}.{}", table.id, row.id);
    let text = catalogue_row_description(table, row, locale, &[]);
    let trace_label = catalogue_trace_row_label(table, row, locale);
    if text.len() <= CHUNK_BYTES {
        return match trace_label {
            Some((label, truncated)) => {
                let omitted: &[&str] = if truncated { &["clause", "kind"] } else { &["clause", "kind", "description"] };
                let metadata = catalogue_row_description(table, row, locale, omitted);
                if let Some(action) = add_case {
                    let detail = tree_item_desc(format!("{id}.detail-0"), norm_ui_label(metadata)?, None)?;
                    tree_group(id, norm_ui_label(label)?, false, ui_node_list([Ok(detail), Ok(action)])?)
                } else {
                    tree_item_desc(id, norm_ui_label(label)?, Some(metadata))
                }
            }
            None => tree_item_desc(id, norm_ui_label(text)?, Some(column_band.to_owned())),
        };
    }
    let mut details = UiFixedList::default();
    let mut remaining = text.as_str();
    let mut index = 0;
    while !remaining.is_empty() {
        let boundary = remaining.char_indices().map(|(index, _)| index).find(|&index| index > CHUNK_BYTES);
        let end = boundary.map_or(remaining.len(), |index| remaining[..index].char_indices().last().map_or(index, |(position, _)| position));
        let (chunk, tail) = remaining.split_at(end);
        details.try_push(tree_item_desc(format!("{id}.detail-{index}"), norm_ui_label(chunk)?, None)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
        remaining = tail;
        index += 1;
    }
    if let Some(action) = add_case {
        details.try_push(action).map_err(|_| ui_error("ui.fixed-capacity"))?;
    }
    let label = trace_label.map(|(label, _)| label).unwrap_or_else(|| row.id.clone());
    tree_group(id, norm_ui_label(label)?, true, details)
}

fn render_catalogue_examples(examples: &[ExampleSource], locale: Locale, controller_id: &'static str) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut items = UiFixedList::default();
    if examples.is_empty() {
        items
            .try_push(tree_item_desc("norm-catalogue.empty", norm_ui_label(chrome("Examples", "Beispiele", locale))?, Some(chrome("No examples", "Keine Beispiele", locale)))?)
            .map_err(|_| ui_error("ui.fixed-capacity"))?;
    } else {
        for example in examples {
            let args = action_args_map(vec![("exampleId", ui_value_text(example.id())?)])?;
            items
                .try_push(tree_item_with_action(
                    format!("norm-catalogue.{}", example.id()),
                    norm_ui_label(example.label().resolve(Terminology::Native, locale))?,
                    None,
                    norm_action(controller_id, "setActiveExample", Some(args))?,
                )?)
                .map_err(|_| ui_error("ui.fixed-capacity"))?;
        }
    }
    Ok(items)
}

/// 📚️ Catalogue panel: example picker plus optional normative reference tables (windowed).
///
/// ```ignore
/// render_catalogue(&examples, &tables, locale, CONTROLLER_ID, &TreeWindows::for_body(view, BODY_CATALOGUE), Some(assessment))
/// ```
pub fn render_catalogue(
    examples: &[ExampleSource],
    tables: &[CatalogueTable],
    locale: Locale,
    controller_id: &'static str,
    windows: &TreeWindows<'_>,
    report: Option<CatalogueAssessment<'_>>,
) -> UiAssemblyResult<BuiltNode> {
    render_catalogue_inner(examples, tables, locale, controller_id, windows, report, None, &[], &[])
}

fn render_catalogue_inner(
    examples: &[ExampleSource], tables: &[CatalogueTable], locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>, report: Option<CatalogueAssessment<'_>>,
    add_case: Option<&dyn Fn(&CatalogueTable, &CatalogueRow) -> UiAssemblyResult<Option<BuiltNode>>>,
    cases: &[semio_s_plugin_norm_compliance::design_case::CaseRow],
    entries: &[semio_s_plugin_norm_compliance::design_case::CaseEntry],
) -> UiAssemblyResult<BuiltNode> {
    let example_items = render_catalogue_examples(examples, locale, controller_id)?;
    let mut builder = PanelTreeBuilder::new("norm-catalogue")?.section(
        "norm-catalogue.examples",
        Some(norm_ui_label(chrome("Examples", "Beispiele", locale))?),
        true,
        example_items,
    )?;
    for table in tables {
        let section_id = format!("norm-catalogue.table-{}", table.id);
        let title = chrome(table.title_en, table.title_de, locale);
        let citation = if table.clause.part.is_empty() && table.clause.section.is_empty() { table.clause.family.clone() } else { table.clause.text(&locale) };
        let header = format!("{title} · {citation} · ({})", table.rows.len());
        let column_band = table.columns.iter().map(|column| catalogue_column_header(column, locale)).collect::<Vec<_>>().join(" | ");
        let rows: Vec<&CatalogueRow> = table.rows.iter().collect();
        builder = builder.window_section_or_placeholder(
            windows,
            &section_id,
            Some(norm_ui_label(header)?),
            false,
            &rows,
            |row| {
                if let Some(reason) = row.cells.iter().find_map(|cell| match cell { CatalogueCell::Unmodelled(reason) => Some(*reason), _ => None }) {
                    return render_catalogue_unmodelled_row(table, row, reason, locale, windows);
                }
                if let Some(report) = report {
                    if let Some(fragments) = row.cells.iter().find_map(|cell| match cell { CatalogueCell::Checks(fragments) => Some(*fragments), _ => None }) {
                        return render_catalogue_check_row(table, row, Realisation::Check(fragments), report, locale, controller_id, windows);
                    }
                }
                if let Some(add) = add_case {
                    if let Some(entry) = row.cells.iter().find_map(|cell| match cell { CatalogueCell::DesignCase(entry) => Some(*entry), _ => None }).filter(|id| entries.iter().any(|entry| entry.id == *id)) {
                        return render_catalogue_case_row(table, row, entry, cases, report, locale, controller_id, windows, add);
                    }
                }
                render_catalogue_row(table, row, locale, &column_band, None)
            },
            norm_ui_label(chrome("Empty table", "Leere Tabelle", locale))?,
        )?;
    }
    builder.build()
}

/// 📚️ Editable catalogue with direct case actions and the hosted case browser.
pub fn render_catalogue_with_case_browser<C: semio_s_plugin_norm_compliance::design_case::CaseCatalogue>(examples: &[ExampleSource], tables: &[CatalogueTable], rows: &[semio_s_plugin_norm_compliance::design_case::CaseRow], locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>, report: Option<CatalogueAssessment<'_>>) -> UiAssemblyResult<BuiltNode> {
    let entries = C::entries();
    let add = |table: &CatalogueTable, row: &CatalogueRow| {
        let entry = row.cells.iter().find_map(|cell| match cell { CatalogueCell::DesignCase(entry) => Some(*entry), _ => None });
        match entry.filter(|id| entries.iter().any(|entry| entry.id == *id)) {
            Some(id) => super::case_add_action::<C>(rows, id, &format!("{}.{}", table.id, row.id), locale, controller_id).map(Some),
            None => Ok(None),
        }
    };
    let catalogue = render_catalogue_inner(examples, tables, locale, controller_id, windows, report, Some(&add), rows, &entries)?;
    super::with_case_browser::<C>(catalogue, rows, locale, controller_id, windows)
}

/// 🔍️ Full check card for the inspection panel; an [`INSPECTED_ENTITY`] address shows the entry without a check, never an unrelated one.
pub fn render_inspection(report: &CheckReport, selected_check_id: Option<&str>, locale: Locale, controller_id: Option<&'static str>) -> UiAssemblyResult<BuiltNode> {
    let checks = &report.checks;
    let unchecked = selected_check_id.and_then(|selected| crate::protocol::wire::decode_scoped_identity(selected).ok()).and_then(|segments| match segments.as_slice() {
        [kind, id] if *kind == INSPECTED_ENTITY => Some(id.to_string()),
        _ => None,
    });
    if let Some(entity) = unchecked {
        let items = ui_node_list([tree_item_desc("norm-inspection.unchecked", norm_ui_label(entity)?, Some(chrome("No check names this entry", "Kein Nachweis nennt diesen Eintrag", locale)))])?;
        return PanelTreeBuilder::new("norm-inspection")?.section("norm-inspection.summary", Some(norm_ui_label(chrome("Inspection", "Inspektion", locale))?), true, items)?.build();
    }
    let position = selected_check_id.and_then(|selected| checks.iter().position(|check| check.id == selected));
    if let Some(selected) = selected_check_id.filter(|_| position.is_none() && !checks.is_empty()) {
        let items = ui_node_list([tree_item_desc("norm-inspection.unavailable", norm_ui_label(chrome("Check", "Nachweis", locale))?, Some(format!("{} ({selected})", chrome("Selected check not available", "Ausgewählter Nachweis nicht verfügbar", locale))))])?;
        return PanelTreeBuilder::new("norm-inspection")?.section("norm-inspection.summary", Some(norm_ui_label(chrome("Inspection", "Inspektion", locale))?), true, items)?.build();
    }
    let index = position.unwrap_or(0);
    let Some(check) = checks.get(index) else {
        let items = ui_node_list([tree_item_desc("norm-inspection.empty", norm_ui_label(chrome("Check", "Nachweis", locale))?, Some(chrome("No checks", "Keine Nachweise", locale)))])?;
        return PanelTreeBuilder::new("norm-inspection")?.section("norm-inspection.summary", Some(norm_ui_label(chrome("Inspection", "Inspektion", locale))?), true, items)?.build();
    };
    let protocol_locale = protocol_locale(locale);
    let spec = ChecksWindowSpec { controller_id, ..ChecksWindowSpec::default() };
    let mut rows = vec![
        tree_item_desc("norm-inspection.check.id", norm_ui_label(chrome("Id", "Kennung", locale))?, Some(check.id.clone()))?,
        tree_item_desc("norm-inspection.check.part", norm_ui_label(chrome("Part", "Teil", locale))?, Some(check.part.clone()))?,
        tree_item_desc("norm-inspection.check.subject", norm_ui_label(chrome("Subject", "Gegenstand", locale))?, Some(check.subject.label.resolve(&protocol_locale).to_string()))?,
    ];
    if !check.subject.path.is_empty() {
        rows.push(tree_item_desc("norm-inspection.check.subject-path", norm_ui_label(chrome("Subject path", "Gegenstandspfad", locale))?, Some(check.subject.path.clone()))?);
    }
    rows.push(tree_item_desc("norm-inspection.check.title", norm_ui_label(chrome("Title", "Titel", locale))?, Some(check.title.resolve(&protocol_locale).to_string()))?);
    rows.extend(check_detail_rows("norm-inspection.check", check, locale, &spec)?);
    rows.push(tree_item_desc("norm-inspection.check.annex", norm_ui_label(chrome("Annex", "Anhang", locale))?, Some(check.annex.label().into()))?);
    let items = ui_node_list(rows.into_iter().map(Ok))?;
    let tree = PanelTreeBuilder::new("norm-inspection")?
        .section("norm-inspection.check", Some(norm_ui_label(format!("{} {}", chrome("Check", "Nachweis", locale), index + 1))?), true, items)?
        .build()?;
    ui::column().try_children([utilisation_progress_node(check.status, check.rated_utilisation(), locale)?, tree]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}

/// ❓️ The unknown-body-key fallback every norm app's `render` ends with.
pub fn render_unknown_body(body_key: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_text(format!("{}: {body_key}", chrome("Unknown body", "Unbekannter Inhalt", locale)))
}
//#endregion 🔖️Render

#[cfg(test)]
mod case_result_tests {
    use super::{catalogue_case_subject_matches, CatalogueCell, Locale};
    #[test]
    fn a_number_cell_has_the_decimal_comma_in_german_only() {
        let cell = CatalogueCell::number(0.16, 2);
        assert_eq!((cell.display(Locale::En).as_str(), cell.display(Locale::De).as_str()), ("0.16", "0,16"));
    }
    #[test]
    fn case_subjects_match_the_neutral_fixture() {
        for line in include_str!("../🧪️tests/🔬️unit/🧫️fixtures/catalogue-case-results.tsv").lines().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(catalogue_case_subject_matches(fields[0], fields[1], fields[2], fields[3]), fields[4] == "true", "{line}");
        }
    }
}
