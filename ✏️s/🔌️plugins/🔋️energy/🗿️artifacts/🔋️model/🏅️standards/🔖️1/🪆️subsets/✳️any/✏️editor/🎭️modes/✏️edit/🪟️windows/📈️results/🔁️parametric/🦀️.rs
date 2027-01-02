//! 🔁️ The parametric runs section of the results window: the inputs being varied, the number of runs they make, the
//! state of every run and the results ranked by a chosen figure. Every control is a select, an input or a button, so
//! the keyboard reaches all of them.

use super::config::{ResultsViewState, KEPT_BYTES};
use super::{args, button, column, input, kept_runs, kept_text, line, select, table_node, tree, Section, DISCARD_RUNS_ACTION_ID, KEPT_RUNS};
use crate::editor_results::parametric::journal::{self, Draft, AXES_BYTES};
use crate::editor_results::parametric::{best_table, figure_names, ranked_table, status_table, Sort};
use crate::editor_results::report::{say, Table};
use crate::model::{EntityId, Model};
use crate::session::run_queue::{QueueEnd, RunQueue, RunStatus};
use crate::session::variation::{expand, run_count, validate, variation_label, Parameter, SpecFault};
use semio_plugin::plugin_app_close_prelude::InputKind;
use semio_plugin::{ActionArgDef, ActionDefinition, ActionKind, BuiltNode, InteractiveJobClassification, UiAssemblyResult};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const START_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::START_PARAMETRIC_RUNS_ACTION_ID;
pub const ADVANCE_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::ADVANCE_PARAMETRIC_RUN_ACTION_ID;
pub const CANCEL_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::CANCEL_PARAMETRIC_RUNS_ACTION_ID;
pub const APPLY_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::APPLY_PARAMETRIC_VARIANT_ACTION_ID;
pub const DISCARD_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::DISCARD_PARAMETRIC_RUNS_ACTION_ID;
/// 🆚️ Variants shown beside the baseline in the run comparison.
const COMPARED_VARIANTS: usize = 3;
/// ✂️ Characters of a run's name in a select.
const OPTION_CHARS: usize = 120;

/// 🎬️ The verbs of parametric runs; only applying a variant writes the document.
pub fn actions() -> Vec<ActionDefinition> {
    let define = |id: &str, en: &str, de: &str, kind: ActionKind, about: (&str, &str), arguments: Vec<ActionArgDef>, in_palette: bool| {
        let mut action = ActionDefinition { in_palette, ..ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), kind) }.with_args(arguments).describe(LocalizedLabel::native(about.0, about.1));
        action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
        action
    };
    let run = || ActionArgDef::number("run", LocalizedLabel::native("Run number, 0 is the baseline", "Laufnummer, 0 ist die Ausgangsvariante"));
    vec![
        define(
            START_ACTION_ID,
            "Start parametric runs",
            "Parameterläufe starten",
            ActionKind::View,
            ("Runs the model as it is and every combination of the chosen inputs, one at a time, without changing the model.", "Rechnet das Modell im Ist-Zustand und jede Kombination der gewählten Größen nacheinander, ohne das Modell zu ändern."),
            Vec::new(),
            true,
        ),
        define(
            ADVANCE_ACTION_ID,
            "Continue parametric runs",
            "Parameterläufe fortsetzen",
            ActionKind::View,
            (
                "Takes the next step of the running parametric queue; `resume` restarts the current run of an interrupted queue, or continues a queue stopped by a model change on the changed model.",
                "Führt den nächsten Schritt der Parameterläufe aus; `resume` startet den aktuellen Lauf einer unterbrochenen Folge neu oder setzt eine wegen einer Modelländerung beendete Folge mit dem geänderten Modell fort.",
            ),
            vec![ActionArgDef::text("resume", LocalizedLabel::native("Resume", "Fortsetzen"))],
            false,
        ),
        define(
            CANCEL_ACTION_ID,
            "Cancel parametric runs",
            "Parameterläufe abbrechen",
            ActionKind::View,
            ("Cancels one run, or all remaining runs without a run number. Finished results stay.", "Bricht einen Lauf ab, ohne Laufnummer alle ausstehenden. Fertige Ergebnisse bleiben."),
            vec![run()],
            true,
        ),
        define(
            DISCARD_ACTION_ID,
            "Discard parametric runs",
            "Parameterläufe verwerfen",
            ActionKind::View,
            ("Removes the list and the results of parametric runs that are no longer running.", "Entfernt Liste und Ergebnisse der Parameterläufe, die nicht mehr laufen."),
            Vec::new(),
            true,
        ),
        define(
            APPLY_ACTION_ID,
            "Apply parametric variant",
            "Parametervariante übernehmen",
            ActionKind::Mutation,
            ("Writes the inputs of one finished variant to the model as one undo step.", "Schreibt die Größen einer fertigen Variante als einen Rückgängig-Schritt ins Modell."),
            vec![run().required()],
            true,
        ),
    ]
}

fn short(label: &str) -> String {
    label.chars().take(OPTION_CHARS).collect()
}

fn code(index: usize, locale: Locale) -> String {
    if index == 0 {
        say(locale, "Baseline", "Ausgangsvariante").to_string()
    } else {
        format!("V{index}")
    }
}

fn names(queue: &RunQueue<crate::editor_results::report::Comparable>, catalog: &Model, locale: Locale) -> Vec<String> {
    queue.plan().iter().enumerate().map(|(index, settings)| if index == 0 { code(0, locale) } else { format!("{} · {}", code(index, locale), variation_label(catalog, settings, locale)) }).collect()
}

fn kept(view: &ResultsViewState, index: usize) -> Option<ResultsViewState> {
    match journal::read(&view.parametric_journal).ok()?.runs().get(index) {
        Some(RunStatus::Done(figures)) => with_kept(view, *figures),
        _ => None,
    }
}

fn with_kept(view: &ResultsViewState, figures: crate::editor_results::report::Comparable) -> Option<ResultsViewState> {
    let mut runs = kept_runs(view);
    if runs.len() >= KEPT_RUNS {
        runs.remove(0);
    }
    let mut next = view.clone();
    next.kept_count += 1;
    runs.push((format!("#{}", next.kept_count), figures));
    next.kept = kept_text(&runs);
    (next.kept.len() <= KEPT_BYTES).then_some(next)
}

/// ✏️ One choice of this section applied to a view; `None` for an unknown field or an inadmissible value.
pub fn with_choice(view: &ResultsViewState, field: &str, value: &str) -> Option<ResultsViewState> {
    let mut next = view.clone();
    match field.strip_prefix("parametric.")? {
        "sort" => next.parametric_sort = Sort::parse(value).text(),
        "run" => next.parametric_run = value.trim().parse().ok()?,
        "keep" => next = kept(view, value.trim().parse().ok()?)?,
        slot => {
            let (index, part) = slot.split_once('.')?;
            let mut drafts = journal::drafts(&view.parametric_axes);
            let draft = drafts.get_mut(index.parse::<usize>().ok()?)?;
            match part {
                "parameter" if value.is_empty() => *draft = Draft::default(),
                "parameter" => *draft = Draft { parameter: Some(Parameter::from_id(value)?), target: None, values: draft.values.clone() },
                "target" if value.is_empty() => draft.target = None,
                "target" => draft.target = Some(EntityId(value.parse().ok()?)),
                "values" => draft.values = value.to_string(),
                _ => return None,
            }
            next.parametric_axes = journal::drafts_text(&drafts);
        }
    }
    (next.parametric_axes.len() <= AXES_BYTES && next.is_valid()).then_some(next)
}

fn fault_line(fault: SpecFault, locale: Locale) -> String {
    match fault.axis {
        Some(axis) => format!("{} {}: {}", say(locale, "Input", "Größe"), axis + 1, fault.reason.message(locale)),
        None => fault.reason.message(locale).to_string(),
    }
}

/// 🔢️ What the inputs as typed would start: the number of runs, or every reason they are refused.
pub fn preview(view: &ResultsViewState, catalog: &Model, locale: Locale) -> Vec<String> {
    let axes = match journal::axes(&journal::drafts(&view.parametric_axes)) {
        Ok(axes) => axes,
        Err(fault) => return vec![fault_line(fault, locale)],
    };
    let faults = validate(&axes, catalog);
    if faults.is_empty() {
        let runs = expand(&axes).len();
        return vec![format!("{}: {runs}", say(locale, "Runs to start, the baseline included", "Zu startende Läufe einschließlich Ausgangsvariante"))];
    }
    let mut lines: Vec<String> = faults.into_iter().map(|fault| fault_line(fault, locale)).collect();
    if !axes.is_empty() {
        lines.push(format!("{}: {}", say(locale, "Runs these values would make", "Läufe, die diese Werte ergäben"), run_count(&axes)));
    }
    lines
}

/// 🔒️ Why the normal energy simulation does not start while parametric runs are in progress.
pub fn hold_reason(locale: Locale) -> &'static str {
    say(locale, "Parametric runs are in progress, so the normal simulation does not start. Wait for them or cancel them.", "Parameterläufe sind unterwegs, daher startet die normale Simulation nicht. Warte, bis sie fertig sind, oder brich sie ab.")
}

fn queue_controls(queue: &RunQueue<crate::editor_results::report::Comparable>, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let resume = |label: &str| button("parametric.continue", label, ADVANCE_ACTION_ID, Some(args(&[("resume", "true")])?));
    let discard = || button("parametric.discard-runs", say(locale, "Discard these runs", "Diese Läufe verwerfen"), DISCARD_ACTION_ID, None);
    let start = || button("parametric.start", say(locale, "Start runs", "Läufe starten"), START_ACTION_ID, None);
    Ok(match queue.end() {
        _ if queue.plan().is_empty() => vec![start()?],
        None => vec![button("parametric.cancel", say(locale, "Cancel all runs", "Alle Läufe abbrechen"), CANCEL_ACTION_ID, None)?, resume(say(locale, "Continue if stalled", "Fortsetzen, falls stehengeblieben"))?],
        Some(QueueEnd::Superseded) => vec![resume(say(locale, "Continue with the changed model", "Mit dem geänderten Modell fortsetzen"))?, discard()?],
        Some(_) => vec![start()?, discard()?],
    })
}

fn axis_controls(view: &ResultsViewState, catalog: &Model, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut controls = Vec::new();
    for (index, draft) in journal::drafts(&view.parametric_axes).iter().enumerate() {
        let number = index + 1;
        let mut parameters = vec![(String::new(), say(locale, "Not varied", "Nicht variiert").to_string())];
        parameters.extend(Parameter::ALL.map(|parameter| (parameter.id().to_string(), parameter.label(locale).to_string())));
        controls.push(select(&format!("parametric.{index}.parameter"), &format!("{} {number}", say(locale, "Input", "Größe")), draft.parameter.map_or("", Parameter::id), &parameters)?);
        let Some(parameter) = draft.parameter else { continue };
        let targets = parameter.targets(catalog);
        if !targets.is_empty() {
            let mut options = vec![(String::new(), say(locale, "All, or choose one", "Alle oder eines wählen").to_string())];
            options.extend(targets.into_iter().take(semio_ui_contract::UI_FIXED_LIST_ITEMS - 1).map(|(id, name)| (id.0.to_string(), short(&name))));
            controls.push(select(&format!("parametric.{index}.target"), &format!("{} {number}", say(locale, "Element", "Element")), &draft.target.map_or_else(String::new, |target| target.0.to_string()), &options)?);
        }
        let unit = if parameter.unit().is_empty() { String::new() } else { format!(" [{}]", parameter.unit()) };
        controls.push(input(&format!("parametric.{index}.values"), &format!("{} {number}{unit}, {}", say(locale, "Values", "Werte"), say(locale, "separated by ;", "getrennt durch ;")), &draft.values, InputKind::Text)?);
    }
    Ok(controls)
}

fn run_controls(view: &ResultsViewState, queue: &RunQueue<crate::editor_results::report::Comparable>, names: &[String], locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut controls = Vec::new();
    if queue.plan().is_empty() {
        return Ok(controls);
    }
    let sort = Sort::parse(&view.parametric_sort);
    let sorts: Vec<(String, String)> = figure_names(locale)
        .into_iter()
        .enumerate()
        .flat_map(|(figure, name)| [(Sort { figure, descending: false }.text(), format!("{name} ↑")), (Sort { figure, descending: true }.text(), format!("{name} ↓"))])
        .take(semio_ui_contract::UI_FIXED_LIST_ITEMS)
        .collect();
    controls.push(select("parametric.sort", say(locale, "Sort by", "Sortieren nach"), &sort.text(), &sorts)?);
    let index = (view.parametric_run as usize).min(names.len() - 1);
    let options: Vec<(String, String)> = names.iter().enumerate().map(|(index, name)| (index.to_string(), short(name))).collect();
    controls.push(select("parametric.run", say(locale, "Run", "Lauf"), &index.to_string(), &options)?);
    let number = index.to_string();
    match queue.runs().get(index) {
        Some(RunStatus::Waiting | RunStatus::Requested | RunStatus::Running { .. }) if queue.active() => {
            controls.push(button("parametric.cancel-one", say(locale, "Cancel this run", "Diesen Lauf abbrechen"), CANCEL_ACTION_ID, Some(args(&[("run", &number)])?))?)
        }
        Some(RunStatus::Done(_)) => {
            if index > 0 && !queue.active() {
                controls.push(button("parametric.apply", say(locale, "Apply this variant to the model", "Diese Variante ins Modell übernehmen"), APPLY_ACTION_ID, Some(args(&[("run", &number)])?))?);
            }
            controls.push(button("parametric.keep", say(locale, "Keep this run for comparison", "Diesen Lauf zum Vergleich behalten"), super::SET_VIEW_ACTION_ID, Some(args(&[("field", "parametric.keep"), ("value", &number)])?))?);
            controls.push(button("parametric.discard", say(locale, "Discard kept runs", "Behaltene Läufe verwerfen"), DISCARD_RUNS_ACTION_ID, None)?);
        }
        _ => {}
    }
    Ok(controls)
}

fn tables(view: &ResultsViewState, queue: &RunQueue<crate::editor_results::report::Comparable>, names: &[String], locale: Locale) -> Vec<(&'static str, Table)> {
    let sort = Sort::parse(&view.parametric_sort);
    let codes: Vec<String> = (0..names.len()).map(|index| code(index, locale)).collect();
    let mut tables = vec![("parametric-status", status_table(queue, names, locale)), ("parametric-ranked", ranked_table(queue, names, sort, locale))];
    tables.extend(best_table(queue, &codes, sort, COMPARED_VARIANTS, locale).map(|table| ("parametric-compare", table)));
    tables
}

/// 🪟️ The window while the parametric section is chosen; it needs no published results.
pub fn render(view: &ResultsViewState, catalog: &Model, revision: Option<[u8; 32]>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let sections: Vec<(String, String)> = Section::ALL.iter().map(|section| (section.id().to_string(), section.label(locale).to_string())).collect();
    let Ok(queue) = journal::read(&view.parametric_journal) else {
        return column(vec![line("parametric-journal-full", say(locale, "The parameter-run history exceeds the results window's limit.", "Der Parameterlaufverlauf überschreitet die Grenze des Ergebnisfensters."))?]);
    };
    let names = names(&queue, catalog, locale);
    let mut controls = vec![select("section", say(locale, "Section", "Abschnitt"), Section::Parametric.id(), &sections)?];
    controls.extend(axis_controls(view, catalog, locale)?);
    controls.extend(queue_controls(&queue, locale)?);
    controls.extend(run_controls(view, &queue, &names, locale)?);
    let mut children = Vec::new();
    for (index, text) in preview(view, catalog, locale).iter().enumerate() {
        children.push(line(&format!("parametric-preview.{index}"), text)?);
    }
    if !queue.plan().is_empty() && revision.is_some_and(|revision| revision != queue.base_revision()) {
        children.push(line("banner", say(locale, "OUTDATED: the model changed after these runs were started", "VERALTET: Das Modell wurde nach dem Start dieser Läufe geändert"))?);
    }
    if queue.end() == Some(QueueEnd::Superseded) {
        children.push(line(
            "parametric-superseded",
            say(
                locale,
                "The model changed, so the runs stopped after the one in progress. Continue with the changed model, which runs the baseline again, or discard the runs.",
                "Das Modell wurde geändert, daher endeten die Läufe nach dem gerade laufenden. Setze mit dem geänderten Modell fort, wobei die Ausgangsvariante neu gerechnet wird, oder verwirf die Läufe.",
            ),
        )?);
    }
    children.push(tree(controls, locale)?);
    if !queue.plan().is_empty() {
        for (id, table) in tables(view, &queue, &names, locale) {
            children.push(table_node(id, &table, 0)?);
        }
    }
    column(children)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
