//! 🧬️ Runs the owned framework schema projection without a workspace build.
include!(env!("SEMIO_MANIFEST_PROJECTION"));
fn main() { validate().expect("valid schema metadata"); print!("{}", render_typescript()); }
