//! 🪧️ Panel groups of the tool run ledger: the ready group and the run panel group of the history panel. See [`super`].

use super::*;
use semio_ui_locale::Terminology;
use semio_ui_locale::Locale;
use semio_plugin_interaction::UiAssemblyResult;

//#region 🔖️Panel
/// ▶️ The ready group of a run-declaring tool with no run yet: its status and a real Start button carrying the tool id.
pub(super) fn tool_run_panel_ready_group(tool_id: &str, controller_id: &str, locale: Locale, label: &str, blocked: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let error = ui_assembly_error;
    let scope = format!("{}.ready", semio_framework_tool_run::TOOL_RUN_PANEL_ID);
    let status = text(Label(UiText::clipped(blocked.unwrap_or_else(|| ToolRunLabel::ReadyToStart.text(locale)))))
        .live(Liveness::Polite)
        .try_id(format!("{scope}.status"))
        .map_err(|_| error("tool-run-panel.ready-status-id"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.ready-status"))?;
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| error("tool-run-panel.ready-args"))?;
    arguments.push(TOOL_RUN_ARG_TOOL_ID.to_string(), UiValue::Text(UiText::clipped(tool_id))).map_err(|_| error("tool-run-panel.ready-args"))?;
    let action = ToolRunAction::Start;
    let action_id = ActionId::try_v1(controller_id, action.id()).ok_or_else(|| error("tool-run-panel.action-id"))?;
    let start = button(Label(UiText::clipped(action.label().text(locale))))
        .disabled(blocked.is_some())
        .try_id(format!("{scope}.{}", action.id()))
        .map_err(|_| error("tool-run-panel.button-id"))?
        .try_shortcut(action.chord())
        .map_err(|_| error("tool-run-panel.button-shortcut"))?
        .try_on_with(Trigger::Activate, action_id, UiValue::Map(arguments.finish()))
        .map_err(|_| error("tool-run-panel.button-binding"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.button"))?;
    let mut buttons = BuiltChildren::default();
    buttons.try_push(start).map_err(|_| error("tool-run-panel.buttons"))?;
    let toolbar = row().wrap(true).try_id(format!("{scope}.actions")).map_err(|_| error("tool-run-panel.actions-id"))?.try_children(buttons).map_err(|_| error("tool-run-panel.actions"))?.try_build().map_err(|_| error("tool-run-panel.actions-build"))?;
    let mut children = BuiltChildren::default();
    for child in [status, toolbar] {
        children.try_push(child).map_err(|_| error("tool-run-panel.children"))?;
    }
    column()
        .try_label(label)
        .map_err(|_| error("tool-run-panel.label"))?
        .try_id(scope)
        .map_err(|_| error("tool-run-panel.id"))?
        .try_children(children)
        .map_err(|_| error("tool-run-panel.children"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.build"))
}

fn panel_step_key(scope: &str, generation: u32, source: &str, sequence: u64) -> String {
    format!("{scope}.step.{generation}.{source}.{sequence}")
}

fn panel_step_rows<'a>(native: Option<&'a ToolRunStepRing>, framework: &'a ToolRunStepRing) -> Vec<(&'static str, &'a ToolRunStep)> {
    native.into_iter().flat_map(|ring| ring.iter().map(|step| ("native", step))).chain(framework.iter().map(|step| ("framework", step))).collect()
}

type PanelCounterRow<'a> = (u16, &'a str, String, u64);

fn panel_counter_rows<'a>(definitions: &'a [semio_framework_tool_run::ToolRunCounterDefinition], counters: &[semio_framework_tool_run::ToolRunCounter], locale: Locale) -> Vec<PanelCounterRow<'a>> {
    definitions.iter().enumerate().filter_map(|(index, definition)| {
        let index = u16::try_from(index).ok()?;
        let value = counters.iter().find(|counter| counter.counter == index)?.value;
        Some((index, definition.id.as_str(), definition.label.resolve(Terminology::Native, locale).to_string(), value))
    }).collect()
}

fn panel_resolved_text(rows: &[PanelCounterRow<'_>]) -> Option<String> {
    let decided = rows.iter().find(|(_, id, _, _)| *id == "decided")?;
    let total = rows.iter().find(|(_, id, _, _)| *id == "total")?;
    Some(format!("{}: {}/{}", decided.2, decided.3, total.3))
}

/// 🔤️ The tool's unit as the heading of its count ("Decisions:"), which reads correctly for every number including one.
fn tool_run_counted_unit(unit: &str) -> String {
    let mut letters = unit.chars();
    letters.next().map_or_else(String::new, |first| format!("{}{}:", first.to_uppercase(), letters.as_str()))
}

fn panel_action_legal(action: ToolRunAction, state: ToolRunState, publishing: bool) -> bool {
    action.is_legal_in(Some(state)) && !(action == ToolRunAction::Abort && state == ToolRunState::Finalizing && publishing)
}

/// 🗂️ The run's log folded away: each counter and each different step line once, for a run a person follows in the tool's own
/// windows. Its key `<group>.details` tells a shell that the run does not open the panel.
fn tool_run_panel_details(scope: &str, locale: Locale, counters: &[PanelCounterRow<'_>], steps: &[String]) -> UiAssemblyResult<BuiltNode> {
    let error = ui_assembly_error;
    let title = if locale == Locale::De { "Einzelheiten" } else { "Details" };
    let mut seen = std::collections::BTreeSet::new();
    let lines = counters.iter().map(|(_, _, label, value)| format!("{label}: {value}")).chain(steps.iter().filter(|step| seen.insert(step.as_str())).cloned());
    let mut rows = BuiltChildren::default();
    for (index, line) in lines.enumerate() {
        let item = tree_item(Label(UiText::clipped(&line))).try_id(format!("{scope}.details.{index}")).map_err(|_| error("tool-run-panel.details-id"))?.try_build().map_err(|_| error("tool-run-panel.details-item"))?;
        rows.try_push(item).map_err(|_| error("tool-run-panel.details-rows"))?;
    }
    let section = tree_section(Label(UiText::clipped(title)))
        .default_open(false)
        .try_id(format!("{scope}.log"))
        .map_err(|_| error("tool-run-panel.details-section-id"))?
        .try_children(rows)
        .map_err(|_| error("tool-run-panel.details-section"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.details-section-build"))?;
    let mut sections = BuiltChildren::default();
    sections.try_push(section).map_err(|_| error("tool-run-panel.details"))?;
    tree()
        .try_label(title)
        .map_err(|_| error("tool-run-panel.details-label"))?
        .try_id(format!("{scope}.details"))
        .map_err(|_| error("tool-run-panel.details-tree-id"))?
        .try_children(sections)
        .map_err(|_| error("tool-run-panel.details-tree"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.details-build"))
}

/// 🪧️ One run's panel group (§2.6); an aborted run keeps only its status and its buttons: polite status, progressbar, real buttons with `aria-keyshortcuts` addressing the
/// run by id, step log (live off) and a keyboard-navigable trace list; every id is scoped `framework.toolRun.<run>.`.
///
/// 👁️ The throttle belongs to the ANNOUNCEMENT, never to the text. Publishing the last ANNOUNCED
/// string froze the visible pill at whatever stage the run was in when it was first announced:
/// a `Finalized` run still read `Evaluating nodes (1/2)` on 6021 at 18:28 while its own progress
/// bar had moved on (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). A sighted reader is watching the
/// same string a reader hears, so the string is always current and only `live` is rationed.
pub(super) fn tool_run_panel_group<A: ArtifactApp>(entry: &mut ToolRunEntry<A>, controller_id: &str, locale: Locale, label: &str) -> UiAssemblyResult<BuiltNode> {
    let error = ui_assembly_error;
    let scope = semio_framework_tool_run::tool_run_panel_group_id(entry.slot.run);
    let state = entry.slot.state;
    let run_progress = entry.progress();
    let stage_count = entry.definition.stages.len();
    let stage_number = usize::from(run_progress.stage) + 1;
    let stage_label = entry.definition.stage(run_progress.stage).map_or_else(String::new, |stage| stage.label.resolve(Terminology::Native, locale).to_string());
    let aborted = state == ToolRunState::Aborted;
    let ended = matches!(state, ToolRunState::Complete | ToolRunState::Finalized).then(|| {
        let native_view = entry.native.borrowed_view(entry.identity, state);
        let ending = panel_step_rows(native_view.as_ref().map(|view| &view.progress.steps), &entry.steps).into_iter().rev().find_map(|(_, step)| {
            let verdict = ToolRunLabel::for_reason(step.reason).is_none().then(|| entry.definition.reason(step.reason)).flatten()?.verdict;
            Some((verdict, tool_run_step_text(&entry.definition, step, locale)))
        });
        let rows = panel_counter_rows(&entry.definition.counters, &run_progress.counters, locale);
        let count = |id: &str| rows.iter().find(|(_, counter, _, _)| *counter == id).map(|(_, _, _, value)| *value);
        tool_run_end_headline(ending.as_ref().map(|(verdict, reason)| (*verdict, reason.as_str())), count("decided").zip(count("total")), locale)
    }).flatten();
    let status = match &ended {
        Some((headline, _)) => headline.clone(),
        None if aborted => tool_run_state_label(state).text(locale).to_string(),
        None => format!("{} · {stage_label} ({stage_number}/{stage_count})", tool_run_state_label(state).text(locale)),
    };
    let now_ms = semio_framework_job::default_now_ms().unwrap_or(0);
    let announce = match entry.announced.as_ref() {
        Some((announced_state, at, announced)) => *announced_state != state || (*announced != status && now_ms.saturating_sub(*at) >= TOOL_RUN_STATUS_ANNOUNCE_INTERVAL_MS),
        None => true,
    };
    if announce {
        entry.announced = Some((state, now_ms, status.clone()));
    }
    let live = if !announce {
        Liveness::Off
    } else if state == ToolRunState::Faulted || run_progress.conflicts > 0 {
        Liveness::Assertive
    } else {
        Liveness::Polite
    };
    let status_node = text(Label(UiText::clipped(&status))).live(live).tone(ended.as_ref().map_or(Tone::Neutral, |(_, verdict)| tool_run_verdict_tone(*verdict))).try_id(format!("{scope}.status")).map_err(|_| error("tool-run-panel.status-id"))?.try_build().map_err(|_| error("tool-run-panel.status"))?;
    let unit = entry.definition.unit.resolve(Terminology::Native, locale).to_string();
    let saving_percent = entry.saving_bytes().map(|(completed, total)| (u128::from(completed) * 100 / u128::from(total)).to_string());
    let counted = tool_run_counted_unit(&unit);
    let value_text = match run_progress.total {
        _ if saving_percent.is_some() => tool_run_format(ToolRunLabel::SavingValueText.text(locale), |name| (name == "pct").then(|| saving_percent.clone().unwrap_or_default())),
        Some(total) => {
            let percent = if total == 0 { 100 } else { run_progress.completed.saturating_mul(100) / total };
            tool_run_format(ToolRunLabel::ProgressValueText.text(locale), |name| match name {
                "stage" => Some(stage_label.clone()),
                "i" => Some(stage_number.to_string()),
                "n" => Some(stage_count.to_string()),
                "completed" => Some(run_progress.completed.to_string()),
                "total" => Some(total.to_string()),
                "unit" => Some(unit.clone()),
                "pct" => Some(percent.to_string()),
                _ => None,
            })
        }
        None => format!("{stage_label} ({stage_number}/{stage_count}) · {counted} {}", run_progress.completed),
    };
    let mut bar = progress(run_progress.completed as f64, Label(UiText::clipped(&value_text)));
    if let Some(total) = run_progress.total {
        bar = bar.total(total as f64);
    }
    let bar = bar.try_id(format!("{scope}.progress")).map_err(|_| error("tool-run-panel.progress-id"))?.try_build().map_err(|_| error("tool-run-panel.progress"))?;
    let unit_leads = saving_percent.is_none();
    let (count_text, unit) = saving_percent.map_or_else(|| (run_progress.completed.to_string(), counted), |percent| (percent, "%".to_owned()));
    let count = text(Label(UiText::clipped(&count_text))).try_id(format!("{scope}.progress-value")).map_err(|_| error("tool-run-panel.progress-value-id"))?.try_build().map_err(|_| error("tool-run-panel.progress-value"))?;
    let unit_node = text(Label(UiText::clipped(&unit))).try_id(format!("{scope}.progress-unit")).map_err(|_| error("tool-run-panel.progress-unit-id"))?.try_build().map_err(|_| error("tool-run-panel.progress-unit"))?;
    let mut count_children = BuiltChildren::default();
    let (first, second) = if unit_leads { (unit_node, count) } else { (count, unit_node) };
    count_children.try_push(first).map_err(|_| error("tool-run-panel.progress-count"))?;
    count_children.try_push(second).map_err(|_| error("tool-run-panel.progress-count"))?;
    let count_group = semio_ui_contract::HasStackLayout::gap(row(), semio_ui_contract::SpaceToken::Xs).try_id(format!("{scope}.progress-count")).map_err(|_| error("tool-run-panel.progress-count-id"))?.try_children(count_children).map_err(|_| error("tool-run-panel.progress-count"))?.try_build().map_err(|_| error("tool-run-panel.progress-count"))?;
    let counter_rows = panel_counter_rows(&entry.definition.counters, &run_progress.counters, locale);
    let (run, generation) = (entry.slot.run, entry.slot.generation);
    let mut buttons = BuiltChildren::default();
    let toggle = if state == ToolRunState::Paused { ToolRunAction::Resume } else { ToolRunAction::Pause };
    let quiet = entry.definition.surface == semio_framework_tool_run::ToolRunSurface::Windows;
    let actions = if state.is_terminal() {
        vec![ToolRunAction::Start, ToolRunAction::Dismiss]
    } else {
        let step = (!quiet).then_some(ToolRunAction::Step);
        let finalize = (!quiet || state == ToolRunState::Complete).then_some(ToolRunAction::Finalize);
        [Some(toggle), step, Some(ToolRunAction::Abort), finalize].into_iter().flatten().collect()
    };
    for action in actions {
        let mut arguments = UiMapBuilder::try_new().ok_or_else(|| error("tool-run-panel.args"))?;
        let pushed = match action {
            ToolRunAction::Start => arguments.push(TOOL_RUN_ARG_TOOL_ID.to_string(), UiValue::Text(UiText::clipped(&entry.tool_id))).is_ok(),
            _ => arguments.push(TOOL_RUN_ARG_RUN_ID.to_string(), UiValue::Text(UiText::clipped(&run.to_string()))).is_ok() && arguments.push(TOOL_RUN_ARG_GENERATION.to_string(), UiValue::Number(f64::from(generation))).is_ok(),
        };
        if !pushed {
            return Err(error("tool-run-panel.args"));
        }
        let action_id = ActionId::try_v1(controller_id, action.id()).ok_or_else(|| error("tool-run-panel.action-id"))?;
        let legal = panel_action_legal(action, state, entry.abort_publishing());
        let mut builder = button(Label(UiText::clipped(action.label().text(locale)))).disabled(!legal);
        builder = builder.try_id(format!("{scope}.{}", action.id())).map_err(|_| error("tool-run-panel.button-id"))?;
        builder = builder.try_shortcut(action.chord()).map_err(|_| error("tool-run-panel.button-shortcut"))?;
        if action == ToolRunAction::Finalize && !legal {
            builder = builder.try_describe(ToolRunLabel::FinalizeDisabled.text(locale)).map_err(|_| error("tool-run-panel.finalize-description"))?;
        }
        let node = builder.try_on_with(Trigger::Activate, action_id, UiValue::Map(arguments.finish())).map_err(|_| error("tool-run-panel.button-binding"))?.try_build().map_err(|_| error("tool-run-panel.button"))?;
        buttons.try_push(node).map_err(|_| error("tool-run-panel.buttons"))?;
    }
    let toolbar = row().wrap(true).try_id(format!("{scope}.actions")).map_err(|_| error("tool-run-panel.actions-id"))?.try_children(buttons).map_err(|_| error("tool-run-panel.actions"))?.try_build().map_err(|_| error("tool-run-panel.actions-build"))?;
    let mut step_rows = BuiltChildren::default();
    let native_view = entry.native.borrowed_view(entry.identity, entry.slot.state);
    let newest_steps = panel_step_rows(native_view.as_ref().map(|view| &view.progress.steps), &entry.steps);
    for (source, step) in newest_steps.into_iter().rev().take(TOOL_RUN_PANEL_STEP_ROWS) {
        let row = text(Label(UiText::clipped(&tool_run_step_text(&entry.definition, step, locale))))
            .tone(tool_run_step_tone(step.kind))
            .try_id(panel_step_key(&scope, generation, source, step.sequence))
            .map_err(|_| error("tool-run-panel.step-id"))?
            .try_build()
            .map_err(|_| error("tool-run-panel.step"))?;
        step_rows.try_push(row).map_err(|_| error("tool-run-panel.steps"))?;
    }
    let steps = column()
        .live(Liveness::Off)
        .try_label(if locale == Locale::De { "Schritte" } else { "Steps" })
        .map_err(|_| error("tool-run-panel.steps-label"))?
        .try_id(format!("{scope}.steps"))
        .map_err(|_| error("tool-run-panel.steps-id"))?
        .try_children(step_rows)
        .map_err(|_| error("tool-run-panel.steps-children"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.steps-build"))?;
    let mut trace_rows = BuiltChildren::default();
    for key in entry.recent_trace.iter().rev() {
        let Some(record) = entry.trace.record(*key).or_else(|| entry.kept_trace.iter().find(|(kept, _)| kept == key).map(|(_, record)| record)) else { continue };
        let reason = ToolRunStep { sequence: 0, kind: ToolRunStepKind::Info, stage: run_progress.stage, reason: record.reason, subject: Some(*key), repeat: 1, args: Vec::new() };
        let item = tree_item(Label(UiText::clipped(&tool_run_step_text(&entry.definition, &reason, locale))))
            .tone(tool_run_verdict_tone(record.verdict))
            .try_id(format!("{scope}.trace.{key}"))
            .map_err(|_| error("tool-run-panel.trace-id"))?
            .try_build()
            .map_err(|_| error("tool-run-panel.trace-item"))?;
        trace_rows.try_push(item).map_err(|_| error("tool-run-panel.trace-rows"))?;
    }
    let traced = !trace_rows.is_empty();
    let attempts = if locale == Locale::De { "Versuche" } else { "Attempts" };
    let section = tree_section(Label(UiText::clipped(attempts)))
        .default_open(true)
        .try_id(format!("{scope}.attempts"))
        .map_err(|_| error("tool-run-panel.attempts-id"))?
        .try_children(trace_rows)
        .map_err(|_| error("tool-run-panel.attempts"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.attempts-build"))?;
    let mut sections = BuiltChildren::default();
    sections.try_push(section).map_err(|_| error("tool-run-panel.trace"))?;
    let trace = tree()
        .try_label(attempts)
        .map_err(|_| error("tool-run-panel.trace-label"))?
        .try_id(format!("{scope}.trace"))
        .map_err(|_| error("tool-run-panel.trace-id"))?
        .try_children(sections)
        .map_err(|_| error("tool-run-panel.trace"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.trace-build"))?;
    let mut children = BuiltChildren::default();
    if quiet {
        let lines: Vec<String> = panel_step_rows(native_view.as_ref().map(|view| &view.progress.steps), &entry.steps).into_iter().rev().take(TOOL_RUN_PANEL_STEP_ROWS).map(|(_, step)| tool_run_step_text(&entry.definition, step, locale)).collect();
        let details = (!aborted).then(|| tool_run_panel_details(&scope, locale, &counter_rows, &lines)).transpose()?;
        for child in [Some(status_node), (!aborted).then_some(bar), Some(toolbar), details].into_iter().flatten() {
            children.try_push(child).map_err(|_| error("tool-run-panel.children"))?;
        }
        return column()
            .try_label(label)
            .map_err(|_| error("tool-run-panel.label"))?
            .try_id(scope)
            .map_err(|_| error("tool-run-panel.id"))?
            .try_children(children)
            .map_err(|_| error("tool-run-panel.children"))?
            .try_build()
            .map_err(|_| error("tool-run-panel.build"));
    }
    for child in [Some(status_node), (!aborted).then_some(bar), (!aborted).then_some(count_group)].into_iter().flatten() {
        children.try_push(child).map_err(|_| error("tool-run-panel.children"))?;
    }
    if let Some(resolved) = panel_resolved_text(&counter_rows).filter(|_| !aborted) {
        let node = text(Label(UiText::clipped(&resolved))).try_id(format!("{scope}.resolved")).map_err(|_| error("tool-run-panel.resolved-id"))?.try_build().map_err(|_| error("tool-run-panel.resolved"))?;
        children.try_push(node).map_err(|_| error("tool-run-panel.children"))?;
    }
    let mut counters = BuiltChildren::default();
    for (index, _, label, value) in counter_rows {
        let value = format!("{label}: {value}");
        let node = text(Label(UiText::clipped(&value))).try_id(format!("{scope}.counter.{index}")).map_err(|_| error("tool-run-panel.counter-id"))?.try_build().map_err(|_| error("tool-run-panel.counter"))?;
        counters.try_push(node).map_err(|_| error("tool-run-panel.counters"))?;
    }
    let counters = column().try_id(format!("{scope}.counters")).map_err(|_| error("tool-run-panel.counters-id"))?.try_children(counters).map_err(|_| error("tool-run-panel.counters"))?.try_build().map_err(|_| error("tool-run-panel.counters"))?;
    for child in [(!aborted).then_some(counters), Some(toolbar), (!aborted).then_some(steps), (traced && !aborted).then_some(trace)].into_iter().flatten() {
        children.try_push(child).map_err(|_| error("tool-run-panel.children"))?;
    }
    column()
        .try_label(label)
        .map_err(|_| error("tool-run-panel.label"))?
        .try_id(scope)
        .map_err(|_| error("tool-run-panel.id"))?
        .try_children(children)
        .map_err(|_| error("tool-run-panel.children"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.build"))
}
//#endregion 🔖️Panel

#[cfg(test)]
#[path = "🧪️tests/🔬️step-keys/🦀️.rs"]
mod step_key_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️counter-display/🦀️.rs"]
mod counter_display_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️abort-boundary/🦀️.rs"]
mod abort_boundary_tests;
