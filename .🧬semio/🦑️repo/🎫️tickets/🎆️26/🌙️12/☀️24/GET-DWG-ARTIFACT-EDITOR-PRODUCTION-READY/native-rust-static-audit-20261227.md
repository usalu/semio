# Native Rust static audit — 2026-12-27

Scope: current AC1024 editor `shapes`, `preview`, `interaction`, and `hatch-pick` source; read-only review, no compiler or build run. The working tree may change concurrently.

- `EllipseAxes` is public in the support crate's public `shapes` module. Its `from_points`, `parameter`, and `point` methods and the `major` and `ratio` fields used across the crate boundary are public. The editor crate re-exports that module and both callers import it.
- Both `match search.component(...)` sites cover `Ring`, `Dangling`, `Ambiguous`, and `None`.
- No additional definite compile error was identified by this focused static review. This does not establish that the dependency closure compiles.
- For a low-cost syntax-only screen, the ticket already contains `check-rust-syntax.mjs`, which uses the installed Rust tree-sitter grammar; it cannot detect Rust visibility, type, borrow, or exhaustive-match errors. `repo limits <paths>` checks certain structural errors without compiling. For complete Rust diagnostics, `repo prelaunch <project> --configuration=release` or the already-running managed build is necessary; do not start a parallel compilation under the current capacity pressure.
- The registered Node tool attempt was queued because capacity was unavailable and was cancelled; no build was started.
