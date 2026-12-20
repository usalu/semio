//! 🏗️ Compiles exact help data and lookup ranges from the owned catalogues.

use std::{env, path::PathBuf};

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    semio_framework_repo_cli_help_catalogue::write(
        &output,
        include_str!("../../../../🌳️command-tree/root.json"),
        include_str!("../../../../../../🚀️launcher/🗂️registry/🔣️.json"),
    );
}
