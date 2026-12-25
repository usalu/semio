//! 🧱️ Forms play app — the blueprint window: the drag/drop playbook builder authoring the form.

use crate::forms_config::FormsConfig;
use crate::FormsSnapshot;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

#[path = "🫧️transient/🦀️.rs"]
pub mod transient;

//#region 🔖️Constants
pub const FORMS_PLAY_WINDOW_BLUEPRINT: &str = "forms-blueprint";
pub const FORMS_PLAY_BODY_BLUEPRINT: &str = "forms.play.blueprint";
const FORMS_PLAY_SURFACE_BLUEPRINT: &str = "forms.play.blueprint";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: FORMS_PLAY_WINDOW_BLUEPRINT.into(),
        label: LocalizedLabel::native("Design", "Entwurf"),
        body_key: FORMS_PLAY_BODY_BLUEPRINT.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "clipboard-list".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
const PREVIEW_OPTIONS: usize = 6;
const COMMANDS: [&str; 8] = ["renameBlock", "renameStep", "removeBlocks", "moveBlocks", "duplicateBlocks", "duplicateStep", "addBlockAt", "clipboard"];

/// 🖼️ What a question card draws for its answer control.
fn preview(question: &crate::FormQuestion) -> semio_plugin::BlockListPreview {
    let control = match question.kind.as_str() {
        "longText" | "note" => "paragraph", "number" | "vector" => "number", "single" if question.appearance.as_deref().unwrap_or("menu") == "menu" => "menu",
        "single" => "choice", "multi" | "ranking" => "choices", "boolean" => "toggle", "slider" => "slider", "date" | "dateTime" => "date", "time" => "time",
        "color" => "color", "file" => "file", "rating" | "scale" => "scale", "image" => "media", "signature" => "signature", "matrix" => "grid", _ => "line",
    };
    let options: Vec<String> = question.options.iter().flatten().take(PREVIEW_OPTIONS).map(|option| option.label.clone()).collect();
    semio_plugin::BlockListPreview { control: control.into(), options: (!options.is_empty()).then_some(options), placeholder: question.placeholder.clone().filter(|placeholder| !placeholder.is_empty()) }
}

/// 🕹️ Projects the framework-owned selection and the requested rows into the block list; only those rows are built.
pub fn render(spec: &FormsSnapshot, config: &FormsConfig, view: &semio_plugin::ViewModel, selected: &[String], window: &transient::FormsBuilderWindowTransient) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    render_with_peers(spec, config, view, selected, window, &semio_plugin::app::PeerPresenceRoot::EMPTY)
}

/// 👥️ [`render`] with a badge on every question another person has selected.
pub fn render_with_peers(spec: &FormsSnapshot, config: &FormsConfig, view: &semio_plugin::ViewModel, selected: &[String], window: &transient::FormsBuilderWindowTransient, peers: &semio_plugin::app::PeerPresenceRoot) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let watched = crate::answering::selected_by(peers.iter(), crate::editor::forms::support::FORMS_INTERACTION_FIELDS);
    let labels = crate::editor::forms::terminology::forms_play_labels(view);
    let contributions = crate::editor::forms::contributions::parse_contributions(config);
    let palette = crate::editor::forms::contributions::grouped_catalogue(&contributions, view).into_iter()
        .flat_map(|(_, group, members)| members.into_iter().map(move |(kind, label, icon)| semio_plugin::BlockListPaletteEntry { block_kind: kind, label, icon_id: icon.as_str().to_owned(), group: Some(group.clone()) })).collect();
    let chosen: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
    let counts: Vec<usize> = spec.definition.steps.iter().map(|step| step.blocks.len()).collect();
    let (first, count) = window.range();
    let slices = semio_plugin::block_list_window_slices(&counts, first, count);
    let mut selected_ids = Vec::new();
    let mut selected_count = 0u32;
    let mut steps = Vec::with_capacity(counts.len());
    for (step, (offset, length)) in spec.definition.steps.iter().zip(slices) {
        let step_id = crate::schema::forms_play_step_tree_id(&step.id);
        if chosen.contains(step_id.as_str()) { selected_ids.push(step_id.clone()); }
        if !chosen.is_empty() { selected_count += step.blocks.iter().filter(|question| chosen.contains(question.id.as_str())).count() as u32; }
        let blocks = step.blocks.iter().skip(offset).take(length).map(|question| {
            if chosen.contains(question.id.as_str()) { selected_ids.push(question.id.clone()); }
            semio_plugin::BlockListBlock {
                id: question.id.clone(), label: question.label.clone(), kind: question.kind.clone(), description: question.description.clone(),
                required: (question.required == Some(true)).then_some(true),
                badges: Some(question.condition.is_some().then(|| semio_plugin::BlockListBadge { id: "condition".into(), label: labels.badge_conditional.as_str().to_owned(), icon_id: None }).into_iter()
                    .chain(watched.get(question.id.as_str()).into_iter().flatten().map(|(actor, name)| semio_plugin::BlockListBadge { id: format!("peer:{actor}"), label: (*name).to_owned(), icon_id: Some("user".into()) }))
                    .collect::<Vec<_>>()).filter(|badges| !badges.is_empty()),
                preview: Some(preview(question)),
                target: Some(semio_plugin::BlockListSelectionTarget { granularity: crate::editor::forms::support::FORMS_INTERACTION_GRANULARITY_FIELD.into(), id: question.id.clone() }),
            }
        }).collect();
        steps.push(semio_plugin::BlockListStep {
            id: step.id.clone(), title: step.title.clone(), description: step.description.clone(), block_offset: Some(offset as u32), block_count: Some(step.blocks.len() as u32),
            target: Some(semio_plugin::BlockListSelectionTarget { granularity: crate::editor::forms::support::FORMS_INTERACTION_GRANULARITY_SECTION.into(), id: step_id }),
            blocks,
        });
    }
    let scene = semio_plugin::BlockListScene {
        steps, palette,
        selected_id: selected.first().map(|id| id.as_str().into()),
        dragging_id: None,
        selected_ids: (!selected_ids.is_empty()).then_some(selected_ids),
        commands: Some(COMMANDS.iter().map(|command| (*command).to_owned()).collect()),
        row_extent: None,
        selected_count: (selected_count > 0).then_some(selected_count),
        domain_id: Some(crate::editor::forms::support::FORMS_INTERACTION_FIELDS.into()),
    };
    semio_plugin::scene_surface(FORMS_PLAY_SURFACE_BLUEPRINT, semio_ui_contract::SurfaceKind::BlockList, &scene, semio_plugin::surface_name(view.locale, "Form builder", "Formularbaukasten"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
