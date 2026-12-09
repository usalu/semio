//! 🪝️ The portable `sh` git hooks of the micro-commit workflow.

use super::git::Git;
use std::path::Path;

const POST_WIPE_HOOKS: [&str; 4] = ["post-commit", "post-checkout", "post-merge", "post-rewrite"];

fn seed_empty_gk() -> String {
    format!(
        "compose_micro_commit_seed_empty_gk() {{
  GIT_DIR=$(git rev-parse --git-dir 2>/dev/null) || return 0
  GK_TEMPLATE=\"$GIT_DIR/{}\"
  if [ -d \"$GIT_DIR\" ]; then
    for f in \"$GIT_DIR\"/gkcommittemplate*; do
      [ -e \"$f\" ] || continue
      rm -f \"$f\" 2>/dev/null || true
    done
  fi
  : >\"$GK_TEMPLATE\" 2>/dev/null || true
  git config --local commit.template \"$GK_TEMPLATE\" 2>/dev/null || true
}}",
        super::prepared_message::GK_COMMIT_TEMPLATE_FILE
    )
}

fn disable_prepare() -> String {
    format!(
        "{}
compose_micro_commit_disable_prepare() {{
  GIT_DIR=$(git rev-parse --git-dir 2>/dev/null) || return 0
  for f in \"$GIT_DIR\"/compose-micro-commit-*; do
    [ -e \"$f\" ] || continue
    rm -f \"$f\" 2>/dev/null || true
  done
  compose_micro_commit_seed_empty_gk
}}",
        seed_empty_gk()
    )
}

fn wipe_full() -> String {
    format!(
        "{}
compose_micro_commit_wipe() {{
  GIT_DIR=$(git rev-parse --git-dir 2>/dev/null) || return 0
  compose_micro_commit_seed_empty_gk
  for msg in COMMIT_EDITMSG MERGE_MSG SQUASH_MSG; do
    if [ -f \"$GIT_DIR/$msg\" ]; then
      : >\"$GIT_DIR/$msg\" 2>/dev/null || true
    fi
  done
  if [ -d \"$GIT_DIR\" ]; then
    for f in \"$GIT_DIR\"/compose-micro-commit-*; do
      [ -e \"$f\" ] || continue
      rm -f \"$f\" 2>/dev/null || true
    done
  fi
}}",
        seed_empty_gk()
    )
}

const RESOLVE_REPO_CLI: &str = "compose_resolve_repo_cli() {
  ROOT=\"$1\"
  if [ -n \"$REPO_CLI_BIN\" ] && [ -x \"$REPO_CLI_BIN\" ]; then
    echo \"$REPO_CLI_BIN\"
    return
  fi
  LAUNCHER_CLI=\"${XDG_DATA_HOME:-$HOME/.local/share}/semio/launcher/bin/repo\"
  if [ -n \"$HOME\" ] && [ -x \"$LAUNCHER_CLI\" ]; then
    echo \"$LAUNCHER_CLI\"
    return
  fi
  REPO_CLI=$(command -v repo 2>/dev/null) || return
  if [ -n \"$REPO_CLI\" ] && [ -x \"$REPO_CLI\" ]; then
    echo \"$REPO_CLI\"
  fi
}";

/// 🪝️ Renders one portable `sh` git hook with LF line ends.
pub fn render_micro_commit_git_hook(name: &str) -> String {
    let post_wipe = POST_WIPE_HOOKS.contains(&name);
    let mut lines: Vec<String> = vec![
        "#!/usr/bin/env sh".to_owned(),
        if post_wipe { wipe_full() } else { disable_prepare() },
        "ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || exit 0".to_owned(),
        "cd \"$ROOT\" || exit 0".to_owned(),
        "GIT_DIR=$(git rev-parse --git-dir 2>/dev/null) || exit 0".to_owned(),
        RESOLVE_REPO_CLI.to_owned(),
    ];
    let tail: &[&str] = if post_wipe {
        &["CLI=$(compose_resolve_repo_cli \"$ROOT\")", "[ -n \"$CLI\" ] && \"$CLI\" micro-commit reset 2>/dev/null || true", "compose_micro_commit_wipe", "exit 0"]
    } else {
        &[
            "[ ! -f \"$GIT_DIR/compose-micro-commit-active\" ] && {",
            "  compose_micro_commit_seed_empty_gk",
            "  exit 0",
            "}",
            "CLI=$(compose_resolve_repo_cli \"$ROOT\")",
            "[ -z \"$CLI\" ] && { compose_micro_commit_disable_prepare; exit 0; }",
            "\"$CLI\" micro-commit prepare-commit-msg \"$1\" \"$2\" 2>/dev/null || compose_micro_commit_disable_prepare",
            "exit 0",
        ]
    };
    lines.extend(tail.iter().map(|line| (*line).to_owned()));
    format!("{}\n", lines.join("\n"))
}

fn write_hook(path: &Path, body: &str) {
    let _ = std::fs::write(path, body.replace("\r\n", "\n"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755));
    }
}

/// 🔧️ Installs the hooks into `.git/hooks` and the shared hooks folder, and drops a stale pre-commit.
pub fn install_micro_commit_git_hooks(git: &Git) {
    let hooks_dir = git.root.join(".git").join("hooks");
    let repo_hooks_dir = git.root.join("\u{1F9F0}\u{FE0F}framework").join("\u{1F6CD}\u{FE0F}products").join("\u{1F991}\u{FE0F}repo").join("\u{1FA9D}\u{FE0F}hooks");
    let _ = std::fs::create_dir_all(&hooks_dir);
    let _ = std::fs::create_dir_all(&repo_hooks_dir);
    for name in POST_WIPE_HOOKS.iter().copied().chain(["prepare-commit-msg"]) {
        let body = render_micro_commit_git_hook(name);
        write_hook(&repo_hooks_dir.join(name), &body);
        write_hook(&hooks_dir.join(name), &body);
    }
    let _ = std::fs::remove_file(hooks_dir.join("pre-commit"));
    let _ = std::fs::remove_file(repo_hooks_dir.join("pre-commit"));
}
