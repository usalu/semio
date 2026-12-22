#![allow(dead_code)]
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/identity.rs"]
mod identity;
#[test]
fn a_new_release_must_update_its_dispatcher() {
    assert_eq!(identity::promotion(true, true, |_| false), identity::Promotion::Replace);
}
#[test]
fn a_prototype_must_not_replace_a_release() {
    assert_eq!(identity::promotion(true, false, |_| true), identity::Promotion::Keep);
}
#[test]
fn a_release_replaces_a_prototype() {
    assert_eq!(identity::promotion(false, true, |_| false), identity::Promotion::Promote);
}
