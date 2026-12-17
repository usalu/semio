//! 🧮 Runs the native root-hygiene laws against pinned Rust artifacts.
extern crate self as semio_framework_replica_boundary;
extern crate self as semio_framework_repo_js_regex;

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🔤️normalize/🦀️.rs"]
pub mod normalize;
#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔡️js-regex/🦀️.rs"]
mod regex;
pub use regex::Regex;
#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/✅️verify/🧹️root-hygiene/🦀️.rs"]
mod root_hygiene;

fn main() {
    let root = std::env::args_os().nth(1).expect("root");
    let language = std::env::args().nth(2).expect("language");
    let _ = (root_hygiene::usage(&language), root_hygiene::missing_root(&language));
    match root_hygiene::run(std::path::Path::new(&root), &language) {
        Ok(line) => println!("{line}"),
        Err(lines) => {
            for line in lines { eprintln!("{line}"); }
            std::process::exit(1);
        }
    }
}
