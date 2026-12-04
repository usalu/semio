//! 🏗️ Index the shared operation catalogue when compiling the public command.

use std::{env, path::PathBuf};
#[path = "../../../../../../🔨️modules/🏃️process/🧰️tools/📖️registry/🦀️.rs"]
mod inventory_registry;

#[path = "../../🧭️repo-cli/🏃️script-runtime/🏠️namespace/🏭️metadata/🦀️.rs"]
mod namespace_metadata;


#[path = "../../../📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs"]
mod catalogues;

fn main() {
    inventory_registry::read(inventory_registry::SOURCE).expect("valid embedded tool registry and command owners");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    catalogues::write(&output);
    semio_framework_repo_cli_help_catalogue::write(&output);
    let package = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory"));
    let root = package.ancestors().nth(7).expect("checkout root");
    namespace_metadata::write_namespace_metadata(root, &output);
}
