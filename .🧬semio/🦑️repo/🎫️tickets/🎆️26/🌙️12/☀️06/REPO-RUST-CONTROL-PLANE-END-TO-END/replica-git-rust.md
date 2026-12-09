# 🌿️ Replica git: Rust port (`semio-framework-replica-git`)

Package: `🌿️git/📦️packages/🦀️rust` (lib `🌿️git/🦀️.rs`, member of the root workspace). Size gate (32 files / 262144 bytes / 4000 lines) declared in the manifest.

## Ported (verified: `cargo test -p semio-framework-replica-git`, 15 passed)
- Pure: `index_realm`, `branch_ref`, `stage_retry_delay`, `candidates`, `pins_hash`, pins/view pins. Fixture `🧭️pure.json` (TS-generated, now also asserted in TS by `🧪️tests/🧭️pure.ts`, bun: 2 pass).
- View: `parse_git_view`, `assemble_view`, `view_scratch` against `🪟️view.json` and `🧽️view-scratch`.
- fsmonitor bound (`Ports` trait, fake ports) against `🧯️fsmonitor.json`.
- Daemons: clients, activity, verdicts, memory text, retirements (parse/record/bounded to 200), en/de lines, windows table, scenarios with fake ports, cancellation.
- `Runner` trait + `Process` (pins, private config, timeout, cancel); `resolve_git`.
- Plumbing: write/observe/diff/read tree, `update_index` body format (fake runner), missing objects, register fold. Fold fixtures equal the Python oracle trees and the expected listings, using real git.
- Sweep: tmp-file sweep (1 h silence) and stale multi-pack-index fixture, real git.
- Linearize: real-git integration (Linear, Ahead, Rewritten on top of incoming, Retry).
- Schema: pins and timings moved into the git schema JSON; TS reads them from there too.

## Not ported (remains)
`normaliseGitConfigV1`, `gitGuardsV1`, `gitStateV1`, observe-index/presence, `gitViewV1`/`gitViewDeltaV1` process parts, `spellingV1`, `volumeV1`, `trackedEntriesV1`, `crlfScriptsV1`, `gitBrokenV1`, `repairGitConfigV1`, `repairGitShallowV1`, `publishIndexV1`, `applyIndexV1`, `verifyIndexV1`, `stageObjectsForApplyV1`, rebase request/stage health, `clearInfoExcludeV1`, `unmergedV1`.

## Not verified
Size gate not measured by the repo tool; TS tests beyond `🧭️pure.ts` not re-run after the schema constant move; Python oracle for fold used when `python3` was available.

## Second pass: process-backed parts (cargo test: 35 passed; bun test of all four git TS test files: 92 pass)
Size gate measured by hand: 15 Rust files, 212592 bytes, 3095 lines (limits 32 / 262144 / 4000), so one crate still fits; the next big port needs a second crate.

- `🩹️heal`: `git_present`, `normalise_git_config`, `clear_info_exclude`, `git_broken` (fake-runner order test), `repair_git_config`, `repair_git_shallow`, `tracked_entries`, `crlf_scripts`, `unmerged`, `rebase_requested`/`request_rebase`. Real-git tests mirror `🔧️config.ts`.
- `🛡️guards`: `volume`, `spelling`, `git_version`, `unsafe_links`, `git_guards` (same counts and samples as the TS guard test, win32 budget included).
- `🔭️observe`: `git_view`, `git_view_delta` (delta equals a full read over a step sequence; refusal cases return `None`).
- `📮️stage`: `Stage` (per-worktree state instead of process globals) with `publish`, `apply`, `verify`, `snapshot`, `git_state`, `index_certified`, stage health record (`stage_health`, same JSON file and validation), `stage_objects_for_apply`; the replica reaches its tables through the `Host` trait, tests use an in-memory host over real git.
- TS: no edit this pass; the existing TS git tests were re-run (92 pass).

### Differences from the TS twin
- The TS verdict caches of `gitPresentV1` (60 s positive / negative cache, stamps of config and git executable) and of `gitStateV1` (ref stamp cache, 5 min refresh) are not ported; the Rust calls always ask git. `git_state` keeps the before/after ref and index stamp checks.
- The case-ignore result of `gitGuardsV1` is not kept for an hour.
- Hlc ordering in tests uses a 21-char stand-in `<ms>-<counter>-<origin>`; production hlc strings come from the journal crate.

### Not done / not verified
- Scenarios of the TS file not mirrored in Rust: the two-member shared-observed-object test, the `GIT_CONFIG_*` environment hostility test of the view, the multi-round `applyIndexV1` rebase scenarios beyond those listed, voided-register keeping on rebase (`keep_voided` is written, not tested), stale `index.lock` repair, `hydrate` callback path.
- `spellingV1` NFD/case variants are only asserted on the volume the tests run on (macOS case-insensitive branch asserted, Linux branch untested).
- Windows branches (symlink probe, `modeless`) compile-gated only.
