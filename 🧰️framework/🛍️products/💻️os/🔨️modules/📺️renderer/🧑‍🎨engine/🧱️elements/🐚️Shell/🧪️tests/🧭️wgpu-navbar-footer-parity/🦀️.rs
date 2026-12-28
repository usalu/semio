//! 🧭️ LAWS: packet W6a's five chrome-parity rules — every painted chip is hit-testable, the navbar
//! centre reads React's humanised title (and its role badge, and its role chips' chords), the footer
//! reads React's composition in React's order, and the app's introduction survives the manifest this
//! renderer loads.
//!
//! Oracles: `🐚️Shell/🧫️fixtures/🪟️window-pane-chrome/🔣️.json` (extended with the footer order measured
//! off React's DOM in `📓️w3b-chip-text-and-footer-dock.md` §3), React's own
//! `🛠️ShellHelpers/🟦️.tsx`/`🏛️ShellHost/🟦️.tsx` sources, and the puzzle plugin's authored descriptor.

use semio_renderer_wgpu_fixtures::shell::{split_pane_shell, test_app};
use super::*;
use semio_ui_wgpu_input::InputState;

/// 🌳️ `…/🧑‍🎨engine` — the same derivation `🌓️appearance-tour-and-footer-pills/🦀️.rs` uses.
fn engine_root() -> std::path::PathBuf {
    semio_renderer_wgpu_test_support::engine_root()
}

fn repo_root() -> std::path::PathBuf {
    engine_root().join("../../../../../..").canonicalize().expect("repo root")
}

#[test]
fn explicit_window_titles_follow_the_live_session_owner() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/🌐️instance-title/🔣️.json")).unwrap();
    let mut shell = split_pane_shell();
    for owner in fixture["owners"].as_array().unwrap() {
        let session = shell.docs.session.as_mut().unwrap();
        session.plugin_id = owner["pluginId"].as_str().unwrap().into();
        session.instance_id = owner["instanceId"].as_u64().unwrap() as u32;
        session.app.id = owner["appId"].as_str().unwrap().into();
        assert_eq!(shell.windows.window_title_override("pane-top", &shell.docs), None);
        SessionCtx::of(&mut shell).sync_dock();
        assert!(shell.windows.window_title_overrides.is_empty());
        assert!(shell.dock.apply_window_title_host_command("pane-top", fixture["explicitBaseTitle"].as_str().unwrap(), &shell.docs, &mut shell.windows));
        SessionCtx::of(&mut shell).sync_dock();
        assert_eq!(shell.windows.window_title_override("pane-top", &shell.docs), fixture["explicitBaseTitle"].as_str());
        assert_eq!(shell.windows.window_title_override("pane-perspective", &shell.docs), None);
    }
    shell.docs.session = None;
    SessionCtx::of(&mut shell).sync_dock();
    assert!(shell.windows.window_title_overrides.is_empty());
}

fn chrome_geometry_fixture() -> Value {
    let path = repo_root().join("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🔝️navbar-centered-band/🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))).expect("navbar centered-band fixture")
}

fn hub_projection_fixture() -> Value {
    let path = engine_root().join("🧪️tests/🧫️fixtures/🔗️hub-projection/🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))).expect("hub projection fixture")
}

/// 🌍️ A pane that hosts a world surface, so the Projection chip mounts at all.
fn world_pane_shell() -> ShellState {
    let mut shell = split_pane_shell();
    let _ = shell.surfaces.world3d_states.try_insert("pane-top".into(), World3dState::new("pane-top".into(), "pane.controller".into()));
    shell.surfaces.world3d_window_ids.insert("pane-top".into(), "pane-top".into());
    shell
}

/// 🎯️ A chip's hit row is DEFERRED to `pane_overlay_hits` and registered after the panels
/// (`ShellChromeFramePhase::PaneOverlayHits`), so the pane's own overlay outranks a panel floating
/// over it — the ledger this reads is the one that walk drains.
fn paint_pane_chips(mut shell: &mut ShellState, theme: &Theme, window: Rect) -> Vec<String> {
    let mut input = InputState::<ActionDescriptor>::default();
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut cursor = ShellChromeChildCursor::default();
    for _ in 0..8192 {
        if OverlaysViewCtx::of(&mut shell).paint_window_pane_chips_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, theme, "pane-top", window) {
            break;
        }
    }
    let _ = input.staged_hits();
    shell.input.pane_overlay_hits.iter().filter_map(|hit| hit.control_id.clone()).collect()
}

//#region 🎯️HitTargetLaw

/// 🎯️ **The hit-target law.** EVERY chip a pane paints is registered in the hit ledger — the ledger
/// the shell publishes to `dumpChrome` and the one `hit_at` walks — unless the fixture itself says
/// that chip may lose its body and be disabled.
///
/// 🩸️ This is `📓️audit-visual-parity-puzzle3d.md` §3's P0: `Projection` painted a bordered pill at
/// the pane's bottom-right with the same fill and border every sibling chip has, and appeared in NONE
/// of the 43 rows a live `dumpChrome` returned, because `window_pane_chips` mounted it permanently
/// disabled and `paint_window_pane_chips_step` registers no hit for a disabled chip. React never
/// disables it: `WorldOrbitProjectionSwitchPane` passes no `toggleDisabled` and is handed a spec
/// SYNTHESISED from the camera when the camera carries none.
#[test]
fn every_painted_pane_chip_registers_a_hit_target() {
    let theme = Theme::light();
    let window = Rect::new(0.0, 0.0, 800.0, 600.0);
    let mut shell = world_pane_shell();
    shell.docs.window_measures_documents.clear();
    let mounted = SessionCtx::of(&mut shell).window_pane_chips("pane-top");
    assert!(mounted.iter().any(|(chip, _, _)| *chip == WindowPaneChip::Projection), "🎯️ a world pane mounts the Projection chip");
    let ids = paint_pane_chips(&mut shell, &theme, window);
    for (chip, folded, disabled) in &mounted {
        let control_id = chip.control_id("pane-top", *folded);
        if *disabled {
            assert!(!ids.contains(&control_id), "🎯️ a DISABLED chip registers nothing: {control_id}");
            continue;
        }
        assert!(ids.contains(&control_id), "🎯️ {chip:?} is painted, so it must be hit-testable — registered ids: {ids:?}");
    }
    assert!(ids.contains(&"framework.worldOrbit.projection.paneTop.pane.fold".to_string()), "🎯️ the Projection chip wears React's own pane id, `world3dProjectionPaneElementId` + `…pane.fold`: {ids:?}");
}

/// 🔀️ **The projection-fold law.** Pressing the chip flips THAT pane's own fold and nothing else —
/// React's `onFoldToggle={() => setFolded((value) => !value)}` on a pane-local `useState`, with ONE
/// control id on both sides of the fold (`Pane`'s `chromeToggleId = toggleId ?? childElementId(id,
/// "pane", "fold")`). Unfolded, the pane paints React's whole template taxonomy, and choosing a row
/// moves the chip's own icon, which is where React shows the live spec too.
#[test]
fn the_projection_chip_folds_its_own_pane_and_switches_its_template() {
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 1);
    caller.own_surface(&window_projection_surface_id("pane-top"));
    let theme = Theme::light();
    let window = Rect::new(0.0, 0.0, 800.0, 600.0);
    let mut shell = world_pane_shell();
    let press_chip = |mut shell: &mut ShellState, control_id: String| {
        let hit = HitTarget { rect: Rect::new(0.0, 0.0, 10.0, 10.0), event: None, control_id: Some(control_id), kind: HitKind::Toggle, drag_axis: None, drag_data: None };
        assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_shell_hit(&hit, &InputState::<ActionDescriptor>::default())).expect("a projection press never errors"), "🔀️ the shell claims its own projection chip");
    };
    let select = |mut shell: &mut ShellState, template_id: &str| {
        semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(ActionDescriptor {
            controller_id: "framework".into(),
            action: "setWorldProjectionTemplate".into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({ "windowId": "pane-top", "templateId": template_id }),
        }))
        .expect("a retained Projection Tree action never errors");
    };
    assert!(shell.windows.projection_pane_folded("pane-top"), "🔀️ React's pane starts folded");
    assert_eq!(WindowPaneChip::Projection.control_id("pane-top", true), WindowPaneChip::Projection.control_id("pane-top", false), "🔀️ React derives ONE toggle id, never a fold-direction pair");

    let mut rows = |mut shell: &mut ShellState| {
        let mut input = InputState::<ActionDescriptor>::default();
        let mut draw = DrawList::default();
        let mut atlas = FontAtlas::builtin();
        let icons = IconAtlas::default();
        let mut cursor = ShellChromeChildCursor::default();
        let mut overlay = DrawList::default();
        let mut overlay = Some(&mut overlay);
        let mut world_resources = infinite_world::world::World3dBuildContext::new(infinite_world::world::WorldCursorWakeAuthority::new());
        for _ in 0..1_usize << 24 {
            if caller.turn_funded(1 << 20, |cx|ChromeViewCtx::of(&mut shell).paint_window_projection_step(&mut cursor, &mut draw, &mut overlay, &mut atlas, &icons, &mut input, &theme, "pane-top", window, &mut world_resources, cx)) {
                break;
            }
        }
        let ids = input
            .staged_hits()
            .iter()
            .filter_map(|hit| hit.control_id.clone())
            .filter(|id| id.starts_with("tree.label.") && id.contains(WORLD_PROJECTION_PANE_PARENT))
            .collect::<Vec<_>>();
        caller.retire_world(&mut world_resources);
        ids
    };
    assert!(rows(&mut shell).is_empty(), "🔀️ a folded projection pane paints no body");

    press_chip(&mut shell, WindowPaneChip::Projection.control_id("pane-top", true));
    assert!(!shell.windows.projection_pane_folded("pane-top"), "🔀️ the press unfolds this pane");
    assert!(shell.windows.projection_pane_folded("pane-perspective"), "🔀️ and leaves its sibling alone");
    let painted = rows(&mut shell);
    assert_eq!(painted.len(), WORLD_PROJECTION_TEMPLATES.len(), "🔀️ the unfolded pane paints React's whole taxonomy: {painted:?}");
    assert!(painted.first().is_some_and(|row| row.ends_with("/framework.worldOrbit.projection.paneTop.parallel")), "🔀️ the first row is React's Parallel Tree item: {painted:?}");
    assert!(painted.last().is_some_and(|row| row.ends_with("/framework.worldOrbit.projection.paneTop.curvilinear")), "🔀️ the last row is React's Curvilinear Tree item: {painted:?}");
    let surface = window_projection_surface_id("pane-top");
    assert_eq!(
        semio_renderer_wgpu_ui_engine_dump::chrome_ledger::candidate_tree_item_selected_for_test(&surface, &format!("{surface}/framework.worldOrbit.projection.paneTop.threePoint")),
        Some(true),
        "🔀️ the accepted retained Tree row carries the default selection into paint and AX"
    );

    assert_eq!(shell.windows.world_projection_template_id("pane-top", &shell.surfaces), WORLD_PROJECTION_DEFAULT_TEMPLATE_ID, "🔀️ a pane with no selection reads React's own `worldProjectionDefaults(\"threePoint\")` fallback");
    assert_eq!(shell.windows.window_pane_chip_icon_id(WindowPaneChip::Projection, "pane-top", &shell.surfaces), "projection-three-point");
    assert_eq!(shell.surfaces.world3d_states.get("pane-top").map(|world| infinite_world::world::world3d_camera_projection(&world.camera)), Some(semio_ui_scene_camera::CameraProjection3d::Perspective), "🔀️ the pane opens on its delivered family");
    select(&mut shell, "orthographic");
    assert_eq!(shell.windows.world_projection_template_id("pane-top", &shell.surfaces), "orthographic");
    let painted = rows(&mut shell);
    assert_eq!(painted.len(), WORLD_PROJECTION_TEMPLATES.len());
    assert_eq!(
        semio_renderer_wgpu_ui_engine_dump::chrome_ledger::candidate_tree_item_selected_for_test(&surface, &format!("{surface}/framework.worldOrbit.projection.paneTop.orthographic")),
        Some(true),
        "🔀️ replacement reconcile moves accepted selection onto the newly chosen row"
    );
    assert_eq!(
        semio_renderer_wgpu_ui_engine_dump::chrome_ledger::candidate_tree_item_selected_for_test(&surface, &format!("{surface}/framework.worldOrbit.projection.paneTop.threePoint")),
        Some(false),
        "🔀️ replacement reconcile clears the predecessor instead of retaining two selected rows"
    );
    let title_fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/🌐️instance-title/🔣️.json")).unwrap();
    for transition in title_fixture["transitions"].as_array().unwrap() {
        shell.prefs.locale_id = transition["locale"].as_str().unwrap().into();
        SessionCtx::of(&mut shell).sync_dock();
        let (titles, _) = shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows);
        assert_eq!(titles["pane-top"], title_fixture["explicitBaseTitle"].as_str().unwrap());
        assert_eq!(titles["pane-perspective"], "Perspective");
    }
    assert_eq!(shell.surfaces.world3d_states.get("pane-top").map(|world| infinite_world::world::world3d_camera_projection(&world.camera)), Some(semio_ui_scene_camera::CameraProjection3d::Orthographic), "🔀️ pressing a Parallel row makes the pane's camera parallel");
    assert!(!shell.surfaces.world3d_states.get("pane-top").is_some_and(|world| infinite_world::world::world3d_pending_camera_settle(&world.camera, &world.authority)), "🔀️ a local projection choice does not invent a navigation gesture or dispatch a camera echo");
    assert_eq!(shell.windows.window_pane_chip_icon_id(WindowPaneChip::Projection, "pane-top", &shell.surfaces), "projection-orthographic", "🔀️ the chip wears the selected template's icon, as React's `worldProjectionSpecIconId(spec)` pane icon does");
    assert_eq!(shell.windows.world_projection_template_id("pane-perspective", &shell.surfaces), WORLD_PROJECTION_DEFAULT_TEMPLATE_ID, "🔀️ the selection is per pane");

    shell.dock.layout_override = shell.docs.session.as_ref().unwrap().app.default_layout.clone();
    if let semio_ui_layout::layout::WindowLayoutNode::Split { children, .. } = &mut shell.dock.layout_override.as_mut().unwrap().root {
        if let semio_ui_layout::layout::WindowLayoutNode::Stack { children: windows, .. } = &mut children[0] {
            if let semio_ui_layout::layout::WindowLayoutNode::Window { template_id, .. } = &mut windows[0] {
                *template_id = Some(format!("world-projection:{}", title_fixture["instances"][0]["initialProjection"]));
            }
        }
    }
    shell.windows.world_projection_template.remove("pane-top");
    SessionCtx::of(&mut shell).sync_dock();
    assert_eq!(shell.windows.world_projection_template_id("pane-top", &shell.surfaces), "orthographic");
    for seed in title_fixture["retainedOrientations"].as_array().unwrap() {
        let orientation = if seed["type"] == "cardinal" { semio_ui_scene_camera::WorldProjectionOrientation::Cardinal(semio_ui_scene_camera::WorldCardinalView::Front) } else { semio_ui_scene_camera::WorldProjectionOrientation::Free };
        let world = shell.surfaces.world3d_states.get_mut("pane-top").unwrap();
        let typed_orientation = if seed["type"] == "cardinal" {
            semio_ui_viewport::Viewport3dProjectionOrientation::Cardinal { view: semio_ui_viewport::Viewport3dOrthographicView::Front }
        } else {
            semio_ui_viewport::Viewport3dProjectionOrientation::Free {}
        };
        infinite_world::world::apply_world3d_projection_spec(&mut world.session, &mut world.camera, &mut world.scene, semio_ui_viewport::Viewport3dProjectionSpec { mode: semio_ui_viewport::Viewport3dProjectionMode::ThreePoint { fov: 50.0 }, orientation: typed_orientation });
        for branch in title_fixture["projectionBranches"].as_array().unwrap() {
            select(&mut shell, branch["pressed"].as_str().unwrap());
            SessionCtx::of(&mut shell).sync_dock();
            assert_eq!(shell.windows.world_projection_template_id("pane-top", &shell.surfaces), branch["effective"].as_str().unwrap());
            assert_eq!(shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows).0["pane-top"], branch["title"].as_str().unwrap());
            assert_eq!(shell.windows.window_pane_chip_icon_id(WindowPaneChip::Projection, "pane-top", &shell.surfaces), branch["icon"].as_str().unwrap());
            let family = if branch["family"] == "orthographic" { semio_ui_scene_camera::CameraProjection3d::Orthographic } else { semio_ui_scene_camera::CameraProjection3d::Perspective };
            assert_eq!(shell.surfaces.world3d_states.get("pane-top").map(|world| infinite_world::world::world3d_camera_projection(&world.camera)), Some(family));
            assert_eq!(shell.surfaces.world3d_states.get("pane-top").map(|world| infinite_world::world::world3d_projection_orientation(&world.camera)), Some(orientation));
            assert_eq!(shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows).0["pane-perspective"], "Perspective");
        }
    }

    press_chip(&mut shell, WindowPaneChip::Projection.control_id("pane-top", false));
    assert!(shell.windows.projection_pane_folded("pane-top"), "🔀️ the same id folds it again");
    semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut shell);
    caller.finish();
}

/// 🛑️ **The overlay-press law.** A press on a pane's OWN overlay chip belongs to the shell, never to
/// the engine surface the chip is painted over — React gets this for free because a `Pane` chip is a
/// DOM button in a layer above the `<canvas>` and the canvas never sees the press at all.
///
/// 🩸️ `pointer_press_belongs_to_shell_chrome` matched on chrome KINDS alone, and a pane chip is
/// `HitKind::Toggle`. So `🧊️renderer/🦀️.rs`'s press path handed every chip inside a world pane's
/// rect to `enqueue_world3d_event` and returned before `handle_shell_hit` ran: `Actions`, `Search`,
/// `Window Options`, `Utilities` and `Projection` all painted, all hit-tested, and all dispatched
/// NOTHING. Measured live at 1440×900 (`📓️w9b-projection-pane-framing-grid-materials.md` §1): one
/// `wgpu-shell pointer button` line for the whole click, `down=false`, and a hit ledger frozen at 43
/// rows through ten retries.
#[test]
fn a_pane_chip_press_over_an_engine_surface_belongs_to_the_shell() {
    let mut shell = world_pane_shell();
    shell.docs.window_measures_documents.clear();
    let chrome = |control_id: &str, kind: HitKind| {
        let hit = HitTarget { rect: Rect::new(0.0, 0.0, 10.0, 10.0), event: None, control_id: Some(control_id.to_string()), kind, drag_axis: None, drag_data: None };
        pointer_press_belongs_to_shell_chrome(Some(&hit))
    };
    for (chip, folded, disabled) in SessionCtx::of(&mut shell).window_pane_chips("pane-top") {
        if disabled {
            continue;
        }
        let control_id = chip.control_id("pane-top", folded);
        assert!(chrome(&control_id, HitKind::Toggle), "🛑️ {chip:?}'s press is the shell's: {control_id}");
    }
    assert!(chrome(&format!("{}/framework.worldOrbit.projection.paneTop.orthographic", window_projection_surface_id("pane-top")), HitKind::Generic), "🛑️ and so is a retained Tree row of the body it opens");
    assert!(chrome("ui.introduction.skip", HitKind::Button), "🛑️ the tour veil still owns every pointer while it blocks");

    assert!(!chrome("pane-top", HitKind::World3d), "🛑️ the surface's OWN region is never chrome");
    assert!(!chrome("pane-top", HitKind::ScrollRegion), "🛑️ nor its scroll region");
    assert!(!chrome("pane-top.vfs.chevron.root", HitKind::Generic), "🛑️ nor a target the SURFACE minted under its own id — every scene keys its targets by `surface_id` (`🎞️Scenes/🎯️targets/🧊️wgpu/🦀️.rs`)");
    assert!(!pointer_press_belongs_to_shell_chrome(None), "🛑️ empty canvas is nobody's press");
}

/// ⏱️ **The one-frame-body law.** An unfolded projection pane publishes its WHOLE taxonomy inside one
/// bounded run of the chrome walk — every row a hit, every row on the one measured column, and the
/// run under [`WORLD_PROJECTION_PANE_PAINT_OPPORTUNITIES`] of the pane's OWN work — a poll of the layout worker pool is not one
/// (it spent the pane's whole budget under load while the pane was converging).
///
/// 🩸️ The former body measured a bespoke label column once per row and abandoned a short pane on
/// its first clipped row. The retained Tree now owns one shared 300px viewport and scrolls it.
///
/// 🧭️ A pane too short for 15 rows clamps to its own inset and still paints every row it can —
/// it never abandons the body, which is what left the live pane blank.
#[test]
fn an_unfolded_projection_pane_publishes_its_rows_within_one_frame_budget() {
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 1);
    caller.own_surface(&window_projection_surface_id("pane-top"));
    let theme = Theme::light();
    let mut body = |mut shell: &mut ShellState, window: Rect| {
        let mut input = InputState::<ActionDescriptor>::default();
        let mut draw = DrawList::default();
        let mut atlas = FontAtlas::builtin();
        let icons = IconAtlas::default();
        let mut cursor = ShellChromeChildCursor::default();
        let mut overlay = DrawList::default();
        let mut overlay = Some(&mut overlay);
        let mut world_resources = infinite_world::world::World3dBuildContext::new(infinite_world::world::WorldCursorWakeAuthority::new());
        let (mut opportunities, mut polls) = (0_usize, 0_usize);
        while opportunities < WORLD_PROJECTION_PANE_PAINT_OPPORTUNITIES {
            polls += 1;
            assert!(polls < 1 << 24, "⏱️ the pane's layout worker answers");
            let complete = caller.turn_funded(1 << 20, |cx|ChromeViewCtx::of(&mut shell).paint_window_projection_step(&mut cursor, &mut draw, &mut overlay, &mut atlas, &icons, &mut input, &theme, "pane-top", window, &mut world_resources, cx));
            if cursor.document.last_step_was_own_work() {
                opportunities += 1;
            }
            if complete {
                break;
            }
        }
        let rows = input.staged_hits().iter().filter(|hit| hit.control_id.as_deref().is_some_and(|id| id.starts_with("tree.label.") && id.contains(WORLD_PROJECTION_PANE_PARENT))).cloned().collect::<Vec<_>>();
        caller.retire_world(&mut world_resources);
        (opportunities, rows, draw)
    };

    let mut shell = world_pane_shell();
    shell.windows.projection_pane_folded.insert("pane-top".into(), false);
    let (opportunities, rows, draw) = body(&mut shell, Rect::new(0.0, 0.0, 800.0, 600.0));
    assert!(opportunities < WORLD_PROJECTION_PANE_PAINT_OPPORTUNITIES, "⏱️ the body terminates well inside its own budget, it does not exhaust it: {opportunities}");
    assert_eq!(rows.len(), WORLD_PROJECTION_TEMPLATES.len(), "⏱️ and publishes every row of React's taxonomy");
    let pane = window_projection_rect("pane-top", Rect::new(0.0, 0.0, 800.0, 600.0), &theme);
    assert!((pane.w - window_pane_body_width_px()).abs() < 0.5, "⏱️ Projection uses React's 300px Pane body");
    for row in &rows {
        assert!(row.rect.x >= pane.x - 0.5 && row.rect.x + row.rect.w <= pane.x + pane.w + 0.5, "⏱️ each retained Tree row stays inside the common Pane body: {:?}", row.rect);
        assert!((row.rect.x + row.rect.w - (pane.x + pane.w)).abs() < 0.5, "⏱️ each retained Tree row reaches the Pane's trailing edge: {:?}", row.rect);
    }
    let heights: Vec<f32> = rows.iter().map(|row| row.rect.y).collect();
    assert!(heights.windows(2).all(|pair| pair[1] > pair[0]), "⏱️ and reads top-down in React's declared order: {heights:?}");
    let projection_fixture: Value = serde_json::from_str(include_str!("../../../🌐️World3dHost/🧪️tests/🧫️fixtures/🔀️projection-pane/🔣️.json")).unwrap();
    let declared_heights: Vec<f32> = projection_fixture["rows"].as_array().unwrap().iter().map(|item| {
        let suffix = format!(".{}", semio_framework::element_id_segment(item["templateId"].as_str().unwrap()));
        rows.iter().find(|row| row.control_id.as_deref().is_some_and(|id| id.ends_with(&suffix))).unwrap().rect.y
    }).collect();
    assert!(declared_heights.windows(2).all(|pair| pair[1] > pair[0]), "the bottom-right anchor retains the taxonomy's declared down direction: {declared_heights:?}");
    let instances: Vec<_> = draw.layers.iter().flat_map(|layer| layer.ui_instances.iter()).collect();
    for row in &rows {
        let glyphs: Vec<_> = instances.iter().enumerate().filter(|(_, item)| item.params[2] == semio_ui_draw_contract::KIND_GLYPH && item.rect[1] >= row.rect.y && item.rect[1] < row.rect.y + row.rect.h).collect();
        assert!(!glyphs.is_empty(), "each projection hit row also paints its label: {:?}", row.control_id);
        for (index, glyph) in glyphs {
            let center = [glyph.rect[0] + glyph.rect[2] * 0.5, glyph.rect[1] + glyph.rect[3] * 0.5];
            assert!(!instances[index + 1..].iter().any(|item| {
                (item.params[2] == semio_ui_draw_contract::KIND_SOLID || item.params[2] == semio_ui_draw_contract::KIND_ROUNDED)
                    && item.color[3] >= 0.99 && item.rect[2] > glyph.rect[2] && item.rect[3] > glyph.rect[3]
                    && center[0] > item.rect[0] && center[0] < item.rect[0] + item.rect[2] && center[1] > item.rect[1] && center[1] < item.rect[1] + item.rect[3]
            }), "later identity-row chrome must not cover a projection label: {:?}", row.control_id);
        }
    }

    let mut short = world_pane_shell();
    short.windows.projection_pane_folded.insert("pane-top".into(), false);
    let (_, clamped, _) = body(&mut short, Rect::new(0.0, 0.0, 800.0, theme.control_height * 6.0));
    assert!(!clamped.is_empty(), "🧭️ a short pane still paints the rows that fit");
    assert!(clamped.len() < WORLD_PROJECTION_TEMPLATES.len(), "🧭️ and only the rows that fit");
    for row in &clamped {
        assert!(row.rect.y >= theme.panel_inset - 0.5, "🧭️ every painted row stays inside the pane: {:?}", row.rect.y);
    }
    semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut shell);
    semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut short);
    caller.finish();
}

/// 🪟️ A focus/maximize paint plan contains only the visible window, while the committed dock still
/// owns its hidden siblings. Engine retention follows the latter and real close follows its removal.
#[test]
fn a_focused_world_window_does_not_retire_its_hidden_sibling() {
    let mut shell = world_pane_shell();
    let _ = shell.surfaces.world3d_states.try_insert("perspective-host".into(), World3dState::new("perspective-host".into(), "pane.controller".into()));
    shell.surfaces.world3d_window_ids.insert("perspective-host".into(), "pane-perspective".into());
    shell.windows.world_projection_template.insert("pane-perspective".into(), "three-point".into());
    assert!(shell.dock.apply_window_icon_host_command("pane-perspective", "projection-three-point", &shell.docs, &mut shell.windows));
    ChromeViewCtx::of(&mut shell).plan_dock_windows(Rect::new(0.0, 0.0, 1280.0, 800.0), &Theme::light(), &mut FontAtlas::builtin());
    assert!(shell.dock.dock_window_plan.iter().any(|(window_id, _)| window_id == "pane-perspective"), "🪟️ the unfocused plan paints both panes");
    shell.dock.dock_window_plan.retain(|(window_id, _)| window_id == "pane-top");

    assert_eq!(shell.dock.dock_window_plan.iter().map(|(window_id, _)| window_id.as_str()).collect::<Vec<_>>(), vec!["pane-top"], "🪟️ the focused paint plan omits its sibling");
    let live = shell.dock.live_window_ids(&shell.docs);
    assert!(live.iter().any(|window_id| window_id == "pane-perspective"), "🪟️ the committed dock still owns the hidden sibling");
    let live_refs = live.iter().map(String::as_str).collect::<Vec<_>>();
    SessionCtx::of(&mut shell).retire_closed_world3d_windows(&live_refs);
    assert!(shell.surfaces.world3d_states.contains_key("perspective-host"));
    assert_eq!(shell.windows.world_projection_template.get("pane-perspective").map(String::as_str), Some("three-point"));
    assert_eq!(shell.windows.window_icon_overrides.get("pane-perspective").map(|value| value.icon_id.as_str()), Some("projection-three-point"));

    assert!(shell.dock.dock.close_window("pane-perspective"));
    let live = shell.dock.live_window_ids(&shell.docs);
    let live_refs = live.iter().map(String::as_str).collect::<Vec<_>>();
    SessionCtx::of(&mut shell).retire_closed_world3d_windows(&live_refs);
    assert!(!shell.surfaces.world3d_states.contains_key("perspective-host"), "🪟️ a real dock close retires the scene owner");
    assert!(!shell.windows.world_projection_template.contains_key("pane-perspective"));
    assert!(!shell.windows.window_icon_overrides.contains_key("pane-perspective"));
    let mut caller = semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 1);
    for _ in 0..SHELL_WINDOW_PAINT_OPPORTUNITIES.min(1 << 20) {
        if shell.surfaces.retired_world3d_states.is_empty() {
            break;
        }
        caller.turn_funded(1 << 20, |cx| shell.surfaces.advance_world3d_retirement_step_in(cx, |scene, grant| infinite_world::world::world3d_return_native_mesh_gpu_step(scene, grant, |_, _| panic!("fixture has no GPU-owned native mesh"))).expect("funded world retirement"));
    }
    assert!(shell.surfaces.retired_world3d_states.is_empty(), "🪟️ the retired scene owner reaches terminal empty under maintenance before the shell drops");
    caller.finish();
}
//#endregion 🎯️HitTargetLaw

//#region 🗺️NavbarTitle

/// 🗺️ **The title-formatter law.** The navbar centre reads the app's own breadcrumb joined by
/// `" · "` — React's `appBreadcrumb(resolveAppBreadcrumb(session.app, uiTerminology))` — never the
/// artifact-dialect id.
///
/// 🩸️ wgpu painted `session.app.id`, i.e. `fixture.scene@1/*#editor`, where React paints
/// `workspace · examples · scene` (`📓️audit-visual-parity-puzzle3d.md` §2).
#[test]
fn the_navbar_title_is_the_apps_breadcrumb_not_its_dialect_id() {
    let mut app = test_app(Vec::new(), Vec::new());
    app.id = "fixture.scene@1/*#editor".into();
    app.breadcrumb = vec!["workspace".into(), "examples".into(), "scene".into()];
    app.terminology_breadcrumbs = std::collections::BTreeMap::from([("reuse".to_string(), vec![semio_ui_locale::LocalizedLabel::native("Designing with Existing Stock", "Entwerfen mit Bestand"), semio_ui_locale::LocalizedLabel::data("Aggregator")])]);
    assert_eq!(shell_navbar_title(&app, "native", semio_ui_locale::Locale::En), "workspace · examples · scene");
    assert_eq!(shell_navbar_title(&app, "reuse", semio_ui_locale::Locale::De), "Entwerfen mit Bestand · Aggregator", "🗺️ a terminology override replaces the WHOLE breadcrumb, as React's `terminologyBreadcrumbs` does");
    assert!(!shell_navbar_title(&app, "native", semio_ui_locale::Locale::En).contains(&app.id), "🗺️ the raw dialect id never reaches the navbar");

    let mut bare = app.clone();
    bare.breadcrumb = Vec::new();
    bare.terminology_breadcrumbs = std::collections::BTreeMap::new();
    assert_eq!(shell_navbar_title(&bare, "native", semio_ui_locale::Locale::En), "", "🗺️ an app that declares no breadcrumb renders a nameless title rather than faulting — React's own `appBreadcrumb(undefined)` contract");
}

/// 🧭️ **The navbar-walk law.** The whole centre cluster paints to completion in one bounded walk —
/// logo, title, role badge, example picker, modes, roles, fullscreen and both tab bands — leaving no
/// retained fault behind, and the leading band still opens at the navbar's own leading edge with the
/// cluster after it. Three new phases were spliced into this cursor (the title's `UiText`, the role
/// badge, and the re-entry into the example picker), so the law that matters is that the machine still
/// terminates and still registers the chips either side of the cluster.
#[test]
fn the_navbar_cluster_walks_to_completion_and_keeps_its_bands() {
    let theme = Theme::light();
    let mut shell = world_pane_shell();
    shell.docs.session.as_mut().expect("app session").app.modes = semio_framework::Modes::try_from(
        ["edit", "inspect"].into_iter().map(|id| semio_framework::ModeDefinition {
            id: id.into(),
            label: semio_ui_locale::LocalizedLabel::native(id, id),
            icon_id: "pencil".into(),
            tools: vec![],
            layout_id: None,
            commands: vec![],
        }).collect::<Vec<_>>()
    ).expect("both modes");
    shell.chrome.screen_w = 1440.0;
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let resumed_label = "Resumed Geometry Tab";
    shell.dock.dock_tabs.tabs_mut(PanelAnchor::TopLeft).push(DockTabNode::leaf("fixture.leading.first", "First", "box", 0));
    shell.dock.dock_tabs.tabs_mut(PanelAnchor::TopLeft).push(DockTabNode::leaf("fixture.leading.second", "Second", "box", 0));
    shell.dock.dock_tabs.tabs_mut(PanelAnchor::TopLeft).push(DockTabNode::leaf("fixture.leading.resumed", resumed_label, "box", 0));
    shell.dock.dock_tabs.tabs_mut(PanelAnchor::TopMiddle).push(DockTabNode::leaf("fixture.center", "Center", "box", 0));
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut cursor = ShellChromeChildCursor::default();
    let mut walked = 0;
    for _ in 0..16_384 {
        walked += 1;
        if ChromeViewCtx::of(&mut shell).render_navbar_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, 1440.0) {
            break;
        }
    }
    assert!(walked < 16_384, "🧭️ the navbar walk terminates");
    assert_eq!(shell.chrome.error, None, "🧭️ and leaves no retained fault: {:?}", shell.chrome.error);
    let mut hits: Vec<(String, Rect)> = input.staged_hits().iter().filter_map(|hit| hit.control_id.clone().map(|id| (id, hit.rect))).collect();
    hits.sort_by(|left, right| left.1.x.total_cmp(&right.1.x));
    let ids: Vec<&str> = hits.iter().map(|(id, _)| id.as_str()).collect();
    let fullscreen = hits.iter().position(|(id, _)| id == "ui.fullscreen.toggle").expect("🧭️ the navbar carries the fullscreen chip");
    let leading: Vec<usize> = hits.iter().enumerate().filter(|(_, (id, _))| shell.dock.panel_tab_anchor(id) == Some(PanelAnchor::TopLeft)).map(|(index, _)| index).collect();
    assert!(leading.len() >= 3, "🧭️ three top-left tabs exercise the retained advancing cursor: {ids:?}");
    assert!(leading.iter().all(|index| *index < fullscreen), "🧭️ and stay left of the trailing band: {ids:?}");
    assert!((hits[leading[0]].1.x - theme.padding_standard).abs() < 0.01, "🧭️ the leading band still opens at the navbar's own padding, with the logo cluster after it");
    for pair in leading.windows(2) {
        let prior = hits[pair[0]].1;
        let next = hits[pair[1]].1;
        assert!((next.x - prior.x - prior.w).abs() < 0.01, "🧭️ an advancing cursor never replays a preceding tab width: {prior:?} → {next:?}");
    }
    let resumed = hits.iter().find(|(id, _)| id == "fixture.leading.resumed").expect("🧭️ resumed fixture tab");
    let resumed_item = ChromeGroupItem { control_id: "", icon_id: Some("box"), label: Some(resumed_label), active: false, disabled: false, kind: HitKind::Toggle };
    assert!((resumed.1.w - retained_panel_chrome_item_width(&mut atlas, &theme, &resumed_item).expect("measured panel tab")).abs() < 0.01, "🧭️ the physical chip includes React's trailing grip extent");
    let dock_fixture: Value = serde_json::from_str(&std::fs::read_to_string(repo_root().join("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📐️dock-axis-geometry/🔣️.json")).expect("shared physical React dock oracle")).expect("dock geometry fixture");
    let leading_icon = dock_fixture["panelChrome"]["leadingIconPixels"].as_f64().expect("leading icon pixels") as f32;
    let grip = dock_fixture["panelChrome"]["dragHandlePixels"].as_f64().expect("drag handle pixels") as f32;
    let measured_width = theme.padding_standard * 2.0 + leading_icon + atlas.measure_text(resumed_label, theme.font_size_small).0 + theme.gap_standard * 2.0 + grip;
    assert!((resumed.1.w - measured_width).abs() < 0.01, "🧭️ the rendered hit width uses React's independently measured leading icon and drag handle sizes");
    assert!(walked > resumed_label.chars().count(), "🧭️ the multi-glyph fixture required retained cursor resumptions");
    let layout = ChromeViewCtx::of(&mut shell).navbar_chrome_layout(&mut atlas, &theme, 1440.0);
    let middle = hits.iter().filter(|(id, _)| shell.dock.panel_tab_anchor(id) == Some(PanelAnchor::TopMiddle)).collect::<Vec<_>>();
    assert!(!middle.is_empty(), "🧭️ TopMiddle belongs to the centered cluster");
    assert!(middle.iter().all(|(_, rect)| rect.x >= layout.center.centered.left - 0.01 && rect.x + rect.w <= layout.center.centered.right + 0.01), "🧭️ TopMiddle stays inside the centered occupied band: {middle:?} vs {:?}", layout.center.centered);
    let centered_hits = hits.iter().filter(|(id, _)| shell.dock.panel_tab_anchor(id) == Some(PanelAnchor::TopMiddle) || id.starts_with("playground.navbar.")).map(|(_, rect)| *rect).collect::<Vec<_>>();
    assert!(centered_hits.len() >= 3, "both mode controls and the middle tab paint");
    for pair in centered_hits.windows(2) {
        assert!((pair[1].x - pair[0].x - pair[0].w).abs() < 0.01, "adjacent navbar controls share an edge: {pair:?}");
    }
    let edge_hits = hits.iter().filter(|(id, _)| shell.dock.panel_tab_anchor(id).is_some_and(|anchor| matches!(anchor, PanelAnchor::TopLeft | PanelAnchor::TopRight)) || id == "ui.fullscreen.toggle").map(|(_, rect)| *rect).collect::<Vec<_>>();
    for center in centered_hits {
        for edge in &edge_hits {
            assert!(center.x + center.w <= edge.x + 0.01 || edge.x + edge.w <= center.x + 0.01, "🧭️ centered and edge physical hit boxes never overlap: {center:?} / {edge:?}");
        }
    }
}

/// 🎭️ A reachable sibling role replaces the passive status with one switch on either device.
#[test]
fn the_navbar_role_switch_replaces_status_on_both_widths() {
    let mut shell = world_pane_shell();
    let mut manifest = semio_renderer_wgpu_fixtures::shell::boot_manifest("pane", &["s.draw.drawing@1/*#editor", "s.draw.drawing@1/*#viewer"]);
    manifest.apps[0].label = semio_ui_locale::LocalizedLabel::data("Editor");
    manifest.apps[1].label = semio_ui_locale::LocalizedLabel::data("Viewer");
    shell.docs.session.as_mut().expect("app session").app = manifest.apps[0].clone();
    shell.plugins.plugins.push(semio_renderer_wgpu_program_bridge::ProgramBridgeEntry::from_wasm(
        "pane".into(), None, None, std::path::PathBuf::from("missing-navbar-role-guest.wasm"), manifest
    ).expect("declare the role pair"));
    let theme = Theme::light();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    for width in [375.0, 1440.0] {
        shell.chrome.screen_w = width;
        let mut cursor = ShellChromeChildCursor::default();
        let mut input = InputState::<ActionDescriptor>::default();
        let mut draw = DrawList::default();
        let complete = (0..8192).any(|_| ChromeViewCtx::of(&mut shell).render_navbar_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, width));
        assert!(complete);
        assert!(cursor.navbar_role_chip.is_none());
        let hits = input.staged_hits();
        for id in ["playground.navbar.roles.editor", "playground.navbar.roles.viewer"] {
            assert_eq!(hits.iter().filter(|hit| hit.control_id.as_deref() == Some(id)).count(), 1);
        }
        if width == 375.0 {
            assert!(hits.iter().any(|hit| hit.control_id.as_deref() == Some("ui.mobilePanel.toggle")));
        }
    }
}

/// 👁️✏️ **The role-badge law.** The title is followed by React's read-only role chip, in both
/// locales, and the badge is NOT the role switch: React gives it no id and no handler.
#[test]
fn the_navbar_role_badge_reads_reacts_frozen_pair() {
    assert_eq!(shell_surface_role_chip_text(semio_framework::manifest::AppRole::Editor, false), "Editor");
    assert_eq!(shell_surface_role_chip_text(semio_framework::manifest::AppRole::Editor, true), "Editor");
    assert_eq!(shell_surface_role_chip_text(semio_framework::manifest::AppRole::Viewer, false), "Viewer");
    assert_eq!(shell_surface_role_chip_text(semio_framework::manifest::AppRole::Viewer, true), "Betrachter");
}

/// ⌨️ **The hotkey-badge law.** Each `playground.navbar.roles.*` chip carries its chord inline, the
/// way React's `ControlHotkeyBadge` paints one inside the button for the default `hotkeys: "inline"`
/// driver — the `Editor ⌘️⌥️E` / `Viewer ⌘️⌥️V` the React DOM read shows and the wgpu boot did not.
#[test]
fn the_navbar_role_chips_carry_their_inline_hotkey_badge() {
    let table = shell_shortcut_table(&HashMap::new());
    for role in ["editor", "viewer"] {
        let control_id = format!("playground.navbar.roles.{role}");
        let badge = shell_control_hotkey_badge(&table, &control_id).unwrap_or_else(|| panic!("⌨️ {control_id} is one of the two per-button `SHELL_KEYBINDINGS` rows"));
        assert!(!badge.is_empty(), "⌨️ {control_id} resolves a chord");
        assert_eq!(badge, format_keybinding_shortcut(&table.iter().find(|(id, _)| id == &control_id).expect("the row").1), "⌨️ the badge is the SAME formatter the palette and the settings tree use");
    }
    assert!(shell_control_hotkey_badge(&table, "playground.navbar.fixture").is_none(), "⌨️ a control with no chord carries no badge, exactly as React's `useControlHotkey` answers `undefined`");

    let overridden = shell_shortcut_table(&HashMap::from([("playground.navbar.roles.viewer".to_string(), "mod+shift+9".to_string())]));
    assert_eq!(shell_control_hotkey_badge(&overridden, "playground.navbar.roles.viewer"), Some(format_keybinding_shortcut("mod+shift+9")), "⌨️ the badge follows a remap, never the frozen default");
}
//#endregion 🗺️NavbarTitle

//#region 🔚️FooterOrder

/// 🔚️ **The footer-order law.** A whole painted footer reads React's composition left to right:
/// `Display · Remote: detached | Tool · Command | No one else is here · Settings · Marketplace ·
/// History` — the leading tab band then the sync pill, the centred band, then the presence pill
/// immediately before the trailing band — and it carries no `Check In` chip at all.
///
/// 🩸️ The wgpu boot read `Remote: detached · No one else is here · Check In · Display · …`: all three
/// pills were painted AHEAD of the bands off one running cursor, and `#s-checkin` is a row of React's
/// History PANEL, never footer chrome (`📓️audit-visual-parity-puzzle3d.md` §7 item 5).
#[test]
fn the_footer_statuses_and_tabs_follow_reacts_collision_free_sequence() {
    let fixture = chrome_geometry_fixture();
    let hub_fixture = hub_projection_fixture();
    let theme = Theme::light();
    let mut shell = world_pane_shell();
    shell.chrome.screen_w = 1440.0;
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let mut atlas = FontAtlas::builtin();
    let (width, height) = (1440.0_f32, 900.0_f32);
    let btn_y = height - theme.footer_height + (theme.footer_height - theme.control_height) * 0.5;
    let layout = PanelsViewCtx::of(&mut shell).footer_chrome_layout(&mut atlas, &theme, width, btn_y, theme.control_height);
    let presence = layout.presence.expect("desktop footer keeps presence");
    let sign_in = layout.sign_in.expect("a signed-out hub keeps React's separate sign-in button");
    assert!(presence.x + presence.w + theme.gap_standard <= layout.hub.x + 0.01);
    assert!(layout.hub.x + layout.hub.w + theme.gap_standard <= sign_in.x + 0.01);
    assert!(sign_in.x + sign_in.w + theme.gap_standard <= layout.bottom_right_left + 0.01);
    assert!(layout.center.centered.left >= layout.center.free.left && layout.center.centered.right <= layout.center.free.right + 0.01);

    let mut draw = DrawList::default();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut cursor = ShellChromeChildCursor::default();
    for _ in 0..8192 {
        if PanelsViewCtx::of(&mut shell).render_footer_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, width, height) {
            break;
        }
    }
    let hits = input.staged_hits();
    assert_eq!(hits.iter().filter(|hit| hit.control_id.as_deref() == Some("s-sync-status")).count(), 1, "the sync item is React's bottom-left tab, never a duplicate status pill");
    assert!(!hits.iter().any(|hit| hit.control_id.as_deref() == Some("s-presence-peers") || hit.control_id.as_deref() == Some("s-hub-connection")), "ambient status children do not invent button actions");
    assert_eq!(hits.iter().filter(|hit| hit.control_id.as_deref() == Some("framework.hub.signIn")).count(), 1, "a signed-out hub is the footer's separate targetable workspace opener");
    let nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(hits);
    let status_contract = &hub_fixture["footerPresentation"]["status"];
    let action_contract = &hub_fixture["footerPresentation"]["action"];
    let status = nodes.iter().find(|node| node.key == status_contract["id"].as_str().expect("status id")).expect("ambient hub status node");
    assert_eq!(status.role, status_contract["role"].as_str().expect("status role"));
    assert_eq!(status.label.as_deref(), status_contract["labels"]["en"].as_str());
    assert!(!status.actionable);
    let action = nodes.iter().find(|node| node.key == action_contract["id"].as_str().expect("action id")).expect("sign-in button node");
    assert_eq!(action.role, action_contract["role"].as_str().expect("action role"));
    assert_eq!(action.label.as_deref(), action_contract["labels"]["en"].as_str());
    assert!(action.actionable);
    for hit in hits {
        if shell.dock.panel_tab_anchor(hit.control_id.as_deref().unwrap_or_default()) == Some(PanelAnchor::BottomMiddle) {
            assert!(hit.rect.x >= layout.center.centered.left - 0.01 && hit.rect.x + hit.rect.w <= layout.center.centered.right + 0.01);
        }
    }

    let order = fixture["contract"]["footerTrailingOrder"].as_array().expect("footer order").iter().map(|value| value.as_str().expect("footer order entry")).collect::<Vec<_>>();
    assert_eq!(order, vec!["presence", "hubConnection", "bottomRight"]);

    shell.chrome.screen_w = semio_renderer_wgpu_dock::MODE_DOCK_MOBILE_MAX_WIDTH_PX;
    let mobile_width = shell.chrome.screen_w;
    let mobile = PanelsViewCtx::of(&mut shell).footer_chrome_layout(&mut atlas, &theme, mobile_width, btn_y, theme.control_height);
    assert!(mobile.presence.is_none(), "mobile omits presence");
    assert!(mobile.sign_in.is_some(), "mobile keeps React's signed-out entry point");
    assert!(mobile.hub.w > 0.0 && mobile.hub.x + mobile.hub.w <= shell.chrome.screen_w - theme.padding_standard + 0.01, "mobile retains the hub badge inside the physical band");
}

#[test]
fn the_shared_band_fixture_and_custom_cap_metrics_hold_in_rust() {
    let fixture = chrome_geometry_fixture();
    for row in fixture["bands"].as_array().expect("bands") {
        let width = row["width"].as_f64().expect("width") as f32;
        let spans = row["occupied"].as_array().expect("occupied").iter().map(|span| ShellChromeBandSpan { left: span["left"].as_f64().expect("left") as f32, right: span["right"].as_f64().expect("right") as f32 }).collect::<Vec<_>>();
        let actual = shell_chrome_free_band(width, &spans);
        assert_eq!([actual.left, actual.right], [row["band"]["left"].as_f64().expect("expected left") as f32, row["band"]["right"].as_f64().expect("expected right") as f32]);
    }
    for row in fixture["placements"].as_array().expect("placements") {
        let width = row["width"].as_f64().expect("width") as f32;
        let band = ShellChromeBandSpan { left: row["band"]["left"].as_f64().expect("left") as f32, right: row["band"]["right"].as_f64().expect("right") as f32 };
        let actual = shell_chrome_centered_band(width, &[ShellChromeBandSpan { left: 0.0, right: band.left }, ShellChromeBandSpan { left: band.right, right: width }], row["contentWidth"].as_f64().expect("content width") as f32);
        assert_eq!(actual.centered.left, row["left"].as_f64().expect("expected left") as f32);
    }
    for row in fixture["dockCapMetrics"].as_array().expect("dock cap metrics") {
        let spacing = row["spacing"].as_f64().expect("spacing") as f32;
        let control = spacing * row["controlHeightUiSpacing"].as_f64().expect("control factor") as f32;
        let padding = spacing * row["paddingUiSpacing"].as_f64().expect("padding factor") as f32;
        let navbar = spacing * row["navbarHeightUiSpacing"].as_f64().expect("navbar factor") as f32;
        let cap = control + padding * 2.0;
        assert!((cap - row["capDepth"].as_f64().expect("cap depth") as f32).abs() < 0.001);
        if row["name"].as_str().is_some_and(|name| name.contains("custom navbar")) {
            assert!((cap - navbar).abs() > 0.001, "custom navbar height cannot define dock cap depth");
        }
    }
}

//#endregion 🔚️FooterOrder

//#region 🎓️Introduction

/// 🎓️ Keeps a declared introduction available through the shell manifest boundary.
#[test]
fn app_manifest_carries_the_introduction_the_tour_arms_on() {
    let path = repo_root().join("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎓️manifest/🔣️.json");
    let descriptor: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))).expect("the owned descriptor is JSON");
    let apps = descriptor["manifest"]["apps"].as_array().expect("the owned descriptor declares apps");
    let editor = apps.iter().find(|app| app["id"].as_str() == Some("fixture.scene@1/*#editor")).expect("🎓️ the owned descriptor declares the scene editor");
    let authored = editor.get("introduction").cloned().unwrap_or(Value::Null);
    assert!(!authored.is_null(), "🎓️ the scene editor authors an introduction");
    let introduction: semio_framework::onboarding::IntroductionDefinition =
        serde_json::from_value(authored).expect("🎓️ it deserialises through the very `IntroductionDefinition` `AppDefinition::introduction` carries, so a schema drift that dropped the field fails here");
    assert!(!introduction.steps.is_empty(), "🎓️ the tour has steps to walk");

    let mut app = test_app(Vec::new(), Vec::new());
    app.id = editor["id"].as_str().expect("the authored id").to_string();
    app.breadcrumb = editor["breadcrumb"].as_array().expect("the authored breadcrumb").iter().map(|part| part.as_str().expect("breadcrumb part").to_string()).collect();
    app.introduction = Some(introduction);
    assert_eq!(app.breadcrumb, vec!["workspace".to_string(), "examples".to_string(), "scene".to_string()], "🎓️ and the navbar title law's own oracle is the authored breadcrumb");
    assert_eq!(shell_navbar_title(&app, "native", semio_ui_locale::Locale::En), "workspace · examples · scene");

    assert!(should_auto_start_introduction(&app.id, app.introduction.is_some(), false, false, false, false), "🎓️ an unseen tour on a tutorial-free shell arms");
    assert!(!should_auto_start_introduction(&app.id, app.introduction.is_some(), false, true, false, false), "🎓️ an answered one never re-arms");
    assert!(!should_auto_start_introduction(&app.id, false, false, false, false, false), "🎓️ an app that authors none arms nothing");
}

fn chrome_metrics_fixture() -> Value {
    let path = repo_root().join("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🔝️navbar-centered-band/🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))).expect("navbar centered-band fixture")
}

fn bounded_example_control(label: String, minimum_rem: u16, maximum_rem: u16) -> ShellNavbarControl {
    ShellNavbarControl { control_id: "playground.navbar.fixture".into(), icon_id: Some("file"), label, active: false, width_policy: Some(ShellNavbarWidthPolicy::RootRemClamp { minimum_rem, maximum_rem }) }
}

fn painted_example_hit_width(mut shell: &mut ShellState, theme: &Theme, control: ShellNavbarControl, available_width: f32) -> f32 {
    let mut cursor = ShellChromeChildCursor { x: 40.0, right: 40.0 + available_width, ..Default::default() };
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    for _ in 0..512 {
        if ChromeViewCtx::of(&mut shell).render_navbar_cluster_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, theme, std::slice::from_ref(&control), 3.2, theme.control_height) {
            break;
        }
    }
    input.staged_hits().iter().find(|hit| hit.control_id.as_deref() == Some("playground.navbar.fixture")).expect("the painted example control registers its real hit rectangle").rect.w
}

/// 📐️ Exact browser rows first prove the resolver. Short and long real labels then exercise both
/// retained consumers at each root size; the hit rectangle is the painter's published geometry.
#[test]
fn example_control_root_rem_bounds_feed_reservation_and_painted_hit_geometry() {
    let fixture = chrome_metrics_fixture();
    let metrics = &fixture["exampleControlMetrics"];
    let minimum_rem = metrics["minimumRem"].as_u64().expect("minimum rem") as u16;
    let maximum_rem = metrics["maximumRem"].as_u64().expect("maximum rem") as u16;
    let policy = ShellNavbarWidthPolicy::RootRemClamp { minimum_rem, maximum_rem };

    for row in metrics["cases"].as_array().expect("width cases") {
        let root_rem = row["rootRemPixels"].as_f64().expect("root rem") as f32;
        let available = row["availablePixels"].as_f64().expect("available width") as f32;
        let expected = row["expectedPixels"].as_f64().expect("expected width") as f32;
        let expected_reservation = row["expectedReservationPixels"].as_f64().expect("expected reservation") as f32;
        let expected_paint = row["expectedPaintPixels"].as_f64().expect("expected paint") as f32;
        assert_eq!(resolve_shell_navbar_control_width(available, Some(policy), root_rem), expected, "{}", row["name"].as_str().expect("case name"));
        assert_eq!(expected_reservation, expected);
        assert_eq!(expected_paint, expected);
    }

    for (root_rem, short_expected, long_expected) in [(16.0, 192.0, 448.0), (20.0, 240.0, 560.0)] {
        let mut shell = ShellState::new(Vec::new(), "chrome-width-law".into(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let mut theme = Theme::light();
        theme.root_rem_pixels = root_rem;
        let mut atlas = FontAtlas::builtin();
        let short = bounded_example_control("Concrete Forest".to_string(), minimum_rem, maximum_rem);
        assert_eq!(ChromeViewCtx::of(&mut shell).navbar_control_band_width(&mut atlas, &theme, std::slice::from_ref(&short)), short_expected);
        assert_eq!(painted_example_hit_width(&mut shell, &theme, short, 2048.0), short_expected);

        let long = bounded_example_control("W".repeat(96), minimum_rem, maximum_rem);
        assert_eq!(ChromeViewCtx::of(&mut shell).navbar_control_band_width(&mut atlas, &theme, std::slice::from_ref(&long)), long_expected);
        assert_eq!(painted_example_hit_width(&mut shell, &theme, long, 2048.0), long_expected);
    }
}

/// 🧪️ The app's picker uses natural width for a short example and caps long labels.
#[test]
fn the_navbar_example_picker_sizes_to_its_label() {
    let mut shell = ShellState::new(Vec::new(), "chrome-width-law".into(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let theme = Theme::light();
    let mut atlas = FontAtlas::builtin();
    let picker = |label| {
        let row = semio_renderer_wgpu_shell_docs::ShellExampleRow { icon_id: "file".into(), control_id: "demo".into(), label, selected: true };
        semio_renderer_wgpu_shell_view_chrome::shell_example_control(&[row], false, false).expect("example picker")
    };
    let short = picker("Demo".into());
    let long = picker("W".repeat(96));
    let cap = 12.0 * theme.root_rem_pixels;
    let short_width = ChromeViewCtx::of(&mut shell).navbar_control_band_width(&mut atlas, &theme, std::slice::from_ref(&short));
    assert!(short_width < cap);
    assert_eq!(painted_example_hit_width(&mut shell, &theme, short, 2048.0), short_width);
    assert_eq!(painted_example_hit_width(&mut shell, &theme, long, 2048.0), cap);
}

/// 🧵️ The footer row keeps React's exact toggle vocabulary and its position after Settings. This drives `default_dock`, not an invented dock node.
#[test]
fn task_manager_footer_identity_order_icon_and_localized_label_match_react() {
    let fixture = chrome_metrics_fixture();
    let expected = &fixture["taskManagerFooter"];
    for label in expected["labels"].as_array().expect("task manager labels") {
        let mut shell = ShellState::new(Vec::new(), "task-manager-footer-law".into(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        shell.prefs.locale_id = label["locale"].as_str().expect("locale").to_string();
        shell.docs.session = Some(ActiveSession { plugin_id: "test".into(), instance_id: 1, app: test_app(Vec::new(), Vec::new()), view_state: ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) });
        let dock = SessionCtx::of(&mut shell).default_dock();
        let rows = dock.tabs(PanelAnchor::BottomRight);
        let index = rows.iter().position(|row| row.id == expected["id"].as_str().expect("task manager id")).expect("task manager footer row");
        let row = &rows[index];
        assert_eq!(index as i64, 1);
        assert_eq!(row.order as i64, expected["order"].as_i64().expect("task manager order"));
        assert_eq!(row.icon_id, expected["iconId"].as_str().expect("task manager icon"));
        assert_eq!(row.label, label["label"].as_str().expect("task manager label"));
        assert_eq!(rows.get(index.wrapping_sub(1)).map(|row| row.id.as_str()), Some(FRAMEWORK_SETTINGS_PANEL_ID));
    }
}
//#endregion 🎓️Introduction
