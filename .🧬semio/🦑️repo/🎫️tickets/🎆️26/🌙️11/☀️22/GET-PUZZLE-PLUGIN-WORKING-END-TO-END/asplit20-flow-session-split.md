# asplit20 flow session split

Blocker: `semio-os-flow-host-session` measured 21 files and 263472 bytes against 32 files and 262144 bytes (`process.source.boundary-exceeded`). The limit was not raised.

## Measurement
The boundary counts authored bytes and files of the cfg-reached `mod` closure (`📥️source/🎟️admission/🟦️.ts`, `readRustSourceClosureV1`). Test modules are not counted. The largest reached subtrees were `⏱️eval-session` (about 126 KB), `🧾️eval-session-state` (28 KB), the receivers `📥️preview` (26 KB) and `📥️evaluation` (21 KB), `🔭️preview-status` (15 KB) and `🚦️eval-status` (14 KB).

## Split
The receivers read and write `FlowEvalSession` internals, and inherent impls cannot cross crates. So the session state and impls stay put and the leaves move out, with a one-way dependency direction.

- `semio-os-flow-host-preview-status` (`🔭️preview-status`): pure phase, progress, status and outcome values. About 15 KB, 1 file. It depends only on value and neural_engine.
- `semio-os-flow-host-receiving` (`📥️receiving`, `📥️preview`, `📥️evaluation`): completed-preview and evaluation-reply receivers. About 48 KB, 3 files. It depends on session and preview-status.
- `semio-os-flow-host-session` now depends on preview-status. It re-exports the nine `Preview*` names explicitly. It no longer includes the receivers.

The session crate drops to roughly 201 KB and 18 files, which is about 77% of the byte limit and 56% of the file limit. This is computed from file sizes, not from running the boundary.

The folders `📥️receiving` and `🔭️preview-status` already existed as untracked, unfinished crates from an earlier attempt. I completed them.

## Code changes
- The two receiver methods that lived on `FlowEvalSession` moved onto the receiver, because the session cannot name receiver types:
  - `FlowEvalSession::next_preview_tessellate_demands(&receiver, n)` became `receiver.next_session_demands(&session, n)`.
  - `FlowEvalSession::resolve_preview_tessellate(&mut receiver, ..)` became `receiver.resolve_into_session(&mut session, ..)`.
- New session accessors: `is_closing()` and `neural_cache_if_live()`.
- The testkit-only `FlowEvalSession::test_evaluation_cache_len` and `test_inspect_evaluation_cache_original` moved into the session crate (`⏱️eval-session/🦀️.rs`).
- The receivers use `session.field` through Deref instead of `session.state.field`.
- `semio-os-flow` (aggregate) re-exports the receiver names explicitly from the receiving crate.
- Plugin call sites in `🧊️generation3d/.../🧵️preview-eval/📥️tessellation/🦀️.rs` were updated.
- `⚖️laws` test sources use the receiving crate. `⚖️laws` and `semio-os-flow` gained dependencies on it, and `receiving`'s `testkit` feature forwards to session's `testkit`.
- Workspace members were added to `/home/deck/semio/Cargo.toml` and `🧰️framework/Cargo.toml`.

## Locks (offline `cargo update --workspace`)
Pre-images are in `🗑️generated`:
- `asplit20-1.lock.pre`: root `Cargo.lock`, which gained both crates.
- `asplit20-2.lock.pre`: `🧰️framework/Cargo.lock`, unchanged.
- `asplit20-3..35.lock.pre`: 33 `✏️s/**/Cargo.lock` files that contain the session crate, each refreshed.

## Verification (`repo capacity run --memory=3000`, `--jobs 1`, `CARGO_TARGET_DIR=.cache/s/ret`, `--offline --locked`)
- `cargo check -p preview-status -p session -p receiving` on the host: exit 0.
- Same three crates with `--target wasm32-unknown-unknown`: exit 0.
- `cargo check --tests -p semio-os-flow-host-laws -p semio-os-flow`: exit 0 (laws part compiled after fixing 4 test call sites).
- Not run: the laws test suite itself, the boundary rule itself, and the `repo run @semio-tech/puzzle-plugin:wasm` build. Plugin workspaces were not compiled, only their locks refreshed.

Wrapper: `asplit20-check.sh`. Logs are in `🗑️generated/asplit20-*.log`.
