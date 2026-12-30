use hygiene_owner::{hygienic_dispatch, Inner, PluginApp};
enum Wrapper { Inner(Inner) }
hygienic_dispatch!(Wrapper);
fn main() { assert_eq!(Wrapper::Inner(Inner).handoff().0, 7); }
