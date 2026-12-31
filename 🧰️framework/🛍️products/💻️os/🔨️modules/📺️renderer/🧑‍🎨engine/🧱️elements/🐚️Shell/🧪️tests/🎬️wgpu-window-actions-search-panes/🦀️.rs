//! 🎬️ LAW: the per-window Actions pane and the per-window Search pane are REAL retained bodies on
//! this renderer, carrying React's own control ids — one `action.category.<id>` header per category,
//! one `action.<id>` row per panel-eligible action, the expanded action's staged form with React's
//! `framework.window.<segment>.action.<id>.{execute,reset}` pair, and a search line whose id is the
//! engagement's own — and neither body moves a shell SURFACE, exactly as React's two `Pane`s do not.
//!
//! Oracle: `🐚️Shell/🧫️fixtures/🎬️window-actions-search-panes/🔣️.json`, read off React's
//! `buildActionCategoryTree`/`WindowActionPane`/`Search` sources plus one measured DOM capture of the
//! live React shell (`🗑️generated/w13b-react-dom.json`), derived independently of this implementation.

use semio_renderer_wgpu_fixtures::shell::actions_shell;
use super::*;
use semio_renderer_wgpu_shell_commands::{engagement_option_focuses_line, engagement_option_text, search_inline_completion, search_space_confirms_line};
use semio_renderer_wgpu_shell_windows::section_fixtures::{engagements_fixture, engagements_section_document};
use semio_framework::{ActionArgDef, ActionDefinition, ActionKind, UtilityDefinition};

fn pane_fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎬️window-actions-search-panes/🔣️.json")).expect("window actions/search pane fixture")
}

fn tree_density_fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🌳️tree-row-density/🔣️.json")).expect("tree row density fixture")
}

fn dense_actions_shell() -> ShellState {
    let mut shell = actions_shell();
    let fixture = tree_density_fixture();
    let count = fixture["actionCount"].as_u64().expect("action count") as usize;
    let session = shell.docs.session.as_mut().expect("the split-pane fixture carries a session");
    let kind = session.app.window_kinds.first_mut();
    kind.actions.clear();
    let mut ids = vec!["clearSelection".to_string(), "selectAll".to_string()];
    ids.extend((0..count.saturating_sub(3)).map(|index| format!("density{index:02}")));
    ids.push("engagementAbort".to_string());
    kind.actions = ids.into_iter().map(|id| ActionDefinition { in_palette: true, category: Some("selection".into()), ..ActionDefinition::new_catalog(id.clone(), LocalizedLabel::data(id), ActionKind::View) }).collect();
    shell
}

fn pane_turns() -> semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1 {
    let mut caller = semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 1);
    for window in ["pane-top", "pane-perspective"] {
        caller.own_surface(&window_actions_surface_id(window));
        caller.own_surface(&window_search_surface_id(window));
    }
    caller
}

fn publish_dense_actions_chrome(caller: &mut semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1, shell: &mut ShellState, input: &mut InputState<ActionDescriptor>) -> DrawList {
    while input.retire_hit_step() {}
    shell.chrome.screen_w = 1440.0;
    shell.chrome.screen_h = 640.0;
    let mut frame = ShellChromeFrameCursor::default();
    let mut draw = DrawList::default();
    let mut overlay = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let theme = Theme::light();
    let mut world_resources = infinite_world::world::World3dBuildContext::new(infinite_world::world::WorldCursorWakeAuthority::new());
    for _ in 0..262_144 {
        if caller.turn_funded(1 << 20, |cx|PanelsViewCtx::of(shell).render_chrome_step(&mut frame, &mut draw, &mut overlay, &mut atlas, &icons, input, &theme, &mut world_resources, cx)).expect("original fixture caller turn") {
            PanelsViewCtx::of(shell).publish_retained_hit_registry(input);
            caller.retire_world(&mut world_resources);
            return draw;
        }
    }
    panic!("dense Actions chrome walk did not reach publication");
}

#[test]
fn actions_and_search_publish_vertical_scroll_roots() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = actions_shell();
    shell.windows.window_engagements.insert(
        "pane-top".into(),
        WindowEngagement {
            session_active: Some(true),
            options: None,
            input: Some(semio_ui_layout::layout::WindowEngagementInput { id: Some("pane-search".into()), value: Some(String::new()), placeholder: None, disabled: None, on_change: None, on_submit: None, on_repeat_last: None, on_abort: None }),
            control: None,
            controls: None,
            status: None,
            possible_engagements: None,
            requested_utility: None,
        },
    );
    for (surface, node) in [(window_actions_surface_id("pane-top"), WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").expect("Actions body")), (window_search_surface_id("pane-top"), shell.commands.build_window_search_ui("pane-top", &shell.prefs, &shell.windows, false, None).expect("Search body"))] {
        let records = panel_ui_scroll_records(&surface, &node).expect("scroll projection");
        assert!(matches!(records[0].layout, ui_contract::LayoutSpec::Scroll(ui_contract::ScrollLayout { axes: ui_contract::ScrollAxes::Vertical, .. })), "{surface} root owns the clipped vertical viewport");
    }
}

#[test]
fn republishing_window_panes_keeps_the_hosted_controls_with_their_owner() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = actions_shell();
    let mut guest = shell.docs.session.clone().unwrap();
    guest.instance_id += 1;
    guest.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "hosted::pane".into(), window_kind_id: "main".into() }];
    shell.docs.replace_spawned_session(Some(guest));
    shell.plugins.space_mode = true;
    shell.windows.window_control_mounts.admit("hosted::pane");
    shell.windows.window_engagements.insert("hosted::pane".into(), WindowEngagement {
        input: Some(semio_ui_layout::layout::WindowEngagementInput { id: Some("guest-search".into()), value: Some(String::new()), placeholder: None, disabled: None, on_change: None, on_submit: None, on_repeat_last: None, on_abort: None }),
        session_active: Some(true),
        options: None,
        control: None,
        controls: None,
        status: None,
        possible_engagements: None,
        requested_utility: None,
    });
    WindowActionsCtx::of(&mut shell).republish_window_action_panes().unwrap();
    assert!(shell.docs.window_actions_documents.contains_key("pane-top"));
    assert!(shell.docs.window_actions_documents.contains_key("hosted::pane"));
    assert!(shell.docs.window_search_documents.contains_key("hosted::pane"));
    shell.docs.replace_spawned_session(None);
    WindowActionsCtx::of(&mut shell).republish_window_action_panes().unwrap();
    assert!(shell.docs.window_actions_documents.contains_key("pane-top"));
    assert!(!shell.docs.window_actions_documents.contains_key("hosted::pane"));
    assert!(!shell.docs.window_search_documents.contains_key("hosted::pane"));
    semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut shell);
}

#[test]
fn the_mounted_actions_tree_keeps_fixed_rows_clips_the_terminal_row_and_scrolls_to_it() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut caller = pane_turns();
    let fixture = tree_density_fixture();
    let row_height = fixture["rowHeightPx"].as_f64().expect("row height") as f32;
    let first = fixture["firstRows"].as_array().expect("first rows");
    let first_id = first[0].as_str().expect("first row");
    let second_id = first[1].as_str().expect("second row");
    let terminal_id = fixture["terminalRowId"].as_str().expect("terminal row");
    let scroll_delta = fixture["scrollDeltaPx"].as_f64().expect("scroll delta") as f32;
    let mut shell = dense_actions_shell();
    SessionCtx::of(&mut shell).sync_dock_tabs();
    shell.dock.toggle_window_pane_chip("pane-top", WindowPaneChip::Actions, &shell.surfaces, &mut shell.docs, &mut shell.windows, false);
    let windows = vec!["pane-top".to_string(), "pane-perspective".to_string()];
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&windows, &mut faults).expect("dense Actions pane documents publish");
    assert!(faults.is_empty(), "dense Actions pane publication remains fault-free: {faults:?}");
    let mut input = InputState::<ActionDescriptor>::default();

    let row = |id: &str, input: &InputState<ActionDescriptor>| {
        input.hits().iter().find(|hit| hit.kind == HitKind::TreeItem && hit.control_id.as_deref().is_some_and(|control| control.ends_with(id))).unwrap_or_else(|| panic!("mounted Actions row '{id}' missing from the published viewport")).clone()
    };
    let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
    let clear = row(first_id, &input);
    let select = row(second_id, &input);
    assert!((clear.rect.h - row_height).abs() < 0.01 && (select.rect.h - row_height).abs() < 0.01, "fixed row heights: {:?} {:?}", clear.rect, select.rect);
    assert!((select.rect.y - clear.rect.y - row_height).abs() < 0.01, "fixed row pitch: {:?} {:?}", clear.rect, select.rect);
    assert!(!input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|control| control.ends_with(terminal_id))), "the terminal Actions row is clipped below the initial viewport");

    let pointer = (clear.rect.x + clear.rect.w * 0.5, clear.rect.y + clear.rect.h * 0.5);
    assert!(shell.input.handle_pointer_wheel(pointer.0, pointer.1, 0.0, scroll_delta, &mut input), "the retained Actions viewport owns wheel input");
    let draw = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
    assert!(input.hits().iter().any(|hit| hit.kind == HitKind::TreeItem && hit.control_id.as_deref().is_some_and(|control| control.ends_with(terminal_id))), "the retained viewport publication reveals the terminal Actions row");
    let abort = row(terminal_id, &input);
    assert!((abort.rect.h - row_height).abs() < 0.01, "the scrolled terminal row keeps its authored height: {:?}", abort.rect);
    assert!(!input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|control| control.ends_with(first_id))), "the first row leaves the clipped viewport after scrolling");
    assert!(
        draw.layers.iter().flat_map(|layer| layer.ui_instances.iter()).any(|instance| instance.params[2] == semio_ui_draw_contract::KIND_GLYPH && instance.rect[1] >= abort.rect.y && instance.rect[1] < abort.rect.y + abort.rect.h),
        "the normal chrome walk paints the terminal row in the same band it publishes for input"
    );

    let pointer = (abort.rect.x + abort.rect.w * 0.5, abort.rect.y + abort.rect.h * 0.5);
    let _ = semio_renderer_wgpu_frame_actions::collect_fixture_actions(&mut input);
    assert!(shell.input.retained_hit_window(&abort).is_some(), "the terminal row remains addressed to its retained Actions body");
    let mut capture = PointerCapture::default();
    let pointer_id = ui_render::PointerId(1);
    let owner = capture.press(pointer_id, shell.input.pointer_owner_at(pointer.0, pointer.1, &input, &Theme::light()), pointer.0, pointer.1).expect("capture admitted");
    assert_eq!(owner, PointerHitOwner::Chrome, "the retained Actions row owns PointerDown above the scene under its pane");
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(pointer.0, pointer.1, true, 0, &mut input, &Theme::light())).expect("scrolled Abort row press");
    let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
    assert_eq!(capture.release(pointer_id), PointerHitOwner::Chrome, "the retained Actions row keeps the captured release across its repaint");
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(pointer.0, pointer.1, false, 0, &mut input, &Theme::light())).expect("scrolled Abort row release");
    let actions = semio_renderer_wgpu_frame_actions::collect_fixture_actions(&mut input);
    assert_eq!(actions.iter().map(|action| action.action.as_str()).collect::<Vec<_>>(), vec![terminal_id.strip_prefix("action.").expect("terminal action id")], "the painted scrolled row dispatches its own action exactly once");
    assert!(shell.input.handle_pointer_wheel(pointer.0, pointer.1, 0.0, -scroll_delta, &mut input), "reverse wheel remains owned by the retained viewport");
    let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
    assert!((row(first_id, &input).rect.h - row_height).abs() < 0.01, "reverse wheel restores the initial fixed row");
    assert!(!input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|control| control.ends_with(terminal_id))), "reverse wheel clips the terminal row again");

    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("dense pane owners retire");
    shell.docs.drain_retained_document_arenas();
    caller.finish();
}

/// 🧾️ Every record key the pane's published document carries, in publication order — the tail of each
/// is React's own control id, because [`panel_ui_records`] qualifies a shell-owned key with its
/// surface (two panes of one kind publish the same React ids, which is React's own duplicate-id
/// defect; a global owner map cannot carry it, so this renderer qualifies).
fn published_keys(shell: &mut ShellState, window_id: &str, search: bool) -> Vec<String> {
    let surface = if search { window_search_surface_id(window_id) } else { window_actions_surface_id(window_id) };
    let node = if search { shell.commands.build_window_search_ui(window_id, &shell.prefs, &shell.windows, false, None) } else { WindowActionsCtx::of(shell).build_window_actions_ui(window_id) }.expect("the pane publishes a body");
    panel_ui_records(&surface, &node).expect("the pane body projects").into_iter().map(|record| record.key.as_str().to_string()).collect()
}

/// 🎬️ **The census pin.** One `action.category.<id>` header per category in first-declaration order,
/// each followed by its own `action.<id>` rows — React's `buildActionCategoryTree` shape — and an
/// action the app hides from the palette is in neither renderer's pane.
#[test]
fn the_actions_pane_publishes_reacts_own_category_and_row_census() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let mut shell = actions_shell();
    let keys = published_keys(&mut shell, "pane-top", false);
    let category_row = fixture["actionsPane"]["categoryRowId"].as_str().expect("fixture category row id");
    let action_row = fixture["actionsPane"]["actionRowId"].as_str().expect("fixture action row id");
    let rows: Vec<&String> = keys.iter().filter(|key| key.contains("/action.")).collect();
    let expected: Vec<String> = [
        category_row.replace("{category}", "actions"),
        action_row.replace("{actionId}", "addObjectKind"),
        category_row.replace("{category}", "create"),
        action_row.replace("{actionId}", "openAddObjectDialog"),
        category_row.replace("{category}", "history"),
        action_row.replace("{actionId}", "undo"),
    ]
    .into_iter()
    .collect();
    assert_eq!(rows.len(), expected.len(), "🎬️ the pane publishes exactly React's rows, got {rows:?}");
    for (key, react_id) in rows.iter().zip(&expected) {
        assert!(key.ends_with(react_id.as_str()), "🎬️ '{key}' does not carry React's own id '{react_id}'");
    }
    assert!(!keys.iter().any(|key| key.ends_with("action.worldPointerDown")), "🎬️ an action the app keeps out of the palette is not a pane row");
}

/// 🎯️ **The first-row dispatch pin.** A zero-arg row fires the APP's own verb with the app's
/// controller — never a shell verb, never a second dispatch — which is what makes the first row of
/// puzzle3d's pane journal `addObjectKind` exactly as React's does.
#[test]
fn the_first_row_of_the_actions_pane_dispatches_the_apps_own_verb() {
    let mut shell = actions_shell();
    let node = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").expect("the pane publishes a body");
    let UiNode::Stack(stack) = &node else { panic!("🎬️ the pane body is a stack") };
    let tree = stack.children.iter().find_map(|child| if let UiNode::Tree(tree) = child { Some(tree) } else { None }).expect("the pane body carries React's own Tree");
    let first = tree.sections.first().expect("a category section").items.first().expect("a row").clone();
    assert_eq!(first.id, "action.addObjectKind", "🎯️ the first row is the app's first panel-eligible action");
    let action = first.action.expect("a zero-arg row carries its verb");
    assert_eq!(action.action, "addObjectKind", "🎯️ the row dispatches the verb it names");
    assert_eq!(action.controller_id, "pane.controller", "🎯️ and it dispatches it to the APP, not the shell");
    assert!(action.args.is_none(), "🎯️ a zero-arg verb fires bare — no staged defaults, P4");
}

/// 📝️ **The staged-form pin.** An arg-carrying row wears React's `…` suffix and toggles the
/// expansion instead of firing; the expanded action KEEPS its list row (that row is the trigger that
/// folds the form again) and gains a form carrying one `action.<id>.arg.<argId>` row per visible
/// argument plus React's own `framework.window.<segment>.action.<id>.{execute,reset}` pair, with
/// Execute refused until every required argument has an effective value.
///
/// 🌳️ React's ACTIONS pane does NOT drop the expanded action from its list: `buildActionCategoryTree`
/// maps EVERY `categoryActions` entry and pushes the form BESIDE the list section
/// (`🛠️ShellHelpers/🟦️.tsx:4097`-`:4145`), because the row itself is the accordion trigger that folds
/// the form again. Only `buildCommandCategoryTree` — the Command dock, a different surface — filters
/// the expanded command out, and this law was first written with that rule by mistake.
///
/// ⚡️ React renders Execute/Reset as the form section's own `actions`; a `TreeSection` carries
/// no action row here, so the pair follows the form as its own band of the pane stack.
#[test]
fn an_arg_carrying_row_opens_reacts_staged_form_and_refuses_execute_until_it_resolves() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let form = &fixture["actionsPane"]["form"];
    let mut shell = actions_shell();
    let node = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").expect("a body");
    let UiNode::Stack(stack) = &node else { panic!("🎬️ the pane body is a stack") };
    let tree = stack.children.iter().find_map(|child| if let UiNode::Tree(tree) = child { Some(tree) } else { None }).expect("a tree");
    let row = tree.sections.iter().flat_map(|section| section.items.iter()).find(|item| item.id == "action.openAddObjectDialog").expect("the arg-carrying row");
    assert!(row.label.as_str().ends_with(fixture["actionsPane"]["argCarryingLabelSuffix"].as_str().expect("fixture suffix")), "📝️ an arg-carrying row wears React's ellipsis");
    let dispatch = row.action.clone().expect("the row toggles its own expansion");
    assert_eq!((dispatch.controller_id.as_str(), dispatch.action.as_str()), ("framework", "setActionExpanded"), "📝️ an arg-carrying row opens the form and fires nothing (P3)");

    shell.windows.action_panel_expanded.insert("pane-top".into(), "openAddObjectDialog".into());
    let keys = published_keys(&mut shell, "pane-top", false);
    let segment = semio_framework::element_id_segment("pane-top");
    for expected in [
        form["sectionId"].as_str().expect("form section").replace("{category}", "create"),
        form["argRowId"].as_str().expect("arg row").replace("{actionId}", "openAddObjectDialog").replace("{argId}", "kind"),
        form["argRowId"].as_str().expect("arg row").replace("{actionId}", "openAddObjectDialog").replace("{argId}", "count"),
        form["executeId"].as_str().expect("execute").replace("{windowSegment}", &segment).replace("{actionId}", "openAddObjectDialog"),
        form["resetId"].as_str().expect("reset").replace("{windowSegment}", &segment).replace("{actionId}", "openAddObjectDialog"),
    ] {
        assert!(keys.iter().any(|key| key.ends_with(&expected)), "📝️ the staged form is missing React's '{expected}' — got {keys:?}");
    }
    let list_rows: Vec<&String> = keys.iter().filter(|key| key.ends_with("action.openAddObjectDialog")).collect();
    assert_eq!(list_rows.len(), 1, "📝️ the expanded action keeps exactly its one list row — it is the trigger that folds the form again, got {keys:?}");

    let execute = |shell: &mut ShellState| -> bool {
        let node = WindowActionsCtx::of(shell).build_window_actions_ui("pane-top").expect("a body");
        let UiNode::Stack(stack) = &node else { panic!("stack") };
        let form = stack.children.iter().filter_map(|child| match child { UiNode::Tree(tree) => Some(tree), _ => None })
            .flat_map(|tree| &tree.sections).find(|section| section.id.ends_with(".form")).expect("staged action form");
        let toolbar = form.header_toolbar.as_ref().expect("form header toolbar");
        let UiNode::Button(button) = &toolbar.children[0] else { panic!("Execute button") };
        let disabled = matches!(button.presence.state, semio_ui_layout::layout::UiState::Disabled);
        assert_eq!(form.items.iter().any(|item| item.label.as_str() == "Check these fields: Kind"), disabled);
        disabled
    };
    assert!(execute(&mut shell), "📝️ Execute is refused while a required argument is unstaged — React's `missing.length > 0`");
    shell.commands.stage_arg("pane-top", "openAddObjectDialog", "kind", Value::String("slab".into()));
    assert!(!execute(&mut shell), "📝️ and admitted the moment every required argument resolves");
}

/// 🚦️ **The armed-utility pin.** A utility that declares `allowsActionsWhileActive: false` disables
/// every APP row of the pane it is armed in — and NONE of the framework's own reserved verbs, whose
/// chords keep firing regardless (`FRAMEWORK_RESERVED_ACTION_IDS`).
#[test]
fn an_armed_gating_utility_disables_every_app_row_but_not_the_frameworks_own() {
    let fixture = pane_fixture();
    let declared: Vec<&str> = fixture["actionsPane"]["reservedActionIds"].as_array().expect("fixture reserved ids").iter().map(|id| id.as_str().expect("reserved id")).collect();
    assert_eq!(declared, FRAMEWORK_RESERVED_ACTION_IDS.to_vec(), "🚦️ this renderer's reserved set is React's own, verbatim");

    let mut shell = actions_shell();
    let session = shell.docs.session.as_mut().expect("a session");
    session.app.utilities.push(UtilityDefinition::new("pane.gate", LocalizedLabel::data("Gate"), "lock"));
    session.app.window_kinds.first_mut().utilities.push("pane.gate".into());
    shell.windows.active_utility_by_window.insert("pane-top".into(), "pane.gate".into());
    let node = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").expect("a body");
    let UiNode::Stack(stack) = &node else { panic!("stack") };
    let tree = stack.children.iter().find_map(|child| if let UiNode::Tree(tree) = child { Some(tree) } else { None }).expect("a tree");
    for item in tree.sections.iter().flat_map(|section| section.items.iter()) {
        let reserved = item.id == "action.undo";
        assert_eq!(matches!(item.presence.state, semio_ui_layout::layout::UiState::Disabled), !reserved, "🚦️ {} gating state", item.id);
        assert_eq!(item.action.is_some(), reserved, "🚦️ {} keeps a verb only while it stays pressable", item.id);
    }
}

#[test]
fn paste_is_an_app_command_not_a_window_action_form() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: Value = serde_json::from_str(include_str!("📋️paste-gate.json")).expect("paste fixture");
    let action_id = fixture["action"].as_str().expect("action");
    let mut shell = actions_shell();
    let session = shell.docs.session.as_mut().expect("session");
    let paste = semio_framework::clipboard_command_definitions().into_iter().find(|command| command.id == action_id).expect("paste");
    assert_eq!(paste.args.iter().find(|arg| arg.id == "anchor").and_then(|arg| arg.default.as_ref()).and_then(|value| value.as_str()), fixture["anchor"].as_str());
    session.app.commands.push(paste);
    assert!(session.app.window_kinds.iter().all(|kind| kind.actions.iter().all(|action| action.id != action_id)));
    assert!(session.app.commands.iter().any(|command| command.id == action_id));
    assert_eq!(semio_framework_async::block_on(ActionsCtx::of(&mut shell).execute_staged_action("pane-top", action_id)), Ok(()));
}

#[test]
fn the_search_pane_publishes_reacts_input_and_suggestion_ids() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let mut shell = actions_shell();
    assert!(shell.commands.build_window_search_ui("pane-top", &shell.prefs, &shell.windows, false, None).is_none(), "🔎️ an engagement with no input publishes no search body");

    let possibles: Vec<semio_ui_layout::layout::WindowEngagementPossible> = fixture["searchRanking"]["possibles"]
        .as_array()
        .expect("fixture possibles")
        .iter()
        .map(|row| semio_ui_layout::layout::WindowEngagementPossible {
            id: row["id"].as_str().expect("possible id").to_string(),
            label: row["label"].as_str().expect("possible label").to_string(),
            detail: row["detail"].as_str().map(ToOwned::to_owned),
            shortcut: None,
            action: Some(ActionDescriptor { controller_id: "pane.controller".into(), action: "acceptSuggestion".into(), args: None }),
        })
        .collect();
    shell.windows.window_engagements.insert(
        "pane-top".into(),
        WindowEngagement {
            session_active: Some(true),
            options: None,
            input: Some(semio_ui_layout::layout::WindowEngagementInput {
                id: Some("pane-engagement".into()),
                value: Some(String::new()),
                placeholder: None,
                disabled: None,
                on_change: None,
                on_submit: Some(ActionDescriptor { controller_id: "pane.controller".into(), action: "engagementSubmit".into(), args: None }),
                on_repeat_last: None,
                on_abort: None,
            }),
            control: None,
            controls: None,
            status: None,
            possible_engagements: Some(possibles),
            requested_utility: None,
        },
    );
    let keys = published_keys(&mut shell, "pane-top", false);
    assert!(keys.iter().all(|key| !key.ends_with("pane-engagement")), "🔎️ the typed line belongs to the SEARCH pane, never the Actions pane");
    let keys = published_keys(&mut shell, "pane-top", true);
    assert!(keys.iter().any(|key| key.ends_with("pane-engagement")), "🔎️ the line carries the engagement's own id — got {keys:?}");
    let suggestions = fixture["searchPane"]["suggestionsId"].as_str().expect("fixture suggestions id");
    assert!(keys.iter().any(|key| key.ends_with(suggestions)), "🔎️ the possibles chevron carries React's id");
    assert!(!keys.iter().any(|key| key.ends_with("p.box")), "🔎️ a collapsed chevron publishes no suggestion row, React's own Popover");

    shell.commands.search_possibles_open.insert("pane-top".into(), true);
    let keys = published_keys(&mut shell, "pane-top", true);
    for id in ["p.other", "p.circle", "p.boxSelect", "p.box"] {
        assert!(keys.iter().any(|key| key.ends_with(id)), "🔎️ an open chevron publishes the '{id}' row");
    }

    let unnamed = shell.windows.window_engagements.get_mut("pane-top").expect("the engagement");
    unnamed.input.as_mut().expect("the input").id = None;
    let keys = published_keys(&mut shell, "pane-top", true);
    assert!(keys.iter().any(|key| key.ends_with(fixture["searchPane"]["fallbackInputId"].as_str().expect("fixture fallback id"))), "🔎️ an unnamed line falls back to React's own `ui.windowSearch.action`");
}

#[test]
fn canonical_engagements_publication_drives_search_presence_body_and_retirement() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = engagements_fixture();
    let document = engagements_section_document(&fixture["section"], 41);
    let mut shell = actions_shell();
    let mut faults = Vec::new();
    shell.windows.install_window_engagements_section(document, &["pane-top", "pane-perspective"], &mut faults, &mut shell.docs).expect("the canonical section installs");
    assert!(faults.is_empty(), "the authored section decodes: {faults:?}");
    for expected in fixture["windows"].as_array().expect("fixture windows") {
        let window_id = expected["windowId"].as_str().expect("window id");
        assert_eq!(shell.windows.window_has_search_spec(window_id), expected["hasSearchSpec"].as_bool().expect("search-spec expectation"), "{window_id}: Search toggle presence");
        assert_eq!(shell.commands.build_window_search_ui(window_id, &shell.prefs, &shell.windows, false, None).is_some(), expected["hasSearchBody"].as_bool().expect("search-body expectation"), "{window_id}: Search body presence");
    }

    let windows = ["pane-top".to_string(), "pane-perspective".to_string()];
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&windows, &mut faults).expect("the canonical snapshot republishes pane owners");
    assert!(shell.docs.window_search_documents.contains_key("pane-top"), "input-only engagement owns a Search body");
    assert!(!shell.docs.window_search_documents.contains_key("pane-perspective"), "possibles-only engagement exposes the Search toggle without a blank body");

    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&["pane-perspective".to_string()], &mut faults).expect("the closed input window retires its pane owner");
    assert!(shell.docs.window_search_documents.is_empty(), "closing the input window releases its Search document");
    assert!(shell.docs.closing_documents.terminal_is_empty(), "the retired owner reaches terminal release");
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("remaining pane owners retire");
}

#[test]
fn a_requested_utility_applies_once_per_revision_and_never_on_first_sight() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = engagements_fixture();
    let mut shell = actions_shell();
    let mut faults = Vec::new();
    shell.windows.install_window_engagements_section(engagements_section_document(&fixture["section"], 44), &["pane-top", "pane-perspective"], &mut faults, &mut shell.docs).expect("the canonical section installs");
    let trace: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🎯️requested-utility/lifetime.json")).unwrap();
    let id = trace["window"].as_str().unwrap();
    let session = shell.docs.session.as_mut().unwrap();
    for utility in trace["registered"].as_array().unwrap() {
        let name = utility.as_str().unwrap();
        session.app.utilities.push(UtilityDefinition::new(name, LocalizedLabel::data(name), "lock"));
    }
    let kind = session.app.window_kinds.first_mut();
    kind.utilities = trace["offered"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().into()).collect();
    let owner = shell.docs.session.clone().unwrap();
    let view = SessionCtx::of(&mut shell).live_view_state(&owner);
    let mut writes = Vec::new();
    for event in trace["events"].as_array().unwrap() {
        match event[0].as_str().unwrap() {
            "retired" => {
                shell.windows.utility_request_revisions.remove(id);
                shell.windows.active_utility_by_window.remove(id);
                continue;
            }
            "hidden" => continue,
            _ => {}
        }
        let revision = event[1].as_u64().unwrap() as u32;
        let utility = event[2].as_str().unwrap().into();
        shell.windows.window_engagements.get_mut(id).unwrap().requested_utility = Some(semio_ui_layout::layout::WindowEngagementUtilityRequest { utility, revision });
        let generation = shell.windows.utility_generation(id);
        shell.dock.apply_requested_utilities(&mut shell.windows, &shell.plugins, &mut shell.chrome, &mut shell.docs, &owner, &view);
        if shell.windows.utility_generation(id) != generation {
            writes.push(serde_json::json!(shell.windows.active_utility_for_window(id)));
        }
    }
    assert_eq!(serde_json::Value::Array(writes), trace["writes"]);
    shell.windows.set_active_utility(id, None, &mut shell.chrome, &mut shell.docs);
    shell.dock.apply_requested_utilities(&mut shell.windows, &shell.plugins, &mut shell.chrome, &mut shell.docs, &owner, &view);
    assert_eq!(shell.windows.active_utility_for_window(id), None, "a repeated revision cannot undo a manual choice");
}

#[test]
fn detached_engagements_advance_only_their_own_utility_revisions() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🎯️requested-utility/pane-requests.json")).unwrap();
    let primary_id = fixture["primary"].as_str().unwrap();
    let detached_id = fixture["detached"].as_str().unwrap();
    let mut shell = semio_renderer_wgpu_fixtures::shell::split_pane_shell();
    shell.plugins.space_mode = true;
    let primary = shell.docs.session.clone().unwrap();
    let primary_view = SessionCtx::of(&mut shell).live_view_state(&primary);
    let mut detached = primary.clone();
    detached.instance_id += 1;
    detached.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: detached_id.into(), window_kind_id: "main".into() }];
    let _ = shell.docs.replace_spawned_session(Some(detached.clone()));
    let mut faults = Vec::new();
    shell.windows.engagement_inputs.insert(primary_id.into(), "retained primary draft".into());

    for (index, row) in fixture["events"].as_array().unwrap().iter().enumerate() {
        let (owner, view, id) = if row["scope"] == "primary" {
            (&primary, &primary_view, primary_id)
        } else {
            (&detached, &detached.view_state, detached_id)
        };
        let snapshot = &row["snapshot"];
        if !snapshot.is_null() {
            let document = engagements_section_document(snapshot, 70 + index as u64);
            assert!(shell.windows.install_window_engagements_section(document, &[id], &mut faults, &mut shell.docs).unwrap());
            shell.dock.apply_requested_utilities(&mut shell.windows, &shell.plugins, &mut shell.chrome, &mut shell.docs, owner, view);
        }
        for window_id in [primary_id, detached_id] {
            assert_eq!(shell.windows.active_utility_for_window(window_id), row["active"][window_id].as_str(), "{row}");
        }
        if row["scope"] == "primary" {
            shell.windows.engagement_inputs.insert(primary_id.into(), "retained primary draft".into());
        } else {
            assert_eq!(shell.windows.engagement_inputs.get(primary_id).map(String::as_str), Some("retained primary draft"));
        }
    }
    assert!(faults.is_empty());
}

#[test]
fn malformed_engagements_retire_the_transport_lease_and_preserve_the_last_valid_snapshot() {
    let fixture = engagements_fixture();
    let mut shell = actions_shell();
    let mut faults = Vec::new();
    shell.windows.install_window_engagements_section(engagements_section_document(&fixture["section"], 42), &["pane-top", "pane-perspective"], &mut faults, &mut shell.docs).expect("valid section installs");
    let expected = shell.windows.window_engagements.clone();
    shell.windows.install_window_engagements_section(engagements_section_document(&serde_json::json!(["invalid"]), 43), &["pane-top", "pane-perspective"], &mut faults, &mut shell.docs).expect("malformed source ownership still retires");
    assert_eq!(shell.windows.window_engagements, expected, "a malformed refresh preserves the last valid snapshot");
    assert_eq!(faults.len(), 1, "the producer fault is explicit");
    assert!(faults[0].2.text.starts_with("window engagements section parse"), "the decode fault identifies the canonical section: {:?}", faults[0]);
    assert!(shell.docs.closing_documents.terminal_is_empty(), "the malformed source lease reaches terminal release");
}

/// 🔎️ **The ranking pin.** The window search line ranks with React's `searchPossibleRankScore`, NOT
/// with the ⌘️K palette's `rank_fuzzy_items`: label prefix beats detail prefix beats id prefix beats a
/// substring anywhere, ties keep declaration order, and an empty query keeps the host's own order.
#[test]
fn the_search_possibles_rank_the_way_reacts_own_scorer_does() {
    let fixture = pane_fixture();
    let possibles: Vec<semio_ui_layout::layout::WindowEngagementPossible> = fixture["searchRanking"]["possibles"]
        .as_array()
        .expect("fixture possibles")
        .iter()
        .map(|row| semio_ui_layout::layout::WindowEngagementPossible { id: row["id"].as_str().expect("id").to_string(), label: row["label"].as_str().expect("label").to_string(), detail: row["detail"].as_str().map(ToOwned::to_owned), shortcut: None, action: None })
        .collect();
    for case in fixture["searchRanking"]["cases"].as_array().expect("fixture cases") {
        let query = case["query"].as_str().expect("case query");
        let expected: Vec<&str> = case["expected"].as_array().expect("case expectation").iter().map(|id| id.as_str().expect("expected id")).collect();
        let ranked: Vec<&str> = filter_search_possibles(query, &possibles).into_iter().map(|possible| possible.id.as_str()).collect();
        assert_eq!(ranked, expected, "🔎️ query {query:?}");
    }
    assert_eq!(normalize_engagement_action_text("move 3.5 x"), "Move3.5X", "🔎️ a decimal INSIDE a number survives React's own normalizer");
}

/// 🪟️ **The surface pin.** Publishing both pane bodies moves no shell SURFACE — React's census reports
/// windows, docked panels and dialogs, and an open `Pane` is none of those. This is what makes the
/// probe's `+s` column read empty on both renderers for a pane-chip step.
///
/// 📄️ Every lease this law minted is handed back before the fixture drops — a retained document
/// dropped without retirement is the store-drop fault the framework refuses.
#[test]
fn the_pane_bodies_move_no_shell_surface() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = actions_shell();
    let before = shell.input.chrome_surface_census(&shell.chrome, &shell.dock);
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&["pane-top".to_string(), "pane-perspective".to_string()], &mut faults).expect("the panes publish");
    assert!(faults.is_empty(), "🪟️ both bodies project cleanly, got {faults:?}");
    assert_eq!(shell.docs.window_actions_documents.len(), 2, "🪟️ each live pane owns its own Actions document");
    assert_eq!(shell.input.chrome_surface_census(&shell.chrome, &shell.dock), before, "🪟️ and neither publication is a shell surface");

    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&["pane-top".to_string()], &mut faults).expect("the panes republish");
    assert_eq!(shell.docs.window_actions_documents.keys().map(String::as_str).collect::<Vec<_>>(), vec!["pane-top"], "🪟️ a pane that closes retires its body");
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("the panes retire");
    assert!(shell.docs.window_actions_documents.is_empty() && shell.docs.window_search_documents.is_empty(), "🪟️ and a shell with no live pane owns no pane document");
}

fn paired_pane_shell() -> ShellState {
    let mut shell = actions_shell();
    shell.windows.window_engagements.insert(
        "pane-top".into(),
        WindowEngagement {
            session_active: Some(true),
            options: None,
            input: Some(semio_ui_layout::layout::WindowEngagementInput { id: Some("pane-engagement".into()), value: Some(String::new()), placeholder: None, disabled: None, on_change: None, on_submit: None, on_repeat_last: None, on_abort: None }),
            control: None,
            controls: None,
            status: Some(vec![semio_ui_layout::layout::WindowEngagementStatus { id: "pane.status".into(), text: "Ready".into() }]),
            possible_engagements: None,
            requested_utility: None,
        },
    );
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&["pane-top".into(), "pane-perspective".into()], &mut faults).expect("paired panes publish their retained documents");
    assert!(faults.is_empty(), "paired pane publication is fault-free: {faults:?}");
    shell
}

fn pane_body_census(input: &InputState<ActionDescriptor>) -> (bool, bool) {
    let actions = input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|control| control.ends_with("action.addObjectKind")));
    let search = input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|control| control.ends_with("pane-engagement")));
    (actions, search)
}

/// 🎛️ **The independent-fold pin.** A real press on either accepted pane chip publishes only that
/// pane's retained body. The sibling stays folded until its own chip receives a physical press.
#[test]
fn physical_actions_and_search_chips_publish_only_their_own_retained_body() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    assert_eq!(fixture["foldOwnership"]["default"], serde_json::json!({ "actions": "folded", "search": "folded" }));
    for step in fixture["foldOwnership"]["physicalPress"].as_array().expect("physical fold cases") {
        let chip = match step["chip"].as_str().expect("chip") {
            "actions" => WindowPaneChip::Actions,
            "search" => WindowPaneChip::Search,
            other => panic!("unknown pane chip {other}"),
        };
        let mut shell = paired_pane_shell();
        let mut caller = pane_turns();
        let mut input = InputState::<ActionDescriptor>::default();
        let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
        assert_eq!(pane_body_census(&input), (false, false), "both retained bodies start folded");
        let control = chip.control_id("pane-top", true);
        let hit = input.hits().iter().find(|hit| hit.control_id.as_deref() == Some(control.as_str())).unwrap_or_else(|| panic!("{control} physical chip hit"));
        let point = (hit.rect.x + hit.rect.w * 0.5, hit.rect.y + hit.rect.h * 0.5);
        semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(point.0, point.1, true, 0, &mut input, &Theme::light())).expect("physical pane chip press routes");
        let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
        let expected = match step["visibleBody"].as_str().expect("visible body") {
            "actions" => (true, false),
            "search" => (false, true),
            other => panic!("unknown visible pane body {other}"),
        };
        assert_eq!(pane_body_census(&input), expected, "{} opens only its own retained pane body", step["chip"]);
        let mut faults = Vec::new();
        WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("paired pane documents retire");
        shell.docs.drain_retained_document_arenas();
        caller.finish();
    }
}

/// 🎛️ **The engagement-control law (W14c item 2).** React's `<Engagement/>` paints a `control` and a
/// `controls` row — slider, stepper, ring, toggle group, select — above its status lines and its
/// quick-action group, each under React's own id and dispatching React's own intent. wgpu painted the
/// status lines and the options and DROPPED all five kinds
/// (`📓️w13b-actions-search-pane-bodies.md` §6 gap 3): `WindowEngagementControl` had no reader in the
/// whole renderer, so a granularity ring or a step slider simply was not there.
///
/// 🧭️ React's order: the session's step heading, the primary control, the `controls` row, the
/// remaining status lines, the quick-action group.
///
/// 🎯️ Intent parity: a toggle-group option dispatches the control's `onSelect` carrying the
/// OPTION's own id — React's `onClick={() => control.onSelect?.(option.id)}`.
///
/// 🕳️ React's `if (!control.options.length) return null` — an empty group renders NOTHING, not an
/// empty container.
#[test]
fn the_engagement_body_paints_reacts_control_row_with_reacts_ids_and_intents() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let controls = &fixture["engagementControls"];
    let mut shell = actions_shell();
    let select = |action: &str| Some(ActionDescriptor { controller_id: "pane.controller".into(), action: action.into(), args: None });
    shell.windows.window_engagements.insert(
        "pane-top".into(),
        WindowEngagement {
            session_active: Some(true),
            options: None,
            input: None,
            control: Some(semio_ui_layout::layout::WindowEngagementControl::Slider {
                id: None,
                label: Some("Height".into()),
                value: 2.0,
                min: 0.0,
                max: 10.0,
                step: Some(0.5),
                unit: Some("m".into()),
                disabled: None,
                on_change: select("setHeight"),
                on_commit: None,
            }),
            controls: Some(vec![
                semio_ui_layout::layout::WindowEngagementControl::Stepper { id: None, label: None, value: 3.0, min: None, max: None, step: Some(1.0), unit: None, disabled: None, on_change: select("setCount"), on_commit: None },
                semio_ui_layout::layout::WindowEngagementControl::Ring {
                    id: None,
                    label: None,
                    value: Some("ring.b".into()),
                    options: vec![semio_ui_layout::layout::WindowEngagementRingOption { id: "ring.a".into(), label: "A".into(), disabled: None }, semio_ui_layout::layout::WindowEngagementRingOption { id: "ring.b".into(), label: "B".into(), disabled: None }],
                    disabled: None,
                    on_select: select("pickOrb"),
                },
                semio_ui_layout::layout::WindowEngagementControl::ToggleGroup {
                    id: Some("granularity".into()),
                    label: None,
                    value: Some("granularity.face".into()),
                    options: vec![
                        semio_ui_layout::layout::WindowEngagementToggleGroupOption { id: "granularity.face".into(), label: "Face".into(), disabled: None },
                        semio_ui_layout::layout::WindowEngagementToggleGroupOption { id: "granularity.edge".into(), label: "Edge".into(), disabled: None },
                    ],
                    disabled: None,
                    on_select: select("setGranularity"),
                },
                semio_ui_layout::layout::WindowEngagementControl::Select {
                    id: None,
                    label: None,
                    value: Some("m".into()),
                    placeholder: None,
                    items: vec![semio_ui_layout::layout::WindowEngagementSelectItem { id: "m".into(), value: "m".into(), label: "Metres".into() }],
                    disabled: None,
                    on_change: select("setUnit"),
                },
            ]),
            status: Some(vec![semio_ui_layout::layout::WindowEngagementStatus { id: "engagement-step".into(), text: "Pick a face".into() }, semio_ui_layout::layout::WindowEngagementStatus { id: "engagement-hint".into(), text: "Shift to snap".into() }]),
            possible_engagements: None,
            requested_utility: None,
        },
    );
    let keys = published_keys(&mut shell, "pane-top", false);
    let fallbacks = &controls["fallbackControlIds"];
    for expected in [
        fallbacks["slider"].as_str().expect("slider fallback id").to_string(),
        fallbacks["stepper"].as_str().expect("stepper fallback id").to_string(),
        fallbacks["select"].as_str().expect("select fallback id").to_string(),
        fallbacks["ring"].as_str().expect("ring fallback id").to_string(),
        "granularity".to_string(),
        "granularity.face".to_string(),
        "granularity.edge".to_string(),
        "ring.a".to_string(),
        "ring.b".to_string(),
    ] {
        assert!(keys.iter().any(|key| key.ends_with(&format!("/{expected}"))), "🎛️ the engagement body is missing React's '{expected}' — got {keys:?}");
    }

    let node = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").expect("a body");
    let UiNode::Stack(stack) = &node else { panic!("🎬️ the pane body is a stack") };
    let Some(UiNode::Text(heading)) = stack.children.first() else { panic!("🎛️ the live session starts with its heading") };
    assert_eq!(heading.value.as_str(), "Pick a face", "🎛️ a LIVE session promotes `engagement-step` into the heading React renders first");
    let Some(UiNode::Field(primary)) = stack.children.get(1) else { panic!("🎛️ a labelled primary control publishes as a semantic field") };
    assert_eq!(primary.label.as_str(), controls["unitLabelFormat"].as_str().expect("unit format").replace("{label}", "Height").replace("{unit}", "m"), "🎛️ a numeric control with a unit reads React's `Label (unit)`");
    let UiNode::Slider(primary_slider) = primary.child.as_ref() else { panic!("🎛️ the field's focusable child is the primary slider") };
    assert_eq!(primary_slider.unit.as_deref(), Some("m"), "🎛️ the primary slider retains the unit React paints in its external value sibling");
    let status_index = stack.children.iter().position(|child| matches!(child, UiNode::Text(text) if text.value.as_str() == "Shift to snap")).expect("the secondary status line");
    let options_index = stack.children.iter().position(|child| matches!(child, UiNode::Stack(group) if group.id.as_deref() == controls["optionsGroupId"].as_str())).unwrap_or(usize::MAX);
    let select_index = stack.children.iter().position(|child| matches!(child, UiNode::Select(_))).expect("the select control");
    assert!(select_index < status_index, "🎛️ every `controls` row precedes the secondary status lines");
    assert!(status_index < options_index || options_index == usize::MAX, "🎛️ and the status lines precede the quick-action group");

    let face = stack
        .children
        .iter()
        .find_map(|child| if let UiNode::Stack(group) = child { group.children.iter().find_map(|row| if let UiNode::Toggle(toggle) = row { (toggle.id == "granularity.face").then_some(toggle) } else { None }) } else { None })
        .expect("the toggle group's first option");
    assert_eq!(face.on_change.action, "setGranularity", "🎯️ the option fires the control's own verb");
    assert!(face.presence.selected, "🎯️ and the selected option reads pressed, as React's `interactiveActiveFillClass` paints it");
    let Some(DslValue::Object(args)) = face.on_change.args.as_ref() else { panic!("🎯️ the option carries its own id in the intent") };
    assert_eq!(args.iter().find(|(key, _)| key == "id").map(|(_, value)| value.clone()), Some(DslValue::String("granularity.face".into())), "🎯️ React's `onSelect(option.id)`");

    shell.windows.window_engagements.get_mut("pane-top").expect("the engagement").controls =
        Some(vec![semio_ui_layout::layout::WindowEngagementControl::ToggleGroup { id: Some("empty".into()), label: Some("Empty".into()), value: None, options: Vec::new(), disabled: None, on_select: None }]);
    let keys = published_keys(&mut shell, "pane-top", false);
    assert!(!keys.iter().any(|key| key.ends_with("/empty")), "🕳️ an option-less toggle group publishes nothing at all");
}

/// ✍️ **The search-line moment law (W14c item 3).** React's line binds `onChange` on every keystroke
/// AND `onSubmit` on Enter AND `onAbort` on Escape AND `onRepeatLast` on Space over an empty idle
/// line — four moments on one field. This renderer bound ONE: it committed on blur and dispatched
/// `on_submit` there, so a program that feeds autocomplete from the typing never saw a keystroke
/// (`📓️w13b-actions-search-pane-bodies.md` §6 gap 4). The retained producers landed with this packet;
/// this pins the four bindings the published record carries.
///
/// 🔁️ React routes an empty line to `onSubmit` DURING a session and to `onRepeatLast` only while
/// idle (`applySearchSpaceAction`), so a live session offers no repeat at all.
#[test]
fn the_search_line_binds_reacts_change_submit_abort_and_repeat_moments() {
    let fixture = pane_fixture();
    let line = &fixture["searchLine"];
    let verb = |action: &str| Some(ActionDescriptor { controller_id: "pane.controller".into(), action: action.into(), args: None });
    let engagement = |session_active: bool| WindowEngagement {
        session_active: Some(session_active),
        options: None,
        input: Some(semio_ui_layout::layout::WindowEngagementInput {
            id: Some("pane-engagement".into()),
            value: Some(String::new()),
            placeholder: None,
            disabled: None,
            on_change: verb("engagementInput"),
            on_submit: verb("engagementSubmit"),
            on_repeat_last: verb("engagementRepeatLast"),
            on_abort: verb("engagementAbort"),
        }),
        control: None,
        controls: None,
        status: None,
        possible_engagements: None,
        requested_utility: None,
    };
    let mut shell = actions_shell();
    shell.windows.window_engagements.insert("pane-top".into(), engagement(false));
    let node = shell.commands.build_window_search_ui("pane-top", &shell.prefs, &shell.windows, false, None).expect("the search body");
    let UiNode::Stack(stack) = &node else { panic!("🔎️ the search body is a stack") };
    let Some(UiNode::Input(input)) = stack.children.first() else { panic!("🔎️ the line is the body's first row") };
    assert_eq!(input.commit.is_some(), line["commitsOnBlur"].as_bool().expect("fixture commit rule"), "✍️ the line fires `Trigger::Change` on every keystroke, never only on blur");
    assert_eq!(input.on_change.action, "engagementInput", "✍️ `onChange` is the guest's own verb");
    assert_eq!(input.on_submit.as_ref().map(|action| action.action.as_str()), Some("engagementSubmit"), "⏎️ Enter carries `onSubmit`");
    assert_eq!(input.on_abort.as_ref().map(|action| action.action.as_str()), Some("engagementAbort"), "⎋️ Escape carries `onAbort`");
    assert_eq!(input.on_repeat_last.as_ref().map(|action| action.action.as_str()), Some("engagementRepeatLast"), "🔁️ an IDLE line carries `onRepeatLast`");

    let surface = window_search_surface_id("pane-top");
    let records = panel_ui_records(&surface, &node).expect("the search body projects");
    let record = records.iter().find(|record| record.key.as_str().ends_with("pane-engagement")).expect("the line's own record");
    let bound: Vec<String> = record.bindings.iter().map(|binding| format!("{:?}", binding.trigger).to_lowercase()).collect();
    for key in ["onChange", "onSubmit", "onAbort", "onRepeatLast"] {
        let trigger = line["triggers"][key].as_str().expect("fixture trigger name").to_lowercase();
        assert!(bound.contains(&trigger), "✍️ the published record binds no {key} ({trigger}) — got {bound:?}");
    }

    assert!(line["repeatLastOnlyWhenIdle"].as_bool().expect("fixture repeat rule"));
    shell.windows.window_engagements.insert("pane-top".into(), engagement(true));
    let node = shell.commands.build_window_search_ui("pane-top", &shell.prefs, &shell.windows, false, None).expect("the search body");
    let UiNode::Stack(stack) = &node else { panic!("stack") };
    let Some(UiNode::Input(input)) = stack.children.first() else { panic!("line") };
    assert!(input.on_repeat_last.is_none(), "🔁️ a live engagement session routes an empty line to submit, never to repeat-last");
    assert_eq!(input.on_submit.as_ref().map(|action| action.action.as_str()), Some("engagementSubmit"), "⏎️ and it keeps its submit");
}

/// 🧪️ Both renderers read the same catalogue input and command separation fixture.
#[test]
fn catalogue_windows_separate_idle_commands_from_running_value_input() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧫️fixtures/window-catalogue-input.json")).unwrap();
    let mut shell = actions_shell();
    let session = shell.docs.session.as_mut().expect("mounted app");
    session.app.scopes.window_catalogue = true;
    let template = semio_framework::clipboard_command_definitions().into_iter().next().unwrap();
    for row in fixture["commands"].as_array().unwrap() {
        let mut command = template.clone();
        let id = row["id"].as_str().unwrap().split('.').last().unwrap();
        let label = row["label"].as_str().unwrap().trim_end_matches('…');
        command.id = format!("fixture.{id}");
        command.label = LocalizedLabel::data(label);
        command.in_palette = true;
        command.args.clear();
        session.app.commands.push(command);
    }
    let source = |verb: &str| serde_json::json!({ "controllerId": "pane.controller", "action": verb });
    for case in fixture["states"].as_array().unwrap() {
        let active = case["active"].as_bool().unwrap();
        let engagement: WindowEngagement = serde_json::from_value(serde_json::json!({
            "sessionActive": active,
            "input": {
                "id": "pane-engagement", "onChange": source("engagementInput"), "onSubmit": source("engagementSubmit"),
                "onAbort": source("engagementAbort"), "onRepeatLast": source("engagementRepeatLast"),
            },
            "status": [{ "id": "engagement-step", "text": "Click or type the radius" }],
            "possibleEngagements": case["entries"].as_array().unwrap().iter().map(|row| {
                let mut row = row.clone();
                row["action"] = source("engagementChoose");
                row
            }).collect::<Vec<_>>(),
        })).unwrap();
        shell.windows.window_engagements.insert("pane-top".into(), engagement);
        let engagement = &shell.windows.window_engagements["pane-top"];
        let idle = shell.docs.idle_window_search_commands("pane-top", engagement, &shell.chrome, &shell.plugins, &shell.prefs);
        if let Some(rows) = idle.as_ref() {
            assert!(rows.iter().any(|row| row.label == "Save"));
            assert!(rows.iter().any(|row| row.id.ends_with(".fixture.measure") && row.label == "Line"));
            assert!(!rows.iter().any(|row| row.id.ends_with(".fixture.line") || row.id == "curve.line"));
        }
        let interaction = shell.windows.window_interaction_input("pane-top", true);
        assert_eq!(interaction.then_some("interaction"), case["expectedSurface"].as_str());
        let search_chip = semio_renderer_wgpu_shell_session::SessionCtx::of(&mut shell).window_pane_chips("pane-top")
            .iter().any(|(chip, _, _)| *chip == WindowPaneChip::Search);
        assert_eq!(search_chip, !active);
        shell.commands.search_possibles_open.insert("pane-top".into(), true);
        let node = shell.commands.build_window_search_ui("pane-top", &shell.prefs, &shell.windows, true, idle.as_deref()).unwrap();
        let UiNode::Stack(stack) = node else { panic!("catalogue input body") };
        let input = stack.children.iter().find_map(|node| match node { UiNode::Input(input) => Some(input), _ => None }).unwrap();
        let expected_submit = case["submit"].as_str().filter(|action| *action != "none");
        assert_eq!(input.on_submit.as_ref().map(|binding| binding.action.as_str()), expected_submit);
        assert_eq!(input.on_abort.as_ref().map(|binding| binding.action.as_str()), active.then_some("engagementAbort"));
        assert_eq!(input.on_change.action, if active { "engagementInput" } else { "setEngagementInput" });
        assert_eq!(input.on_repeat_last.is_some(), !active);
        assert_eq!(input.accessibility_label, active.then(|| semio_ui_declaration::ui::Label::data("Click or type the radius")));
        let visible_ids: Vec<&str> = stack.children.iter().filter_map(|node| match node { UiNode::Button(button) => button.id.as_deref(), _ => None }).collect();
        if active {
            assert_eq!(visible_ids, serde_json::from_value::<Vec<String>>(case["expectedRows"].clone()).unwrap());
        } else {
            assert!(visible_ids.iter().any(|id| id.ends_with(".fixture.save")));
            assert!(!visible_ids.iter().any(|id| id.ends_with(".fixture.line") || *id == "curve.line"));
        }
    }
}

/// 🌳️ **The form-header law (W14c item 4).** React's staged form is a `TreeDataSection`
/// (`action.category.<id>.form`) whose header is a collapsible BUTTON and whose rows carry their
/// editor as the row's own `control`. This renderer projected it as a `UiNode::Section`, and a
/// `Container(Section)` registers NO hit (`retained_hit_registration`, `📥️input/🦀️.rs:718`), so the
/// header had no pressable twin at all (`📓️w13b-actions-search-pane-bodies.md` §6 gap 5).
///
/// 🎛️ Every argument row is a `TreeItem` carrying its editor as a CHILD record, which is React's
/// `TreeDataItem.control`; the row keeps `action.<id>.arg.<argId>` and the editor keeps the bare
/// `def.id` React's `renderStagedArgControl` gives it.
///
/// ⚡️ React's section `actions` keep their own ids beside the form.
#[test]
fn the_staged_forms_category_header_registers_reacts_collapsible_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let form = &fixture["actionsPane"]["form"];
    let mut shell = actions_shell();
    shell.windows.action_panel_expanded.insert("pane-top".into(), "openAddObjectDialog".into());
    let surface = window_actions_surface_id("pane-top");
    let node = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").expect("a body");
    let records = panel_ui_records(&surface, &node).expect("the pane body projects");
    let section_id = form["sectionId"].as_str().expect("form section").replace("{category}", "create");
    let header = records.iter().find(|record| record.key.as_str().ends_with(&section_id)).unwrap_or_else(|| panic!("🌳️ the form header '{section_id}' is published"));
    assert!(matches!(header.component, ui_contract::Component::TreeSection(_)), "🌳️ React's form header is a collapsible tree section, not a plain container — only a `TreeSection` registers `section.chevron.<id>`");

    let row_id = form["argRowId"].as_str().expect("arg row").replace("{actionId}", "openAddObjectDialog").replace("{argId}", "kind");
    let row = records.iter().find(|record| record.key.as_str().ends_with(&row_id)).unwrap_or_else(|| panic!("🌳️ the '{row_id}' row is published"));
    assert!(matches!(row.component, ui_contract::Component::TreeItem(_)), "🌳️ a staged argument is a tree ROW");
    assert_eq!(row.children.len(), 1, "🎛️ and it carries exactly its editor");
    let editor = records.iter().find(|record| Some(record.id) == row.children.iter().next().copied()).expect("the row's editor record");
    assert!(matches!(editor.component, ui_contract::Component::Input(_)), "🎛️ a text argument edits through an input");
    assert!(editor.key.as_str().ends_with("/kind"), "🆔️ the editor keeps React's bare `def.id`: {}", editor.key.as_str());

    let segment = semio_framework::element_id_segment("pane-top");
    for expected in [
        form["executeId"].as_str().expect("execute").replace("{windowSegment}", &segment).replace("{actionId}", "openAddObjectDialog"),
        form["resetId"].as_str().expect("reset").replace("{windowSegment}", &segment).replace("{actionId}", "openAddObjectDialog"),
    ] {
        assert!(records.iter().any(|record| record.key.as_str().ends_with(&expected)), "⚡️ the form keeps React's '{expected}'");
    }
}

/// ⚖️ LAW (live fault F17): a press on an arg-carrying row moves only the shell's own pane state, so the SHELL republishes
/// the pane — no refresh pass is owed and none is asked for. The press publishes the body with the staged form, a staged
/// argument publishes the form again (its field reads the value, Execute resolves), and the second press publishes the
/// folded list it started from.
#[test]
fn a_press_on_an_arg_carrying_row_republishes_the_pane_with_its_staged_form() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let form = &fixture["actionsPane"]["form"];
    let mut shell = paired_pane_shell();
    let surface = window_actions_surface_id("pane-top");
    let published = |shell: &ShellState| shell.windows.window_measures_minted.get(&surface).map(|minted| minted.0).expect("the Actions pane is published");
    let mount = shell.windows.window_control_mounts.get("pane-top").unwrap().to_owned();
    let press = || ActionDescriptor { controller_id: "framework".into(), action: "setActionExpanded".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": "pane-top", "windowMount": mount, "action": "openAddObjectDialog" }) };
    let closed = published(&shell);
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(press())).expect("the row's own press");
    assert!(shell.docs.window_actions_documents.contains_key("pane-top") && shell.docs.window_actions_documents.contains_key("pane-perspective"), "every live pane keeps its document");
    let opened = published(&shell);
    assert_ne!(opened, closed, "the press republished the pane with no refresh pass");
    let execute = form["executeId"].as_str().expect("execute").replace("{windowSegment}", &semio_framework::element_id_segment("pane-top")).replace("{actionId}", "openAddObjectDialog");
    assert!(published_keys(&mut shell, "pane-top", false).iter().any(|key| key.ends_with(&execute)), "and the body it published carries the staged form");
    let form = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").unwrap();
    let records = semio_renderer_wgpu_shell_windows::panel_ui_scroll_records(&surface, &form).unwrap();
    assert!(matches!(records[0].layout, ui_contract::LayoutSpec::Scroll(_)));
    let section = records.iter().find_map(|record| match &record.component {
        ui_contract::Component::TreeSection(section) if record.key.as_str().ends_with(".form") => Some(section),
        _ => None,
    }).expect("expanded action publishes a section");
    assert_eq!(section.default_open, Some(true));
    let toolbar = records.iter().find(|record| Some(record.id) == section.header_toolbar).expect("staged controls publish inside the header");
    assert!(matches!(&toolbar.layout, ui_contract::LayoutSpec::Stack(stack) if stack.axis == ui_contract::Axis::Horizontal && stack.gap == ui_contract::SpaceToken::None));
    assert_eq!(toolbar.children.len(), 2);
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(ActionDescriptor { controller_id: "framework".into(), action: "stageActionArg".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": "pane-top", "windowMount": mount, "action": "openAddObjectDialog", "arg": "kind", "value": "beam" }) })).expect("a staged argument");
    assert_ne!(published(&shell), opened, "a staged argument republishes the form");
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(ActionDescriptor { controller_id: "framework".into(), action: "resetActionArgs".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": "pane-top", "windowMount": mount, "action": "openAddObjectDialog" }) })).expect("a reset");
    assert_eq!(published(&shell), opened, "a reset republishes the untouched form");
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(press())).expect("the second press folds the form");
    assert_eq!(published(&shell), closed, "the second press republishes the folded list");
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("the pane documents retire");
}

#[test]
fn reopened_pane_rejects_retained_action_and_utility_controls() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = actions_shell();
    let window = "pane-top";
    let action_id = "openAddObjectDialog";
    let stage = |mount| ActionDescriptor {
        controller_id: "framework".into(), action: "stageActionArg".into(),
        args: semio_renderer_wgpu_host_base::action_args_json!({ "window": window, "windowMount": mount, "action": action_id, "arg": "kind", "value": "beam" }),
    };
    let utility = |shell: &ShellState| {
        let session = shell.docs.session.as_ref().unwrap();
        shell.dock.derive_window_utility_nodes(session, window, &shell.prefs, &shell.windows)
            .into_iter().find_map(|node| match node {
                semio_ui_declaration::utilities::UtilityNode::Toggle { id, on_change, .. } if id == "pane.brush" => Some(on_change),
                _ => None,
            }).expect("fixture brush")
    };
    let old_mount = shell.windows.window_control_mounts.get(window).unwrap().to_owned();
    let old_utility = utility(&shell);
    let sibling_mount = shell.windows.window_control_mounts.get("pane-perspective").unwrap().to_owned();
    SessionCtx::of(&mut shell).retire_window_controls(window);
    SessionCtx::of(&mut shell).sync_dock();
    let new_mount = shell.windows.window_control_mounts.get(window).unwrap().to_owned();
    assert_ne!(old_mount, new_mount);
    assert_eq!(shell.windows.window_control_mounts.get("pane-perspective"), Some(sibling_mount.as_str()));

    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(stage(old_mount.as_str()))).unwrap();
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(old_utility)).unwrap();
    assert!(shell.commands.staged_map_for(window, action_id).is_empty());
    assert_eq!(shell.windows.active_utility_for_window(window), None);

    let new_utility = utility(&shell);
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(stage(new_mount.as_str()))).unwrap();
    let error = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(new_utility)).unwrap_err();
    assert_eq!(error, "action program missing");
    assert_eq!(shell.commands.staged_map_for(window, action_id)["kind"], "beam");
    assert_eq!(shell.windows.active_utility_for_window(window), Some("pane.brush"));
}

#[test]
fn retain_draft_only_for_the_same_window_input() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    for row in fixture["draftIdentity"].as_array().unwrap() {
        let mut shell = actions_shell();
        let mut faults = Vec::new();
        let install = |shell: &mut ShellState, faults: &mut Vec<_>, id: Option<&str>, active: bool, sequence| {
            let input = id.map(|id| serde_json::json!({"id": id, "value": ""}));
            let section = serde_json::json!({
                "pane-top": {"input": input, "sessionActive": active},
                "pane-perspective": {"input": {"id": "independent", "value": ""}}
            });
            shell.windows.install_window_engagements_section(
                engagements_section_document(&section, sequence), &["pane-top", "pane-perspective"], faults, &mut shell.docs,
            ).unwrap();
        };
        install(&mut shell, &mut faults, row["before"].as_str(), row["wasRunning"] == true, 45);
        shell.windows.engagement_inputs.insert("pane-top".into(), "edited".into());
        shell.windows.engagement_inputs.insert("pane-perspective".into(), "other".into());
        install(&mut shell, &mut faults, row["after"].as_str(), row["running"] == true, 46);
        assert!(faults.is_empty());
        assert_eq!(shell.windows.engagement_inputs.get("pane-top").map(String::as_str), row["keepsDraft"].as_bool().unwrap().then_some("edited"));
        assert_eq!(shell.windows.engagement_inputs.get("pane-perspective").map(String::as_str), Some("other"));
    }
}

fn value_row_engagement(fixture: &Value, case: &Value) -> WindowEngagement {
    let verb = |action: &str| Some(ActionDescriptor { controller_id: "pane.controller".into(), action: action.into(), args: None });
    let line = case["line"].as_str().expect("line state");
    WindowEngagement {
        session_active: Some(true),
        options: Some(vec![semio_ui_layout::layout::WindowEngagementOption {
            id: fixture["optionId"].as_str().expect("option id").into(),
            label: Some("Angle".into()),
            icon_id: None,
            pressed: Some(false),
            disabled: case["optionDisabled"].as_bool(),
            action: case["optionHasAction"].as_bool().expect("option action").then(|| verb("markValue")).flatten(),
        }]),
        input: (line != "absent").then(|| semio_ui_layout::layout::WindowEngagementInput {
            id: fixture["lineId"].as_str().map(Into::into),
            value: Some(String::new()),
            placeholder: None,
            disabled: Some(line == "disabled"),
            on_change: verb("engagementInput"),
            on_submit: verb("engagementSubmit"),
            on_repeat_last: None,
            on_abort: verb("engagementAbort"),
        }),
        control: None,
        controls: None,
        status: None,
        possible_engagements: Some(vec![semio_ui_layout::layout::WindowEngagementPossible { id: "angle".into(), label: "Angle".into(), detail: None, shortcut: case["shortcut"].as_str().map(Into::into), action: verb("markValue") }]),
        requested_utility: None,
    }
}

#[test]
fn a_pressed_option_focuses_the_action_line_by_reacts_rule() {
    let fixture = pane_fixture();
    let rule = &fixture["actionLineFocus"];
    for case in rule["cases"].as_array().expect("focus cases") {
        let focuses = engagement_option_focuses_line(&value_row_engagement(rule, case), case["pressed"].as_str().expect("pressed control"));
        assert_eq!(focuses, case["focusesLine"].as_bool().expect("expectation"), "{}", case["name"]);
    }
}

#[test]
fn a_physical_press_on_a_value_row_puts_the_keyboard_into_the_action_line() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let rule = &fixture["actionLineFocus"];
    let mut shell = actions_shell();
    shell.windows.window_engagements.insert("pane-top".into(), value_row_engagement(rule, &rule["cases"][0]));
    SessionCtx::of(&mut shell).sync_dock_tabs();
    for chip in [WindowPaneChip::Actions, WindowPaneChip::Search] {
        shell.dock.toggle_window_pane_chip("pane-top", chip, &shell.surfaces, &mut shell.docs, &mut shell.windows, false).expect("pane unfolds");
    }
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&["pane-top".into(), "pane-perspective".into()], &mut faults).expect("panes publish");
    assert!(faults.is_empty(), "pane publication is fault-free: {faults:?}");
    let mut caller = pane_turns();
    let mut input = InputState::<ActionDescriptor>::default();
    let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
    let option = rule["optionId"].as_str().expect("option id");
    let hit = input.hits().iter().find(|hit| hit.kind == HitKind::Toggle && hit.control_id.as_deref().is_some_and(|control| control.ends_with(option))).expect("the value row is published").clone();
    let point = (hit.rect.x + hit.rect.w * 0.5, hit.rect.y + hit.rect.h * 0.5);
    let _ = semio_renderer_wgpu_frame_actions::collect_fixture_actions(&mut input);
    for down in [true, false] {
        semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(point.0, point.1, down, 0, &mut input, &Theme::light())).expect("value row press routes");
    }
    let names = |input: &mut InputState<ActionDescriptor>| semio_renderer_wgpu_frame_actions::collect_fixture_actions(input).into_iter().map(|action| action.action).collect::<Vec<_>>();
    assert_eq!(names(&mut input), ["markValue"], "the row still marks its value");
    assert_eq!(SessionCtx::of(&mut shell).retained_keyboard_focus().map(|(surface, _)| surface), Some(window_search_surface_id("pane-top")), "the keyboard moved into the action line");
    semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_keyboard_async(KeyAction::Char("3".into()), &PointerModifiers::default(), &mut input)).expect("typed digit");
    assert_eq!(names(&mut input), ["engagementInput"], "a digit is typed into the line");
    let line = PointerCtx::of(&mut shell).action_line("pane-top").expect("the published line");
    assert_eq!((line.focused, line.text.as_str()), (true, "3"), "the line shows what was typed");

    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("pane owners retire");
    shell.docs.drain_retained_document_arenas();
    caller.finish();
}

#[test]
fn space_completion_and_option_text_follow_reacts_line_rules() {
    let fixture = pane_fixture();
    let rules = &fixture["lineKeys"];
    for case in rules["space"].as_array().expect("space cases") {
        let draft = case["draft"].as_str().expect("draft");
        let confirms = search_space_confirms_line(draft, case["sessionActive"].as_bool().expect("session"), case["keyed"].as_bool().expect("keyed"));
        assert_eq!(confirms, case["confirms"].as_bool().expect("expectation"), "space on {draft:?}");
    }
    let possibles: Vec<semio_ui_layout::layout::WindowEngagementPossible> = rules["possibles"].as_array().expect("possibles").iter().map(|row| semio_ui_layout::layout::WindowEngagementPossible { id: row["id"].as_str().expect("id").into(), label: row["label"].as_str().expect("label").into(), detail: None, shortcut: None, action: None }).collect();
    for case in rules["completion"].as_array().expect("completion cases") {
        let query = case["query"].as_str().expect("query");
        let matches = filter_search_possibles(query, &possibles);
        let completed = search_inline_completion(query, &matches, case["highlighted"].as_u64().expect("highlight") as usize);
        assert_eq!(completed.as_deref(), case["completes"].as_str(), "completion of {query:?}");
    }
    for case in rules["optionText"].as_array().expect("option text cases") {
        let option = semio_ui_layout::layout::WindowEngagementOption {
            id: case["id"].as_str().expect("id").into(),
            label: case["label"].as_str().map(Into::into),
            icon_id: case["icon"].as_bool().expect("icon").then_some(semio_ui_layout::IconName::CircleDot),
            pressed: None,
            disabled: None,
            action: None,
        };
        assert_eq!(engagement_option_text(&option).as_deref(), case["text"].as_str(), "{case}");
    }
}

fn value_row_shell(unfold_search: bool, caller: &mut semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1, input: &mut InputState<ActionDescriptor>) -> ShellState {
    let fixture = pane_fixture();
    let rule = &fixture["actionLineFocus"];
    let mut shell = actions_shell();
    shell.windows.window_engagements.insert("pane-top".into(), value_row_engagement(rule, &rule["cases"][0]));
    SessionCtx::of(&mut shell).sync_dock_tabs();
    for chip in [WindowPaneChip::Actions, WindowPaneChip::Search].into_iter().take(if unfold_search { 2 } else { 1 }) {
        shell.dock.toggle_window_pane_chip("pane-top", chip, &shell.surfaces, &mut shell.docs, &mut shell.windows, false).expect("pane unfolds");
    }
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&["pane-top".into(), "pane-perspective".into()], &mut faults).expect("panes publish");
    let _ = publish_dense_actions_chrome(caller, &mut shell, input);
    let option = rule["optionId"].as_str().expect("option id");
    let hit = input.hits().iter().find(|hit| hit.kind == HitKind::Toggle && hit.control_id.as_deref().is_some_and(|control| control.ends_with(option))).expect("the value row is published").clone();
    let point = (hit.rect.x + hit.rect.w * 0.5, hit.rect.y + hit.rect.h * 0.5);
    for down in [true, false] {
        semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(point.0, point.1, down, 0, input, &Theme::light())).expect("value row press routes");
    }
    let _ = semio_renderer_wgpu_frame_actions::collect_fixture_actions(input);
    shell
}

fn retire_value_row_shell(mut shell: ShellState, caller: semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1) {
    let mut faults = Vec::new();
    WindowActionsCtx::of(&mut shell).refresh_window_action_panes(&[], &mut faults).expect("pane owners retire");
    shell.docs.drain_retained_document_arenas();
    caller.finish();
}

#[test]
fn space_submission_keeps_the_hosted_engagement_program() {
    let mut shell = actions_shell();
    let primary = shell.docs.session.as_mut().unwrap();
    primary.app.tools = vec![semio_framework::ToolDefinition { id: "paintBrush".into(), label: LocalizedLabel::data("Brush"), icon_id: "pencil".into(), keys: None, run: None }];
    primary.view_state.active_tool_id = None;
    let mut guest = primary.clone();
    guest.instance_id += 1;
    guest.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "guest::pane".into(), window_kind_id: primary.app.window_kinds.first().id.clone() }];
    let controller = guest.app.controller_id.clone();
    shell.docs.replace_spawned_session(Some(guest));
    shell.plugins.space_mode = true;
    shell.windows.active_window_id = Some("guest::pane".into());
    shell.windows.window_engagements.insert("guest::pane".into(), WindowEngagement {
        session_active: Some(true), options: None,
        input: Some(semio_ui_layout::layout::WindowEngagementInput {
            id: Some("line".into()), value: Some("run".into()), placeholder: None, disabled: None, on_change: None,
            on_submit: Some(ActionDescriptor { controller_id: controller, action: semio_framework::SET_ACTIVE_TOOL_ACTION_ID.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": "paintBrush" }) }),
            on_repeat_last: None, on_abort: None,
        }),
        control: None, controls: None, status: None, possible_engagements: None, requested_utility: None,
    });
    let mut input = InputState::<ActionDescriptor>::default();
    let result = semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_space_press(&PointerModifiers::default(), &mut input));
    assert!(result.is_ok() || result.as_ref().err().map(String::as_str) == Some("action program missing"), "{result:?}");
    assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id, None);
    assert_eq!(shell.docs.spawned_session.as_ref().unwrap().view_state.active_tool_id.as_deref(), Some("paintBrush"));
}

#[test]
fn the_focused_action_line_empties_on_enter_and_takes_space_after_a_name() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut caller = pane_turns();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut shell = value_row_shell(true, &mut caller, &mut input);
    let modifiers = PointerModifiers::default();
    let type_key = |shell: &mut ShellState, input: &mut InputState<ActionDescriptor>, key: KeyAction| semio_framework_async::block_on(PointerCtx::of(shell).handle_keyboard_async(key, &modifiers, input)).expect("typed key");
    let shown = |shell: &mut ShellState| PointerCtx::of(shell).action_line("pane-top").expect("the published line").text;
    for key in ["3", "0"] {
        type_key(&mut shell, &mut input, KeyAction::Char(key.into()));
    }
    type_key(&mut shell, &mut input, KeyAction::Enter);
    assert_eq!(shown(&mut shell), "", "the submitted text leaves the line");
    for key in ["h", "i"] {
        type_key(&mut shell, &mut input, KeyAction::Char(key.into()));
    }
    let _ = semio_renderer_wgpu_frame_actions::collect_fixture_actions(&mut input);
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_space_press(&modifiers, &mut input)).expect("space"), "the line takes the space");
    assert_eq!(shown(&mut shell), "hi ", "a name is followed by its space");
    retire_value_row_shell(shell, caller);
}

#[test]
fn a_pressed_value_row_unfolds_a_folded_search_pane_and_focuses_its_line() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut caller = pane_turns();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut shell = value_row_shell(false, &mut caller, &mut input);
    assert!(!shell.windows.window_search_folded("pane-top"), "the press unfolds the Search pane");
    let _ = publish_dense_actions_chrome(&mut caller, &mut shell, &mut input);
    assert_eq!(SessionCtx::of(&mut shell).retained_keyboard_focus().map(|(surface, _)| surface), Some(window_search_surface_id("pane-top")), "the next presented frame focuses the line");
    retire_value_row_shell(shell, caller);
}

#[test]
fn an_emptied_focused_line_aborts_on_escape_and_a_submit_drops_the_shell_held_draft() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut caller = pane_turns();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut shell = value_row_shell(true, &mut caller, &mut input);
    let modifiers = PointerModifiers::default();
    let type_key = |shell: &mut ShellState, input: &mut InputState<ActionDescriptor>, key: KeyAction| semio_framework_async::block_on(PointerCtx::of(shell).handle_keyboard_async(key, &modifiers, input)).expect("typed key");
    let names = |input: &mut InputState<ActionDescriptor>| semio_renderer_wgpu_frame_actions::collect_fixture_actions(input).into_iter().map(|action| action.action).collect::<Vec<_>>();
    type_key(&mut shell, &mut input, KeyAction::Char("3".into()));
    shell.windows.engagement_inputs.insert("pane-top".into(), "3".into());
    type_key(&mut shell, &mut input, KeyAction::Backspace);
    let _ = names(&mut input);
    type_key(&mut shell, &mut input, KeyAction::Escape);
    assert_eq!(names(&mut input), ["engagementAbort"], "the emptied field wins over the older draft");

    for key in ["3", "0"] {
        type_key(&mut shell, &mut input, KeyAction::Char(key.into()));
    }
    let late = ["framework", "setEngagementInput", "window", "pane-top", "value", "30"].iter().map(|text| text.len()).sum();
    input
        .publish_action("framework", "setEngagementInput", late, |builder, _| {
            builder.begin_object(None)?;
            builder.string(Some("window"), "pane-top")?;
            builder.string(Some("value"), "30")?;
            builder.end_container()
        })
        .expect("a draft change still queued when Enter arrives");
    type_key(&mut shell, &mut input, KeyAction::Enter);
    for action in semio_renderer_wgpu_frame_actions::collect_fixture_actions(&mut input).into_iter().filter(|action| action.controller_id == "framework") {
        semio_framework_async::block_on(PointerCtx::of(&mut shell).as_actions().dispatch_action(action)).expect("queued shell action");
    }
    assert_eq!(shell.windows.engagement_inputs.get("pane-top"), None, "a submitted draft is gone");
    assert_eq!(PointerCtx::of(&mut shell).action_line("pane-top").expect("the published line").text, "", "and it does not come back");
    retire_value_row_shell(shell, caller);
}

#[test]
fn fixed_stage_without_native_frontier_has_no_enabled_action_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = actions_shell();
    let session = shell.docs.session.as_mut().unwrap();
    let action = session.app.window_kinds.first_mut().actions.iter_mut().find(|action| action.id == "openAddObjectDialog").unwrap();
    let mut staging = action.clone().with_staging("framework.action.form").staging.unwrap();
    staging.revision_policy = Some(serde_json::from_value(serde_json::json!("fixed")).unwrap());
    action.staging = Some(staging);
    let node = WindowActionsCtx::of(&mut shell).build_window_actions_ui("pane-top").unwrap();
    let UiNode::Stack(stack) = &node else { panic!("expected action pane") };
    let row = stack.children.iter().filter_map(|child| if let UiNode::Tree(tree) = child { Some(tree) } else { None }).flat_map(|tree| tree.sections.iter()).flat_map(|section| section.items.iter()).find(|item| item.id == "action.openAddObjectDialog").unwrap();
    assert!(matches!(row.presence.state, semio_ui_layout::layout::UiState::Disabled));
    assert!(row.action.is_none());
    shell.commands.stage_arg("pane-top", "openAddObjectDialog", "kind", Value::String("slab".into()));
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).execute_staged_action("pane-top", "openAddObjectDialog"))
        .expect("fixed-revision form stays unavailable through the direct execute path");
    let session = shell.docs.session.as_mut().unwrap();
    session.app.window_kinds.first_mut().actions.iter_mut().find(|action| action.id == "openAddObjectDialog").unwrap().staging = None;
    shell.commands.stage_arg("main", "openAddObjectDialog", "kind", Value::String("slab".into()));
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).execute_staged_action("main", "openAddObjectDialog"))
        .expect("a window kind without a matching mounted pane cannot execute");
}

#[test]
fn shared_search_only_offers_idle_declared_peer_tools_by_id() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧫️fixtures/window-search.json")).unwrap();
    let tools = fixture["tools"].as_array().unwrap().iter().map(|tool| tool["value"].as_str().unwrap()).collect();
    let rows = |source: &Value, active: bool| -> WindowEngagement {
        let options = source.as_array().unwrap().iter().map(|row| serde_json::json!({
            "id": row["id"], "label": row["label"], "action": { "controllerId": "cad", "action": "choose" }
        })).collect::<Vec<_>>();
        serde_json::from_value(serde_json::json!({"sessionActive": active, "possibleEngagements": options})).unwrap()
    };
    let own = rows(&serde_json::json!([fixture["mixed"][0]]), false);
    let peer = rows(&fixture["mixed"], false);
    let busy = rows(&fixture["mixed"], true);
    let offers = semio_renderer_wgpu_shell_window_actions::window_peer_tools(&own, &tools, [("busy", &busy), ("second", &peer), ("third", &peer)]);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].0, "second");
    assert_eq!(format!("tool.{}", offers[0].1.id), fixture["visible"][3].as_str().unwrap());
    assert!(semio_renderer_wgpu_shell_window_actions::window_peer_tools(&busy, &tools, [("second", &peer)]).is_empty());
}

#[test]
fn idle_window_search_binds_actions_to_the_live_pane_and_retires_them_during_interaction() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = actions_shell();
    let input: WindowEngagement = serde_json::from_value(serde_json::json!({ "input": { "id": "find" } })).unwrap();
    shell.windows.window_engagements.insert("pane-top".into(), input.clone());
    shell.windows.window_engagements.insert("pane-perspective".into(), input);
    let select = |shell: &mut ShellState, window: &str| {
        let (_, choices) = WindowActionsCtx::of(shell).window_search_options(window);
        let rows = choices.unwrap();
        assert!(!rows.iter().any(|entry| entry.id == "window-action.worldPointerDown"));
        rows.into_iter().find(|row| row.id == "window-action.openAddObjectDialog").unwrap().action.unwrap()
    };
    let stale = select(&mut shell, "pane-top");
    let other = select(&mut shell, "pane-perspective");
    assert_ne!(stale, other);
    shell.windows.window_engagements.get_mut("pane-top").unwrap().session_active = Some(true);
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(stale)).unwrap();
    assert!(!shell.windows.action_panel_expanded.contains_key("pane-top"));
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(other)).unwrap();
    assert_eq!(shell.windows.action_panel_expanded.get("pane-perspective").map(String::as_str), Some("openAddObjectDialog"));
}

#[test]
fn confirmation_tracks_the_chosen_tool_and_preserves_command_spaces() {
    use semio_renderer_wgpu_shell_commands::{SearchChoice, search_confirmed_index};
    use semio_ui_layout::layout::WindowEngagementPossible;
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/confirmation.json")).unwrap();
    let options: Vec<WindowEngagementPossible> = fixture["rows"].as_array().unwrap().iter().map(|row| WindowEngagementPossible {
        id: row["id"].as_str().unwrap().into(), label: row["label"].as_str().unwrap().into(), detail: None, shortcut: None,
        action: row["verb"].as_str().map(|verb| ActionDescriptor { controller_id: "framework".into(), action: verb.into(), args: None }),
    }).collect();
    for (index, row) in options.iter().enumerate() {
        assert_eq!(semio_renderer_wgpu_shell_commands::search_row_label(row), fixture["labels"][index].as_str().unwrap());
    }
    for case in fixture["filters"].as_array().unwrap() {
        let matches = filter_search_possibles(case["draft"].as_str().unwrap(), &options);
        let expected = case["order"].as_array().unwrap().iter().map(|index| options[index.as_u64().unwrap() as usize].id.as_str()).collect::<Vec<_>>();
        assert_eq!(matches.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), expected, "{case}");
    }
    for case in fixture["cases"].as_array().unwrap() {
        let rows: Vec<_> = case["order"].as_array().unwrap().iter().map(|index| options[index.as_u64().unwrap() as usize].clone()).collect();
        let draft = case["draft"].as_str().unwrap();
        let choice = case["choice"].as_str().map(|id| SearchChoice::new(case["query"].as_str().unwrap(), id));
        let chosen = choice.and_then(|choice| choice.index(draft, rows.iter()));
        assert_eq!(chosen.unwrap_or(0), case["active"].as_u64().unwrap() as usize);
        for key in ["enter", "space"] {
            let confirmed = search_confirmed_index(draft, &rows, chosen, key == "space" && case["open"] != true);
            assert_eq!(confirmed.map(|i| rows[i].id.as_str()), case[key].as_str(), "{case} {key}");
        }
    }
}

#[test]
fn action_rows_and_interaction_share_the_embedded_window() {
    use semio_renderer_wgpu_shell_window_actions::{window_actions_above_interaction, window_interaction_rect};
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🪟️window-panes/🧪️tests/🗂️catalogue/rail.json")).unwrap();
    let theme = Theme::light();
    for size in fixture["interaction"]["paneSizes"].as_array().unwrap() {
        let body = Rect::new(13.0, 27.0, size[0].as_f64().unwrap() as f32, size[1].as_f64().unwrap() as f32);
        let line = window_interaction_rect(&theme, body, body.h);
        let actions = window_actions_above_interaction(&theme, body, body.h, line);
        assert!(line.h > 0.0 && actions.h > 0.0);
        assert_eq!(line.x + line.w * 0.5, body.x + body.w * 0.5);
        assert!(line.x >= body.x && line.x + line.w <= body.x + body.w);
        assert_eq!(line.y + line.h, body.y + body.h - theme.control_height);
        assert_eq!(actions.y + actions.h, line.y);
    }
}

#[test]
fn utility_focus_follows_only_the_activated_page_in_its_own_window() {
    use semio_renderer_wgpu_shell_windows::WindowState;
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🪟️window-panes/🧪️tests/🗂️catalogue/rail.json")).unwrap();
    for case in fixture["utilityFocus"].as_array().unwrap() {
        let mut focus = case["focus"].as_str().map(str::to_owned);
        let before = focus.clone();
        let start = case["start"].as_u64().unwrap() as usize;
        WindowState::focus_utility_page(&mut focus, case["window"].as_str().unwrap(), start, "new-first");
        let expected = if case["transfer"] == true { Some("new-first") } else { before.as_deref() };
        assert_eq!(focus.as_deref(), expected, "{case}");
    }
}
