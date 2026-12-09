# Brief: port the `repo schema` subcommands from TypeScript to Rust

Read first: `/Users/ueli/Documents/semio/CLAUDE.md` (follow it in full, except: do NOT open/close/reopen tickets, do not touch goals), and
`workspace-port-a.md`, `workspace-port-b.md`, `workspace-port-c.md` in the ticket folder
`/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END` (root-level scripts and reports there; throwaway logs only in `🗑️generated/`, delete them when done).

## Goal
`repo schema <sub>` must run natively in Rust with the same output, ordering, files written and exit codes as the TypeScript command
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🟦️.ts` (class `SchemaScript`) and its helper modules. The TS is the ORACLE: write
language-agnostic JSON vectors (schema-first; JSON schema beside the vectors) recorded from running the TS (bun; the repo bun is at
`/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun`), plus a comparison of the real command output
on the real checkout (TS vs native) where feasible. Where a third-party library can reproduce the output independently (e.g. Ajv for draft-07), use it in a test.
Port faithfully including quirks (byte-wise sorting, NFC normalisation, localeCompare cases: document any approximation precisely and prove it on the real repo).
No comments inside function bodies, concise code, every docstring starts with a unique emoji, messages in en AND de with no default language (the `Context.say` helper).
No external runtime crates beyond what the workspace already uses (serde_json is available; check `Cargo.toml` `[workspace.dependencies]` and what existing crates use before adding any; hashing: `semio_framework_hash`).
Support cancellation (`context.stopped()`) between files/modules and progress lines on stderr for expensive loops.

## Architecture (already stubbed, building)
Router crate: `📚️library/🎛️commands/🧬️schema/📦️packages/🦀️rust` (`semio-framework-repo-command-schema`, lib `🧬️schema/🦀️.rs`): `dispatch(context, segments, runner, out, err)`;
a subcommand runs natively when its name is in `pub const NATIVE` (currently empty: change the array length/type as needed) and otherwise falls through to the TS owner
(`repo run repo-schema-commands:schema-run`). Stub crates, each `pub fn run(context:&Context, args:&[String], out:&mut dyn Write, err:&mut dyn Write)->i32`, where `args[0]` is the subcommand:
- catalog: `📚️library/🔍️discovery/🧾️schema-scope-catalog/📦️packages/🦀️rust` (crate `semio-framework-repo-schema-catalog`, lib `🧾️schema-scope-catalog/🦀️.rs`): generate, check, docs, audit, verify, entries.
- twins: `📚️library/🎛️commands/🧬️schema/🧬️twin-projection/📦️packages/🦀️rust` (`semio-framework-repo-schema-twins`): `twins generate|check|annotate`.
- parsers: `📚️library/🎛️commands/🧬️schema/🪞️parser-projection/📦️packages/🦀️rust` (`semio-framework-repo-schema-parsers`): `parsers report|apply|check`.
- router crate itself: compile, oracle, test, runtime-graph and the final cut-over.
`Context` is `semio_framework_repo_command_context::Context { root, language, cancelled }` (crate `📚️library/🎛️commands/🧰️context`). Further crates/modules you need (taxonomy
reader, path matcher, tokenizer, ...) may be added as new crates next to the TS they replace (copy a stub's `Cargo.toml`; register the member in the root
`/Users/ueli/Documents/semio/Cargo.toml` `members` and as a path dependency where used by editing with an exact python/str replace after RE-READING the file; others edit the same files concurrently).
Check first whether a Rust implementation of a helper already exists in the repo (e.g. a Rust Rust-tokenizer under `🧰️framework/🔨️modules/📚️compiler/📖️syntax/🦀️rust`, the draft-07 validator `semio_framework_schema_validator`, taxonomy readers in the cli crate) and reuse it behind an interface.
Own ONLY your files; never edit a file owned by another stream except to add your crate member/dependency lines. When your subcommands are done and proven, add their names to `NATIVE` (re-read the router file first; keep other streams' names).
Do NOT delete the TS yourself; the coordinator deletes it after all streams passed. The TS helper modules stay until then.

## Rules of the shared worktree
Never run git write commands (read-only git is fine). Re-read a file right before editing it. Never edit AGENTS.md. Files replicate to 50 machines in ~1s: do not leave half-written code that breaks `cargo build` of the cli for others for long (write your crate in a scratch copy under the ticket folder, or keep the lib compiling at every save).
BUILD RECIPE (plain cargo is blocked), the only target dir, `-j2`, never pipe cargo into `head`:
`cd /Users/ueli/Documents/semio && env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/488466868768/scratchpad/t nice -n 10 cargo build -j2 -p semio-framework-repo-cli --bin repo > LOG 2>&1`
and the same with `cargo test -j2 -p <your crate>`. The cargo lock is shared: builds queue behind other agents; if someone else's half-done edit breaks a compile, wait a minute and retry. Run long commands in the background and poll their output files (a foreground command is killed at ~10 min).
Do not run `repo schema generate|twins generate|parsers apply|docs` WITHOUT `--check`/report mode on the real checkout unless your brief says so (they rewrite thousands of shared files). Compare TS and native on a COPY of the inputs or with check/report/`--out` modes.
Paths: keep every path under 256 characters.

## Report
Write `workspace-port-c-<stream>.md` in the ticket folder: what is native, vectors, TS-vs-native comparison evidence (commands and results), known gaps, every changed file (absolute paths). Final chat message: concise, essentials only.
