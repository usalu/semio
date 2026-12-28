//! ⌨️ The native keyboard ring, replayed from the language-agnostic fixture `🧑‍🎨engine/🧫️fixtures/⌨️native-keyboard-ring`:
//! Tab / Shift+Tab walk the chrome's own accessibility publication and wrap, Enter presses the focused control through the
//! accessibility activation path, and the focus ring is drawn around the focused control's hit rect (ticket 26/09/23 slice WG10).

use semio_renderer_wgpu_shell_keys::PointerKeyboard as _;
use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/⌨️native-keyboard-ring/🔣️.json")).expect("keyboard ring fixture")
}

/// 🖼️ One frame's chrome hits: the previous frame's registry retired first, exactly as `FrameBuildPhase::InputFrame` does.
fn register_fixture_hits(fixture: &Value, input: &mut InputState<ActionDescriptor>) {
    while input.retire_hit_step() {}
    for control in fixture["controls"].as_array().expect("controls") {
        let rect = control["rect"].as_array().expect("rect").iter().map(|value| value.as_f64().expect("rect value") as f32).collect::<Vec<_>>();
        let kind = if control["kind"] == "toggle" { HitKind::Toggle } else { HitKind::Button };
        input.register_hit(HitTarget { rect: Rect::new(rect[0], rect[1], rect[2], rect[3]), event: None, control_id: control["controlId"].as_str().map(str::to_string), kind, drag_axis: None, drag_data: None });
    }
}

#[test]
fn tab_walks_the_chrome_ring_and_enter_presses_the_focused_control() {
    let fixture = fixture();
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut input = InputState::default();
    register_fixture_hits(&fixture, &mut input);
    PanelsViewCtx::of(&mut shell).publish_retained_hit_registry(&mut input);
    let published: Vec<String> = fixture["controls"].as_array().unwrap().iter().map(|control| control["controlId"].as_str().unwrap().to_string()).collect();
    let ring: Vec<String> = shell.dock.keyboard_ring(&shell.chrome, |_, _| semio_renderer_wgpu_shell_dock::KeyboardPlace::Navbar, &[], |_| false).into_iter().filter_map(|stop| match stop { ShellKeyboardStop::Chrome(key) => Some(key), _ => None }).collect();
    assert_eq!(ring, published, "the ring is the chrome's focusable controls in publication order");
    for step in fixture["steps"].as_array().unwrap() {
        let (action, shift) = match step["key"].as_str().unwrap() {
            "tab" => (semio_ui_wgpu_input::KeyAction::Tab, false),
            "shift+tab" => (semio_ui_wgpu_input::KeyAction::Tab, true),
            _ => (semio_ui_wgpu_input::KeyAction::Enter, false),
        };
        let modifiers = PointerModifiers { shift, ..PointerModifiers::default() };
        semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_keyboard_async(action, &modifiers, &mut input)).expect("keyboard step");
        assert_eq!(shell.input.accessibility_focused_control_id.as_deref(), step["focus"].as_str(), "{step}");
        if let Some(open) = step["searchOpen"].as_bool() {
            assert_eq!(shell.commands.search_open, open, "{step}: Enter pressed the focused control once");
        }
        if published.iter().any(|control| Some(control.as_str()) == step["focus"].as_str()) {
            register_fixture_hits(&fixture, &mut input);
            PanelsViewCtx::of(&mut shell).publish_retained_hit_registry(&mut input);
            let focused: Vec<&str> = shell.chrome.presented_chrome_accessibility.iter().filter(|node| node.focused).map(|node| node.key.as_str()).collect();
            assert_eq!(focused, vec![step["focus"].as_str().unwrap()], "{step}: the next presented frame announces the ring's focus to assistive technology");
        }
    }
}

#[test]
fn the_focus_ring_surrounds_the_focused_controls_hit_rect() {
    let fixture = fixture();
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut input = InputState::default();
    register_fixture_hits(&fixture, &mut input);
    PanelsViewCtx::of(&mut shell).publish_retained_hit_registry(&mut input);
    assert_eq!(shell.input.keyboard_focus_ring_rect(&input), None, "nothing is keyboard-focused yet");
    shell.input.accessibility_focused_control_id = Some("ui.find.toggle".into());
    register_fixture_hits(&fixture, &mut input);
    assert_eq!(shell.input.keyboard_focus_ring_rect(&input), Some(Rect::new(40.0, 4.0, 24.0, 24.0)), "the ring is drawn around this frame's hit rect of the focused control");
}

/// ♿️ The platform tree sanity of a REAL painted chrome: the navbar walks to completion, the frame is presented, and the
/// native accessibility publication that frame hands the platform adapter announces every navbar control with a name and a
/// role the platform knows — the gaps a screen reader cannot recover from (ticket 26/09/23 slice WG10).
#[test]
fn a_painted_navbar_hands_the_platform_a_named_tree() {
    let theme = Theme::light();
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    shell.chrome.screen_w = 1440.0;
    SessionCtx::of(&mut shell).sync_dock_tabs();
    for (id, label) in [("fixture.leading.first", "First"), ("fixture.leading.second", "Second"), ("fixture.leading.third", "Third")] {
        shell.dock.dock_tabs.tabs_mut(PanelAnchor::TopLeft).push(DockTabNode::leaf(id, label, "box", 0));
    }
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut cursor = ShellChromeChildCursor::default();
    let walked = (0..16_384).take_while(|_| !ChromeViewCtx::of(&mut shell).render_navbar_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, 1440.0)).count();
    assert!(walked < 16_384 && shell.chrome.error.is_none(), "the navbar walk completes: {:?}", shell.chrome.error);
    let painted = input.staged_hits().iter().filter(|hit| hit.control_id.is_some()).count();
    PanelsViewCtx::of(&mut shell).publish_retained_hit_registry(&mut input);
    let publication = semio_renderer_wgpu_native_platform::native_accessibility::published_native_accessibility();
    let chrome = publication.windows.iter().find(|window| window.window_id == semio_renderer_wgpu_ui_engine_dump::chrome_ledger::SHELL_CHROME_ACCESSIBILITY_WINDOW_ID).expect("the chrome is announced to the platform");
    let census = semio_renderer_wgpu_native_platform::native_accessibility::native_accessibility_census(&publication);
    eprintln!("native accessibility census: painted controls {painted}, chrome nodes {}, {census:?}", chrome.nodes.len());
    let announced: Vec<&str> = chrome.nodes.iter().map(|node| node.key.as_str()).collect();
    for tab in ["fixture.leading.first", "fixture.leading.second", "fixture.leading.third"] {
        assert!(announced.contains(&tab), "the painted panel tab {tab} reaches the platform tree: {announced:?}");
    }
    assert!(census.nodes >= chrome.nodes.len() && census.focusable >= 3, "the platform can focus every painted panel tab: {census:?}");
    assert_eq!(census.unnamed_actionable, Vec::<String>::new(), "every control a reader can act on has a name");
    assert_eq!(census.unknown_roles, Vec::<String>::new(), "every node has a role the platform knows");
}

/// 🗺️ The area order of the shared table is React's document order: navbar, each panel's tabs and body, each window's
/// controls, frame stop and surfaces, footer; a surface without a Tab stop is skipped.
#[test]
fn the_ring_walks_navbar_panels_windows_and_footer_in_the_shared_order() {
    use semio_renderer_wgpu_shell_dock::KeyboardPlace;
    let law: Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/⌨️keyboard-areas/🧪️tests/🧫️fixtures/🔣️.json")).expect("keyboard areas fixture");
    let shell = &law["shell"];
    let strings = |value: &Value| value.as_array().expect("names").iter().map(|name| name.as_str().expect("name").to_string()).collect::<Vec<_>>();
    let surface_id = |name: &str| match name.split_once(':') {
        Some((window, "content")) => window.to_string(),
        Some((window, "measures")) => semio_renderer_wgpu_shell_chrome_state::window_measures_surface_id(window),
        Some((window, "actions")) => semio_renderer_wgpu_shell_chrome_state::window_actions_surface_id(window),
        _ => name.to_string(),
    };
    let anchors = shell["anchors"].as_array().expect("anchors");
    let windows = shell["windows"].as_array().expect("windows");
    let mut chrome: Vec<(KeyboardPlace, String)> = strings(&shell["footer"]).into_iter().map(|key| (KeyboardPlace::Footer, key)).collect();
    for window in windows {
        chrome.extend(strings(&window["chrome"]).into_iter().map(|key| (KeyboardPlace::Window(window["id"].as_str().expect("id").to_string()), key)));
    }
    let mut panels = Vec::new();
    for entry in anchors {
        let anchor = PanelAnchor::ALL[entry["anchor"].as_u64().expect("anchor") as usize];
        chrome.extend(strings(&entry["tabs"]).into_iter().map(|key| (KeyboardPlace::Panel(anchor), key)));
        panels.push((Some(anchor), entry["surface"].as_str().expect("surface").to_string()));
    }
    chrome.extend(strings(&shell["navbar"]).into_iter().map(|key| (KeyboardPlace::Navbar, key)));
    let stops: Vec<String> = strings(&shell["tabStops"]).iter().map(|name| surface_id(name)).collect();
    let dock: Vec<(Vec<usize>, String)> = windows.iter().enumerate().map(|(index, window)| (vec![index], window["id"].as_str().expect("id").to_string())).collect();
    let ring = semio_renderer_wgpu_shell_dock::keyboard_stop_order(&chrome, &panels, &dock, |surface| stops.iter().any(|stop| stop == surface));
    let expected: Vec<ShellKeyboardStop> = strings(&shell["order"]).iter().map(|stop| {
        let (kind, name) = stop.split_once(':').expect("kind");
        match kind {
            "chrome" => ShellKeyboardStop::Chrome(name.to_string()),
            "window" => ShellKeyboardStop::Window(dock.iter().find(|(_, id)| id == name).expect("window").0.clone(), name.to_string()),
            _ => ShellKeyboardStop::Surface(surface_id(name)),
        }
    }).collect();
    assert_eq!(ring, expected);
}
