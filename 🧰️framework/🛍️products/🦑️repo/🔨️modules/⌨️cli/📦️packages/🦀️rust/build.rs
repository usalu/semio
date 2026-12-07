//! 🏗️ Index the shared operation catalogue when compiling the public command.

use std::{env, path::PathBuf};
use semio_framework_tool_registry as inventory_registry;

#[path = "../../../📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs"]
mod catalogues;

fn main() {
    inventory_registry::read(inventory_registry::SOURCE).expect("valid embedded tool registry and command owners");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    catalogues::write(&output);
    semio_framework_repo_cli_help_catalogue::write(
        &output,
        include_str!("../../🧭️repo-cli/🌳️command-tree/root.json"),
        include_str!("../../../🚀️launcher/🗂️registry/🔣️.json"),
    );
}
