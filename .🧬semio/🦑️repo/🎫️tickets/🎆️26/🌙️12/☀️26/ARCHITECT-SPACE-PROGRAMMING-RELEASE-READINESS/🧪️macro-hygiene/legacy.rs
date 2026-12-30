use hygiene_owner::{legacy_dispatch, Inner, PluginApp};
enum Wrapper { Inner(Inner) }
legacy_dispatch!(Wrapper);
fn main() { let _ = Wrapper::Inner(Inner).handoff(); }
