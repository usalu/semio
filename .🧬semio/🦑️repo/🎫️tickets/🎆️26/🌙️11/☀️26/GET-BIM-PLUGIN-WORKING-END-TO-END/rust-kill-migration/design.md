# Rust Kill Migration Design

Nothing here is compiled or applied. Cargo builds wait for the coordinator's release after run 13.

## Shared function

Crate `semio-framework-process-owned-child` (`🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust`, lib `🦀️.rs`) already owns `kill_record::record_kill`. The staged `termination-🦀️.rs` is the whole lib file with one new function and a unix test:

`pub fn kill_child(child: &mut Child, reason: &str) -> io::Result<()>` records sender, target pid, `KILL` and reason in the shared kill journal, then calls `child.kill()` (SIGKILL on unix, TerminateProcess on Windows).

Apply: copy `termination-🦀️.rs` over the crate lib.

## Call sites

`migrate.py` (dry run by default, `--apply` writes; run from the repository root) rewrites `child.kill()` to `semio_framework_process_owned_child::kill_child(&mut child, "cancellation")` in the 21 Rust files of the raw-senders list that spawn a child and kill it. Test modules after `#[cfg(test)]` are left alone. All call sites name the variable `child`; a `&mut Child` parameter coerces.

## Dependencies (stated honestly)

Only `🌐️download` and `🎒️fleet-archive` already depend on the crate. Setup, schema, code-style, authoring command, build and queue depend on `semio-framework-repo-workspace` only. Stdio, cpp, watch, cargo-gate, generated-sources, lock, schema-commands, tools, growth-client and the rest have neither. The script therefore adds one path dependency line to the owning `Cargo.toml` of each crate that lacks it. It is a new dependency edge for most crates, which the sealed graph and `Cargo.lock` regeneration must absorb in the first cargo build after release.

## Not migrated by the script (listed as manual)

- `📋️native-read/🚰️pipe.rs` and `🪟️windows-read/🚰️pipe.rs` (wgpu): raw `kill(pid, SIGKILL)` through FFI, or a `kill(&mut self)` wrapper; call `record_kill` before the FFI call or use `kill_child` where a `Child` exists.
- `🖥️os` test-policy: `interrupt_self` sends SIGINT to itself; record with `record_kill(own pid, "INT", "test-interrupt")`.
- warden `⏸️pause`: pause path already goes through the recorded port; its `kill` is test-only.
- pty, supervisor, mcp, rendezvous, shard transports, termination, identity, admitted unix: other signal forms (`libc::kill`, process groups); review one by one after the first build.

## Verification after release

1. `migrate.py` dry run, then `--apply`.
2. One `repo test-file` on the termination crate (runs `kill_child_tests`).
3. One cargo gate over the 21 crates, then re-run the raw-senders guard and shrink `files.txt` by the migrated files.
