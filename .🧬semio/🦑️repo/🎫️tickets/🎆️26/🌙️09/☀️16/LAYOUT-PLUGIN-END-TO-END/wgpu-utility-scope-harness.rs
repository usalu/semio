extern crate self as semio_framework;
extern crate self as semio_renderer_wgpu_shell_dock;
struct UtilityDefinition { id: String }
struct WindowKindDefinition { id: String, utilities: Vec<String> }
struct AppDefinition { utilities: Vec<UtilityDefinition>, window_kinds: Vec<WindowKindDefinition> }
struct WindowScopeInstanceV1 { id: String, window_kind_id: String }
pub fn resolve_window_utilities<'a>(app: &'a AppDefinition, window_kind: &semio_framework::WindowKindDefinition) -> Vec<&'a semio_framework::UtilityDefinition> {
    use std::collections::HashSet;
    let referenced: HashSet<&str> = app.window_kinds.iter().flat_map(|window| window.utilities.iter().map(|utility_ref| utility_ref.as_str())).collect();
    let mut resolved: Vec<&'a semio_framework::UtilityDefinition> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for utility_ref in &window_kind.utilities {
        if let Some(utility) = app.utilities.iter().find(|utility| utility.id == utility_ref.as_str()) {
            if seen.insert(utility.id.as_str()) {
                resolved.push(utility);
            }
        }
    }
    for utility in &app.utilities {
        if !referenced.contains(utility.id.as_str()) && seen.insert(utility.id.as_str()) {
            resolved.push(utility);
        }
    }
    resolved
}
fn utility_keybinding_window<'a>(app: &semio_framework::AppDefinition, mounted: &[WindowScopeInstanceV1], focused: Option<&'a str>, utility_id: Option<&str>) -> Option<&'a str> {
    let window_id = focused?;
    let utility_id = utility_id.filter(|id| !id.is_empty())?;
    let instance = mounted.iter().find(|window| window.id == window_id)?;
    let kind = app.window_kinds.iter().find(|kind| kind.id == instance.window_kind_id)?;
    semio_renderer_wgpu_shell_dock::resolve_window_utilities(app, kind).iter().any(|utility| utility.id == utility_id).then_some(window_id)
}
fn main() {
 let app = AppDefinition { utilities: vec![UtilityDefinition { id: "pan".into() }, UtilityDefinition { id: "orphan".into() }], window_kinds: vec![WindowKindDefinition { id: "blueprint".into(), utilities: vec!["pan".into()] }, WindowKindDefinition { id: "other".into(), utilities: vec![] }] };
 let mounted = vec![WindowScopeInstanceV1 { id: "one".into(), window_kind_id: "blueprint".into() }, WindowScopeInstanceV1 { id: "two".into(), window_kind_id: "other".into() }, WindowScopeInstanceV1 { id: "unknown".into(), window_kind_id: "missing".into() }];
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("one"), Some("pan")), Some("one"));
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("two"), Some("pan")), None);
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("two"), Some("orphan")), Some("two"));
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("closed"), Some("pan")), None);
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("unknown"), Some("pan")), None);
 assert_eq!(utility_keybinding_window(&app, &mounted, None, Some("pan")), None);
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("one"), None), None);
 assert_eq!(utility_keybinding_window(&app, &mounted, Some("one"), Some("")), None);
 println!("utility scope checks passed");
}
