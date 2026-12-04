//! 🎫️ Serves the production repository port for an explicit private test workspace.
use semio_framework_repo_cli_mcp_verb::RepoRepository;
use semio_framework_repo_mcp::{serve_workspace,Profile};
use std::path::PathBuf;
fn main() {
    let path = PathBuf::from(std::env::args_os().last().unwrap());
    serve_workspace(RepoRepository::open(&path, Profile::Codex), Profile::Codex, path).unwrap();
}
