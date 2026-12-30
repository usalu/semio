//! 📋️ Bounded native table for finite-order specular results.

use semio_acoustic_simulation::specular::SpecularAnalysis;
use semio_plugin::app::{TableView, TableWindowKit, WindowKit};
use semio_plugin::{BuiltNode, Locale, LocalizedLabel, UiAssemblyResult, WindowKindDefinition};

use semio_framework_tool_run::{
    JobKindId, ToolRunDefinition, ToolRunRebasePolicy, ToolRunReceivingLimits,
    ToolRunReconfigurePolicy, ToolRunStageDefinition, ToolRunState, ToolRunTraceKind,
};
use semio_framework_tool_run::payload_stream::ToolRunPayloadView;
use semio_plugin::{ui_assembly_error, ToolDefinition};
use semio_ui_contract::{column, text, BuiltChildren, Label, UiText};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::{ActionFactory, Trigger, UiMapBuilder, UiValue};
use semio_ui_contract as ui;

pub(super) const TOOL_ID: &str = "acoustic.specular";
pub(super) const MAX_ORDER: u32 = 40;

/// 🧭️ Declares the read-only run for the framework's progress and run controls.
pub(super) fn tool_definition() -> ToolDefinition {
    ToolDefinition {
        id: TOOL_ID.into(),
        label: LocalizedLabel::native("Specular analysis", "Spiegelnde Analyse"),
        icon_id: "activity".into(),
        keys: None,
        run: Some(ToolRunDefinition {
            receiving: ToolRunReceivingLimits::REPORTS,
            mutating: false,
            rebase: ToolRunRebasePolicy::Restart,
            reconfigure: ToolRunReconfigurePolicy::Restart,
            unit: LocalizedLabel::native("paths", "Schallwege"),
            stages: vec![ToolRunStageDefinition {
                id: "analyze".into(),
                label: LocalizedLabel::native("Calculating reflections", "Reflexionen berechnen"),
            }],
            counters: Vec::new(),
            reasons: Vec::new(),
            trace: ToolRunTraceKind::None,
            run_job: JobKindId::new(TOOL_ID),
            revalidate_job: None,
            settings: semio_framework_tool_run::ToolRunSettingsReads { config: Vec::new(), window_config: std::collections::BTreeMap::from([(KEY.to_string(), vec!["/selection".to_string()])]) },
            windows: vec![KEY.into()],
            member: None,
        }),
    }
}

pub(super) const KEY:&str = "acoustic.room.specular";

/// 🪟️ Defines a distinct table window for the specular model.
pub(super) fn definition() -> WindowKindDefinition {
    WindowKindDefinition { id:KEY.into(), body_key:KEY.into(), label:LocalizedLabel::native("Specular analysis", "Spiegelnde Reflexionen"), ..TableWindowKit::window_kind() }
}

/// 🧭️ Reads a complete matching run record without flattening its payload pages.
fn read_result(payload: ToolRunPayloadView<'_>) -> Option<SpecularAnalysis> {
    if !payload.complete() || payload.total_bytes()!=super::specular_result::RESULT_BYTES { return None; }
    let mut bytes=[0_u8;super::specular_result::RESULT_BYTES];
    let full=super::specular_result::RESULT_BYTES/64;
    for i in 0..full { bytes[i*64..(i+1)*64].copy_from_slice(&payload.read_fixed::<64>(i*64)?); }
    bytes[full*64..].copy_from_slice(&payload.read_fixed::<{super::specular_result::RESULT_BYTES%64}>(full*64)?);
    super::specular_result::decode(&bytes).ok()
}

/// 📊️ Formats a bounded completed result without running acoustic analysis.
fn render(result: &SpecularAnalysis, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let rows = super::specular_result::table_rows(result, semio_plugin::surface_name(locale, "Broadband", "Breitband"), matches!(locale, Locale::De));
    TableWindowKit::render(&TableView {
        columns:vec![semio_plugin::surface_name(locale,"Frequency (Hz)","Frequenz (Hz)").into(), "C50 (dB)".into(), "C80 (dB)".into(), "D50 (%)".into(), "DRR (dB)".into(), "Ts (ms)".into()], rows,
    },locale)
}

fn first_id<'a>(scene: &'a semio_framework_value::DslValue, collection: &str) -> Option<&'a str> {
    scene.get(collection)?.as_array()?.first()?.get("id")?.as_str()
}

fn status_node(message: &str) -> UiAssemblyResult<BuiltNode> { status_node_with_id("acoustic.specular.status", message) }

fn status_node_with_id(id: &str, message: &str) -> UiAssemblyResult<BuiltNode> {
    text(Label(UiText::clipped(message)))
        .try_id(id).map_err(|_| ui_assembly_error("acoustic.specular.status-id"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.specular.status"))
}

fn run_status(state: ToolRunState, locale: Locale) -> &'static str {
    let (english, german) = match state {
        ToolRunState::Starting | ToolRunState::Running => ("Calculating reflection paths.", "Reflexionswege werden berechnet."),
        ToolRunState::Paused => ("Reflection analysis is paused.", "Die Reflexionsanalyse ist pausiert."),
        ToolRunState::Aborting => ("Cancelling reflection analysis.", "Die Reflexionsanalyse wird abgebrochen."),
        ToolRunState::Aborted => ("Reflection analysis was cancelled.", "Die Reflexionsanalyse wurde abgebrochen."),
        ToolRunState::Faulted => ("Reflection analysis failed. Start it again to retry.", "Die Reflexionsanalyse ist fehlgeschlagen. Starten Sie sie erneut."),
        ToolRunState::Complete | ToolRunState::Finalizing => ("Receiving the completed reflection result.", "Das vollständige Reflexionsergebnis wird geladen."),
        ToolRunState::Finalized => ("The reflection result is unavailable. Start the analysis again.", "Das Reflexionsergebnis ist nicht verfügbar. Starten Sie die Analyse erneut."),
    };
    semio_plugin::surface_name(locale, english, german)
}

/// 📄️ Displays one revision-bound run for the room's first source and listener.
fn render_result(doc: &semio_plugin::ArtifactView<'_, super::AcousticSnapshot>, selection: &super::specular_config::SpecularSelection, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let Some(run) = doc.original_tool_run().filter(|run| run.tool_id == TOOL_ID) else {
        return status_node(semio_plugin::surface_name(locale,
            "Start specular analysis for this selection.",
            "Starten Sie die Reflexionsanalyse für diese Auswahl.",
        ));
    };
    if !doc.render_operation().is_some_and(|operation| operation.canonical_base_revision == run.identity.base_revision) {
        return status_node(semio_plugin::surface_name(locale,
            "The room has changed. Start the analysis again for this revision.",
            "Der Raum wurde geändert. Starten Sie die Analyse für diese Version erneut.",
        ));
    }
    if matches!(run.state, ToolRunState::Aborting | ToolRunState::Aborted | ToolRunState::Faulted) {
        return status_node(run_status(run.state, locale));
    }
    let scene = &doc.snapshot.scene;
    let result = run.payload.and_then(read_result).filter(|result| {
        (if selection.source_id.is_empty() { first_id(scene, "sources") } else { Some(selection.source_id.as_str()) }) == Some(result.source_id.as_str())
            && (if selection.receiver_id.is_empty() { first_id(scene, "receivers") } else { Some(selection.receiver_id.as_str()) }) == Some(result.receiver_id.as_str())
            && result.max_order == selection.max_order
    });
    let Some(result) = result else { return status_node(run_status(run.state, locale)); };
    let scope = match locale {
        Locale::En => format!("{} → {} · reflection order {} · {} candidate paths", result.source_id, result.receiver_id, result.max_order, result.path_count),
        Locale::De => format!("{} → {} · Reflexionsordnung {} · {} mögliche Schallwege", result.source_id, result.receiver_id, result.max_order, result.path_count),
    };
    let mut children = BuiltChildren::default();
    children.try_push(status_node(&scope)?).map_err(|_| ui_assembly_error("acoustic.specular.scope"))?;
    children.try_push(render(&result, locale)?).map_err(|_| ui_assembly_error("acoustic.specular.table"))?;
    column()
        .try_id(KEY).map_err(|_| ui_assembly_error("acoustic.specular.id"))?
        .try_children(children).map_err(|_| ui_assembly_error("acoustic.specular.children"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.specular.build"))
}


fn field_action(field: &str) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("acoustic.specular.args"))?;
    args.push("field".into(), UiValue::Text(UiText::clipped(field))).map_err(|_| ui_assembly_error("acoustic.specular.args"))?;
    let (action, args) = ActionFactory::new("s.acoustic.room@1/*#editor").action(super::SET_SPECULAR, Some(UiValue::Map(args.finish())))?;
    Ok((action, args.ok_or_else(|| ui_assembly_error("acoustic.specular.args"))?))
}

fn choice(scene: &semio_framework_value::DslValue, collection: &str, field: &str, value: &str, label: &str, first: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = field_action(field)?;
    let value = UiText::try_from_str(value).ok_or_else(|| ui_assembly_error("acoustic.specular.choice-value"))?;
    let mut select = ui::select(value).try_id(format!("acoustic.specular.{field}")).map_err(|_| ui_assembly_error("acoustic.specular.choice-id"))?;
    select = select.try_item(UiText::clipped(""), Label(UiText::clipped(first))).map_err(|_| ui_assembly_error("acoustic.specular.choice"))?;
    if let Some(points) = scene.get(collection).and_then(|value| value.as_array()) {
        for point in points {
            if let Some(id) = point.get("id").and_then(|value| value.as_str()) {
                let key = UiText::try_from_str(id).ok_or_else(|| ui_assembly_error("acoustic.specular.choice-value"))?;
                select = select.try_item(key, Label(UiText::clipped(id))).map_err(|_| ui_assembly_error("acoustic.specular.choice"))?;
            }
        }
    }
    let mut node = select.try_on_with(Trigger::Change, action, args).map_err(|_| ui_assembly_error("acoustic.specular.choice-action"))?.try_build().map_err(|_| ui_assembly_error("acoustic.specular.choice"))?;
    node.accessibility.label = Some(Label(UiText::clipped(label)));
    Ok(node)
}

pub(super) fn render_current(doc: &semio_plugin::ArtifactView<'_, super::AcousticSnapshot>, cfg: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>, view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let selection = super::specular_config::current(cfg).selection;
    let locale = view.locale;
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let mut children = BuiltChildren::default();
    for node in [
        choice(&doc.snapshot.scene, "sources", "sourceId", &selection.source_id, say("Source", "Quelle"), say("First source", "Erste Quelle"))?,
        choice(&doc.snapshot.scene, "receivers", "receiverId", &selection.receiver_id, say("Listener", "Hörposition"), say("First listener", "Erste Hörposition"))?,
    ] { children.try_push(node).map_err(|_| ui_assembly_error("acoustic.specular.controls"))?; }
    let (action, args) = field_action("maxOrder")?;
    let mut order = ui::input(InputKind::Number).value(UiText::clipped(&selection.max_order.to_string())).min(2.0).max(40.0).step(1.0)
        .try_id("acoustic.specular.max-order").map_err(|_| ui_assembly_error("acoustic.specular.order-id"))?
        .try_on_with(Trigger::Change, action, args).map_err(|_| ui_assembly_error("acoustic.specular.order-action"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.specular.order"))?;
    order.accessibility.label = Some(Label(UiText::clipped(say("Maximum reflection order", "Maximale Reflexionsordnung"))));
    children.try_push(order).map_err(|_| ui_assembly_error("acoustic.specular.controls"))?;
    let window = super::specular_config::target(view).ok();
    let pair = super::super::wire::project_specular_selected_pair(&doc.snapshot.scene, &selection.source_id, &selection.receiver_id);
    let unavailable = pair.is_err();
    let valid = selection.valid() && pair.is_ok_and(|pair| semio_acoustic_simulation::specular::validate_pair(&pair.room, pair.source_position, pair.receiver_position).is_ok());
    if let Some(window) = window {
        let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("acoustic.specular.start-args"))?;
        args.push("toolId".into(), UiValue::Text(UiText::clipped(TOOL_ID))).map_err(|_| ui_assembly_error("acoustic.specular.start-args"))?;
        args.push("windowId".into(), UiValue::Text(UiText::try_from_str(window).ok_or_else(|| ui_assembly_error("acoustic.specular.window-id"))?)).map_err(|_| ui_assembly_error("acoustic.specular.start-args"))?;
        let (action, args) = ActionFactory::new("s.acoustic.room@1/*#editor").action("toolRunStart", Some(UiValue::Map(args.finish())))?;
        let start = ui::button(Label(UiText::clipped(say("Start analysis", "Analyse starten")))).disabled(!valid)
            .try_id("acoustic.specular.start").map_err(|_| ui_assembly_error("acoustic.specular.start-id"))?
            .try_on_with(Trigger::Activate, action, args.ok_or_else(|| ui_assembly_error("acoustic.specular.start-args"))?).map_err(|_| ui_assembly_error("acoustic.specular.start-action"))?
            .try_build().map_err(|_| ui_assembly_error("acoustic.specular.start"))?;
        children.try_push(start).map_err(|_| ui_assembly_error("acoustic.specular.controls"))?;
    }
    if !valid {
        let message = if unavailable { say("The selected source or listener is unavailable.", "Die ausgewählte Quelle oder Hörposition ist nicht verfügbar.") } else { say("Choose distinct source and listener positions inside the room.", "Wählen Sie unterschiedliche Positionen im Rauminneren für Quelle und Hörposition.") };
        children.try_push(status_node_with_id("acoustic.specular.selection-status", message)?).map_err(|_| ui_assembly_error("acoustic.specular.controls"))?;
    }
    children.try_push(render_result(doc, &selection, locale)?).map_err(|_| ui_assembly_error("acoustic.specular.controls"))?;
    column().try_id("acoustic.specular.window").map_err(|_| ui_assembly_error("acoustic.specular.window-id"))?
        .try_children(children).map_err(|_| ui_assembly_error("acoustic.specular.controls"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.specular.window"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_result_states_have_localized_native_feedback() {
        for state in ToolRunState::ALL {
            let english = run_status(state, Locale::En);
            let german = run_status(state, Locale::De);
            assert_ne!(english, german);
            assert!(status_node(english).is_ok());
            assert!(status_node(german).is_ok());
        }
    }

    #[test]
    fn native_specular_surface_binds_run_and_results() {
        let tool = tool_definition();
        let run = tool.run.expect("specular run definition");
        assert_eq!(tool.id, TOOL_ID);
        assert!(!run.mutating);
        assert!(run.validate().is_ok());
        assert_eq!(run.windows, [definition().id]);
        assert_eq!(run.stages[0].id, "analyze");
        assert_eq!(run.settings.window_config.get(KEY).unwrap(), &["/selection".to_string()]);
        assert_eq!(run.reconfigure, ToolRunReconfigurePolicy::Restart);
    }
}
