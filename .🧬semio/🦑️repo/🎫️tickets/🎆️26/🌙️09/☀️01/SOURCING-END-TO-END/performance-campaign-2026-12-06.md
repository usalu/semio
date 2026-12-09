# Performance Campaign, December 6, 2026 Afternoon

## Starting point (15:41 CET)

- Retained Sourcing dev `settled-5` refused at overlay admission: 21.86 GB free against 23.41 GB required (20 GiB floor plus 1.94 GB source).
- Retained Hub `presence-hub-retained-cf` failed after 5 h 52 min of Cargo. Its captured cut held a mid-refactor xlsx `worksheet-pin` mutation source, and the live tree has since been fixed by its owner.
- [Phase timeline](dev-launch-phase-timeline.md): every Cargo artifact reported `fresh:false`. Compiled/reused units were 594/2 (settled-3), 577/19 (settled-5), 502/94 (ingress) and 1896/0 (Hub). Summed unit compile ran 4.2k–26.4k s.

## Root causes found and fixed this session

| Area | Root cause | Fix | Report |
| --- | --- | --- | --- |
| Cross-cut unit reuse | The path-sensitivity scan flagged units as embedding the cut path when they did not: 64-file reach bound, `quote!` templates, `#[cfg(test)]` code, `include_str!` data. `dsl_derive` and `semio_os_dsl` genuinely embedded the manifest dir, which invalidated every DSL consumer. | Exact scan with a rustc oracle; `dsl_derive` provenance resolves the producer at expansion time | [cargo-cross-cut-unit-reuse.md](cargo-cross-cut-unit-reuse.md) |
| Extension closures | Windows/Beams/Slabs linked the whole curation artifact (stdio family, ZIP, binary editor) to name their catalog contribution | New lean crate `semio-s-artifact-sourcing-curation-catalog`; 797 → 567 lock packages per extension | [sourcing-closure-reduction.md](sourcing-closure-reduction.md) |
| Production linking test crates | `semio-s-artifact-stdio-json` linked `-json-tests` for runtime codecs | New `semio-s-artifact-stdio-json-io`; the Sourcing hub dropped unused obj/png/stl/txt (737 → 711 crates) | [production-test-crate-separation.md](production-test-crate-separation.md) |
| Repo command latency | One awaited `lstat` per entry, a second per file; adoption and bounds reported no progress | Concurrent stat walker, real progress counts; `cache gc --dry-run` 421 s → 75 s, CAS adoption 99 s → 7.6 s; disk went from 32 to 55 GiB free | [repo-command-latency.md](repo-command-latency.md) |
| Open-ticket output deletion | The `trim`/`owner` actors of the ticket output guard could clear an open ticket's `🗑️generated` (it happened here during a real `cache gc`) | No automated actor may touch an open ticket; every removal writes an audit row; 450/450 tests | [open-ticket-output-protection.md](open-ticket-output-protection.md), [audit](generated-folder-deletion-audit.md) |
| Curation domain manifest | Off-by-one relative path to the new catalog crate | Fixed path | — |
| Root `Cargo.toml` | A stale concurrent writer twice re-added a duplicate `native-producer` member | Removed twice | — |

## In progress

- Incremental snapshot capture, clone-aware overlay admission, and memoized lock settlement in source cuts.
- Repo verification tooling: `exact managed workspace Source binding required`, `Cargo workspace path escapes repository`, `repo test-file` refusing (Vitest config), and the workspace-wide exclusive `cargo-preparation` lease (7+ min, blocks every other Cargo command).

## Overhead anatomy of one small task (19:25 CET)

`repo run @semio-tech/framework-schema:generate --exclude-dependencies`: the task itself ran 5.9 s, the command 530 s.

| Phase | Time |
| --- | --- |
| Source snapshot (183,299 files, 269 copied) | 13 s |
| Capacity admission queue (behind 4 GB edit-health and typecheck grants) | 230 s |
| Waiting for the single graph slice worker | 86 s |
| Graph slice read (cold, 55,367 observations, 0 memoized) | ~90 s |
| Nx owner custody and task | ~80 s |

Fourteen live changes had not been promoted, so agents' fixes reached no command until `SEMIO_REPO_SEAL=promote` (110 s).

## Observed live-tree churn

Seven live launches failed on transient shared-tree states: an undefined store-gate export, a dependent repointed before its crate existed, a root registry and `📜️script.ts` loader mismatch, an off-by-one path, a duplicate workspace member, the member roster changing mid-preparation, and a missing `memorySafetyActiveV1` export. The launch therefore runs `--source-cut` through [launch-sourcing-cut.sh](launch-sourcing-cut.sh), which retries only those transient pre-cut refusals.
