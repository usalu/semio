//! 🎯️ Refresh scopes of the BIM editor, derived from what a command really changed: the document, the app config (tool preferences, shown by the measures and engagements only), a window's config, a window's transient (preview, typed input), or the host's active utility.
//! Selection and hover changes travel as interaction effects and are scoped by [`interaction_scope`]. The language-neutral table of command classes is the editor's `🧪️tests/🎯️refresh-scope`.

use crate::editor::bim::BimCommand;
use semio_framework::kernel::UiDirtyScope;
use semio_framework::InteractionVerb;
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_LIBRARY_DOMAIN;
use semio_plugin::{Effect, Emit};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family;
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library as library_panel;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner as outliner_panel;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::BimWindowTransient;
use semio_s_artifact_bim_model_gestures::editor::bim::panels::{classification, families, properties};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, schedule, section, sheet, world};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;

/// 🪟️ The bodies a window kind renders.
fn bodies_of(window_kind: &str) -> Option<&'static [&'static str]> {
    Some(match window_kind {
        plan::WINDOW_KIND_ID => &[plan::BODY_KEY],
        world::WINDOW_KIND_ID => &[world::BODY_KEY],
        section::WINDOW_KIND_ID => &[section::BODY_KEY],
        sheet::WINDOW_KIND_ID => &[sheet::BODY_KEY],
        schedule::WINDOW_KIND_ID => &[schedule::BODY_KEY],
        family::WINDOW_KIND_ID => &[family::BODY_KEY, family::VIEW_BODY_KEY],
        _ => return None,
    })
}

fn all_window_bodies() -> Vec<String> {
    [plan::BODY_KEY, world::BODY_KEY, section::BODY_KEY, sheet::BODY_KEY, schedule::BODY_KEY, family::BODY_KEY, family::VIEW_BODY_KEY].map(String::from).to_vec()
}

/// 🖊️ The window bodies an armed tool is drawn in: the schedule and family windows read no tool.
fn tool_window_bodies() -> Vec<String> {
    [plan::BODY_KEY, world::BODY_KEY, section::BODY_KEY, sheet::BODY_KEY].map(String::from).to_vec()
}

/// 🧮️ What finished background checks can change: the schedules, the panels that list findings or derived values, and the status line. Every other body asks for what it shows while it renders.
pub fn checked() -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: vec![schedule::BODY_KEY.to_string()],
        panel_bodies: [outliner_panel::BODY_KEY, diagnostics::BODY_KEY, coordination::CLASHES_KEY, coordination::RULES_KEY, properties::BODY_KEY, families::BODY_KEY].map(String::from).to_vec(),
        utilities: false,
        tools: false,
        engagements: true,
        measures: false,
        labels: false,
    }
}

/// 🧮️ The sections a change dirties, collected before they become a [`UiDirtyScope`].
#[derive(Default)]
struct Dirty {
    window_bodies: Vec<String>,
    utilities: bool,
    tools: bool,
    engagements: bool,
    measures: bool,
}

impl Dirty {
    fn windows(&mut self, bodies: impl IntoIterator<Item = String>) {
        for body in bodies {
            if !self.window_bodies.contains(&body) {
                self.window_bodies.push(body);
            }
        }
    }

    fn window_kind(&mut self, window_kind: &str) -> Option<()> {
        self.windows(bodies_of(window_kind)?.iter().map(|body| (*body).to_string()));
        Some(())
    }

    fn scope(self) -> UiDirtyScope {
        let Self { window_bodies, utilities, tools, engagements, measures } = self;
        if window_bodies.is_empty() && !utilities && !tools && !engagements && !measures {
            return UiDirtyScope::None;
        }
        UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities, tools, engagements, measures, labels: false }
    }
}

fn changes_document(emit: &Emit<ModelMutation, BimConfigMutation>) -> bool {
    !emit.artifact_mutations.is_empty()
        || emit.artifact_mutation_pages.is_some()
        || emit.transaction.is_some()
        || !emit.draft_mutations.is_empty()
        || !emit.child_emits.is_empty()
        || !emit.owned_child_emits.is_empty()
        || !emit.child_preparations.is_empty()
        || !emit.interaction_writes.is_empty()
        || !emit.ephemeral_writes.is_empty()
        || !emit.extension_invocations.is_empty()
        || !emit.events.is_empty()
        || !emit.tasks.is_empty()
}

/// 🚦️ The host's sections a command dirties; `None` when only a full refresh is safe.
fn dirty(command: &BimCommand, window_kind: &str, before: &BimWindowTransient, after: Option<&BimWindowTransient>, emit: &Emit<ModelMutation, BimConfigMutation>) -> Option<Dirty> {
    if changes_document(emit) {
        return None;
    }
    let mut dirty = Dirty::default();
    if !emit.config_mutations.is_empty() {
        (dirty.engagements, dirty.measures) = (true, true);
    }
    for effect in &emit.effects {
        match effect {
            Effect::SetActiveUtility { .. } => {
                dirty.windows(tool_window_bodies());
                (dirty.utilities, dirty.tools, dirty.engagements, dirty.measures) = (true, true, true, true);
            }
            Effect::ReplayShellCommand { action_id, .. } if action_id == semio_framework::INTERACTION_SELECT_ACTION_ID => {}
            Effect::DownloadMediaExport { .. } | Effect::OpenWindow { .. } | Effect::Notify { .. } => {}
            _ => return None,
        }
    }
    if matches!(command, BimCommand::ToggleSnap(_)) {
        dirty.window_kind(window_kind)?;
        (dirty.engagements, dirty.measures) = (true, true);
    }
    for mutation in &emit.window_config_mutations {
        dirty.window_kind(mutation.window_kind_id)?;
        if !matches!(command, BimCommand::SetCamera(_)) {
            (dirty.engagements, dirty.measures) = (true, true);
        }
    }
    if let Some(after) = after {
        if after.preview != before.preview || after.outline_anchor != before.outline_anchor || after.outline_offset != before.outline_offset {
            dirty.window_kind(window_kind)?;
        }
        let status = |transient: &BimWindowTransient| BimWindowTransient { preview: Default::default(), pointer_generation: 0, step_generation: 0, entry_generation: 0, outline_anchor: Default::default(), outline_offset: 0, outline_generation: 0, ..transient.clone() };
        dirty.engagements |= status(after) != status(before);
    }
    Some(dirty)
}

/// 📚️ Whether `emit` only adds materials, element types or families: rows nothing refers to yet, so no plan, world, section or sheet draws differently.
fn only_adds_to_the_library(emit: &Emit<ModelMutation, BimConfigMutation>) -> bool {
    use ModelMutation as Op;
    !emit.artifact_mutations.is_empty()
        && emit.window_config_mutations.is_empty()
        && emit.artifact_mutations.iter().all(|mutation| {
            matches!(
                mutation,
                Op::CreateMaterial(_) | Op::CreateWallType(_) | Op::CreateSlabType(_) | Op::CreateRoofType(_) | Op::CreateColumnType(_) | Op::CreateBeamType(_) | Op::CreateWindowType(_) | Op::CreateDoorType(_) | Op::CreateCurtainWallType(_) | Op::CreateCeilingType(_) | Op::CreateFamily(_)
            )
        })
}

/// 📖️ What a new library row can change: the schedule and family windows, every panel, the tool options and the status line.
fn library_grown() -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: [schedule::BODY_KEY, family::BODY_KEY, family::VIEW_BODY_KEY].map(String::from).to_vec(),
        panel_bodies: [outliner_panel::BODY_KEY, properties::BODY_KEY, library_panel::BODY_KEY, families::BODY_KEY, classification::BODY_KEY, diagnostics::BODY_KEY, options::BODY_KEY, coordination::CLASHES_KEY, coordination::RULES_KEY, coordination::ISSUES_KEY].map(String::from).to_vec(),
        utilities: false,
        tools: true,
        engagements: true,
        measures: true,
        labels: false,
    }
}

/// 🎯️ `emit` with the narrowest scope its changes allow. `window_kind` is the addressed window's, `before` its transient and `after` the replacement the command wrote, if any.
pub fn scoped(command: &BimCommand, window_kind: &str, before: &BimWindowTransient, after: Option<&BimWindowTransient>, mut emit: Emit<ModelMutation, BimConfigMutation>) -> Emit<ModelMutation, BimConfigMutation> {
    let entered = after.is_some_and(|after| after.entered_group != before.entered_group);
    emit.ui_scope = match command {
        BimCommand::AnalyseModel(_) => checked(),
        _ if only_adds_to_the_library(&emit) => library_grown(),
        _ => dirty(command, window_kind, before, after, &emit).filter(|_| !entered).map_or(UiDirtyScope::Full, Dirty::scope),
    };
    emit
}

/// 📥️ A download changes nothing the guest renders.
pub fn download(effect: Effect) -> Emit<ModelMutation, BimConfigMutation> {
    Emit { ui_scope: UiDirtyScope::None, ..Emit::effect(effect) }
}

/// 🕹️ A changed selection redraws the panels that show or mark it, the engagement count, the measures and the highlight of the family windows for a library selection, of every window otherwise; hover and mode verbs keep the framework's scope.
pub fn interaction_scope(verb: InteractionVerb, domains: &[&str]) -> Option<UiDirtyScope> {
    let library = !domains.is_empty() && domains.iter().all(|domain| *domain == BIM_LIBRARY_DOMAIN);
    matches!(verb, InteractionVerb::Select | InteractionVerb::ClearSelection | InteractionVerb::SelectAll).then(|| UiDirtyScope::Partial {
        window_bodies: if library { [family::BODY_KEY, family::VIEW_BODY_KEY].map(String::from).to_vec() } else { all_window_bodies() },
        panel_bodies: [outliner_panel::BODY_KEY, properties::BODY_KEY, library_panel::BODY_KEY, families::BODY_KEY, classification::BODY_KEY].map(String::from).to_vec(),
        utilities: false,
        tools: false,
        engagements: true,
        measures: true,
        labels: false,
    })
}
