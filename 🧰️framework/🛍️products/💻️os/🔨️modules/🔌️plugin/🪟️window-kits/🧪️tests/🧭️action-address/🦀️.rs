//! 🔬️ The one rule of an action address over the language-agnostic fixture: the app scope and each window scope.

use super::*;

#[test]
fn an_address_names_a_declaration_or_the_scopes_that_would() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/action-address.json")).expect("fixture");
    let definition: semio_framework::AppDefinition = serde_json::from_value(fixture["app"].clone()).expect("app");
    let registry = AppActionRegistry::from_definition(&definition);
    for row in fixture["rows"].as_array().expect("rows") {
        let (scope, action) = (row["scope"].as_str().expect("scope"), row["action"].as_str().expect("action"));
        let declared = ::semio_framework_async::poll::resolve_ready(registry.addressed_action(scope, action)).is_some();
        assert_eq!(serde_json::json!(declared), row["declared"], "{scope} {action}");
        if !declared {
            let fault = registry.address_fault(scope, action);
            assert_eq!(fault.code.0, ADDRESS_UNKNOWN_FAULT_CODE);
            assert!(registry.action_scopes(action).iter().all(|scope| fault.message.contains(scope)), "{}", fault.message);
        }
    }
}
