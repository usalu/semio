# TXT Runtime Carve (2026-12-04): reverted, not landed

## Outcome
The carve was written live, then fully reverted on the coordinator's decision. No measurements exist: the baseline build and the lock regeneration never left the capacity gate. The live tree is back to its pre-carve state and `repo limits` on the txt workspace, `📋️build-owners.json` and `🔒️dependencies.json` reports 0 over (5 near, all pre-existing source-line or unit warnings). The staged redo (`repo land checkout`, stage typecheck/test, timed compiles from the stage, `repo land`) was NOT done.

## Recorded baseline (last release, supplied by the coordinator)
`semio-s-artifact-stdio-txt-tests`, wasm32-wasip2 release: 66.7 s, 1,567 MiB peak. After: not measured.

## Design (for the staged redo)
Three packages replace `semio-s-artifact-stdio-txt-tests`, all under `🏅️standards/🔖️utf-8/🪆️subsets/✳️any/`:
- `📜️contract/📦️packages/🦀️rust` -> `semio-s-artifact-stdio-txt-contract`. Re-exports the schema, mutations and inferences crates (`schema`, `TxtSnapshot`, `TxtMutation`, `TxtDiff`, `STDIO_TXT_DOCUMENT_SCHEMA`), `examples`, `editor::txt::{edit_rules, modes::edit}`, and owns `artifact_kind()` (source `📜️contract/🦀️.rs`, moved out of `🏅️standards/🔖️utf-8/🦀️.rs`).
- `✏️editor/📦️packages/🦀️rust` -> `semio-s-artifact-stdio-txt-editor`. Mounts the existing `✏️editor/🦀️.rs` (with natural, natural-output, natural-request, edit-rules tests) as `editor::txt` and re-exports contract items at its root so `crate::` paths in the sources stay unchanged. Dependencies: pack, artifact-reference, diagnostic, job, value, value-derive, os-kernel, plugin, stdio-contract, ui-locale, 2d-compute, txt-contract; dev: async-macros, serde_json, test-oracle, ui-scene, plugin/os-kernel test features.
- `🏃️runtime/📦️packages/🦀️rust` -> `semio-s-artifact-stdio-txt-runtime` (was `🧬️schema/🧪️tests/🔬️unit/📦️packages`). Keeps `TxtApps`, declaration, codec, IO registry, standard, subset, viewer and the authored `#[cfg(test)]` mounts; depends on contract and editor; `editor::txt` is `pub use semio_s_artifact_stdio_txt_editor::editor::txt::*`. Mirror `#[path]` ups shrink by 2 (6 to the standard, 4 to the subset root).
- Consumer path stability: `semio-s-artifact-stdio-txt` only swaps the dependency name in its `Cargo.toml` and `🦀️.rs`.

## Files the carve touched (all reverted)
Moved/created/removed: the three package dirs above. Edited: `🔤️txt/Cargo.toml` (members), `🔤️txt/📦️packages/🦀️rust/{Cargo.toml,📜️script.ts}`, `🔤️txt/🦀️.rs`, `🏅️standards/🔖️utf-8/🦀️.rs`, `📋️build-owners.json`, `🔒️dependencies.json` (serde_json users), the profile schema and its `release-codegen.json` fixture (codegen override package name), native-build admission schema and paths fixture.

## Why the redo is not done
About 105 Cargo.lock files (every workspace that reaches the txt artifact, plus `🌎️hub`, the repo root and `🧰️framework`) must change. `repo limits` prescribes `repo cargo ... -- generate-lockfile --manifest-path <ws>/Cargo.toml`; that command works on the live tree through a source snapshot (about 60 s) and waited more than 10 minutes behind the capacity gate for the single txt workspace without finishing. I did not verify whether it can target a stage. Regenerating all locks one by one would leave a live carve inconsistent for too long.

## Next steps
1. Confirm whether lock generation can run against a stage; if not, land sources and locks in one `repo land batch` after generating locks per workspace off-peak.
2. Recreate the three packages in a stage (design above), check with `repo stage typecheck` and `repo stage test`, then timed wasm32-wasip2 release compiles of contract, editor, runtime. Keep only if the largest unit's peak or wall time drops below 1,567 MiB or 66.7 s.

## Staged redo (2026-12-04, second pass): stage built, NOT ready to land

Stage: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/🗑️generated/s` (rebuild from scratch with `stdio-txt-carve-stage.py <stage>` after `repo land checkout` of the 14 edited paths). The live tree was not touched.

### Stage file list (paths below `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/`, A = `🏅️standards/🔖️utf-8/🪆️subsets/✳️any/`)
- New: `A/📜️contract/🦀️.rs`, `A/📜️contract/📦️packages/🦀️rust/{Cargo.toml,🦀️.rs}`, `A/✏️editor/📦️packages/🦀️rust/{Cargo.toml,🦀️.rs}`, `A/🏃️runtime/📦️packages/🦀️rust/{Cargo.toml,🦀️.rs,🪞️mirror/🦀️.rs}`.
- Deleted: the three files of `A/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/`.
- Edited: `Cargo.toml`, `📦️packages/🦀️rust/{Cargo.toml,📜️script.ts}`, `🦀️.rs`, `🏅️standards/🔖️utf-8/🦀️.rs` (artifact_kind moved to contract); repo root `📋️build-owners.json`, `🔒️dependencies.json`; build profile schema and `release-codegen.json` fixture; native-build admission schema and paths fixture (package name `-tests` to `-runtime`).

### Gate results
- `repo stage lock`: FAILED twice (287 s, 168 s). 189 of 290 Cargo workspaces depend on a staged manifest; the first one (`✏️s`) was killed both times with SIGKILL by the host memory warden (reason danger, trigger compressed/swapping) while the Play release runs. No lock is staged.
- `repo stage typecheck`: cancelled while waiting for 4096 MB at the capacity gate (swap crowded); no verdict.
- `repo stage test`, limits on the overlay: not run (locks missing; limits would report every unresolved lock).
- No `repo stage cargo`, `repo cargo` or `repo land` was run.

### Pending commands (run once the Play release has finished and the host has headroom)
1. `repo stage lock <stage>` (189 workspaces; resumable only by rerun), then `repo stage typecheck <stage>` and `repo stage test <stage>`; check the overlay with `repo limits` on the staged manifests (expect 0 over).
2. Timed compiles, one at a time, each `/usr/bin/time -l repo stage cargo <stage> --store=shared --configuration=release -- build -p <pkg> --target wasm32-wasip2` for `semio-s-artifact-stdio-txt-contract`, then `-editor`, then `-runtime`; record max RSS and wall time.
3. Keep only if the largest of the three beats 1,567 MiB or 66.7 s; then `repo land <stage>` (add `--rebase` if live bases moved). Otherwise discard the stage and keep the revert.
