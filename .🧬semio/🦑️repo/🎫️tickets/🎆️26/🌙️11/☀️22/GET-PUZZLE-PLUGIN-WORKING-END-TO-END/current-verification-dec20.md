# Puzzle verification on December 20

The existing ticket is open again. Its historical closure recorded component and browser-core successes from older snapshots. The current source and the required React lifecycles in English and German still need acceptance evidence.

## Current checks

| Gate | Result |
| --- | --- |
| Puzzle JS Vitest | 15 files and 58 tests passed |
| 2D, 3D, and 5D graph generation and SQLite source checks | Passed using native fallback |
| 5D React, Puzzle composition fill policy and browser contribution | Passed, including 73 fill-policy checks |
| 5D lifecycle scenario registration | One test passed. The browser steps require a running app |
| Component peak-profile tests | Three passed after switching the consumer from the missing export to the existing owner and profile planner |
| Scheduler standing | Nine tests passed, including the independent 600-case Python oracle |
| Remote test memory | Six tests passed, covering the catalogue, Python oracle, recorded memory, explicit overrides and placement budget |
| Remote pins and worker closure | 13 tests passed, with 135 assertions |
| Sealed child snapshot and custody | 11 tests passed, including reading exact bytes on descriptor 3 |
| Snapshot lane identity | Ten tests passed, including the independent pathlib oracle and rejection of a foreign workspace after the receipt is cached |
| Operation catalogue | Schema validation passed. The broader suite was 22/23, with empty JSON output from the Nx task-graph oracle |

## Runtime evidence

- 3D activation run `20261220T045017957Z-2-pihsmb` promoted the preflight kernel after the missing component-profile, scheduler standing, pin, and measured-memory exports were repaired. It then failed when the captured child got zero bytes on descriptor 3.
- A direct system probe isolated the transport difference. Bun's `node:child_process` extra pipe reported `EPERM` on write and the child read zero bytes. The owned writer delivered all 62,950,149 bytes through the tested alternate adapter. An inherited regular-file descriptor delivered all bytes to the child. The sealed launcher now opens the stored snapshot as a read-only inherited descriptor on POSIX, the same transport already used by the outer launcher. The loader still verifies snapshot bytes and digest. The Windows pipe path needs platform verification.
- The first promotion attempt reached a missing snapshot-lane predicate. The predicate is now restored with an environment-scope regression. Promotion is retried in `20261220T045350156Z-2-k0204r`.
- The direct Storybook command stopped at `uv_interface_addresses`. A separate Node server probe returned `EPERM` binding `127.0.0.1`. The managed Storybook command stopped before launching a browser when the sealed child received an empty snapshot. No Storybook or React lifecycle browser cases passed in this environment.
- Current native compilation is missing the locked `pin-project-lite` 0.2.19 crate. Cached Cargo trees and listed December 14–15 backups supplied no matching crate or Puzzle WASIp2 component. A network retry could not resolve the registry. Cached 3D and 5D tests reproduced earlier failures and do not establish current-source behavior.

See `ts-graph-checks-2026-12-20.md`, `native-verification-dec20.md`, `3d-native-verification-dec20.md`, and `remote-pins-restoration-2026-12-20.md` for test scope and historical evidence.

## Promotion and application retries

Promotion `20261220T045350156Z-2-k0204r` exited 0 and installed sealed door `d49e342db81e` and its kernels. This operation only promoted the launcher. Ordinary 3D activation `20261220T045622851Z-2-flihce` and Storybook `20261220T045622672Z-2-oisq0g` then reached the live command and its Cargo manifest check. Both stopped at the SQLite receiving crate root. A source-capture child still failed with `EPERM` on write, so both canonical commands used their live-tree fallback. The canonical peak-profile test also stopped before tests when its Vitest discovery subprocess reported `EPERM` on write. The direct Bun suite remains green.

## Rust source recovery

The recovered shared mutation-apply close guard and pending recovery demand now make the protocol failure explicit and include a semantic/inverse cancellation regression. The mounted single-publication lane still needs an owned recovery driver adapted to current Source-outcome accounting. See `native-verification-dec20.md`.

Mutation input visibility now comes from the compiled metadata, removing the schema parse from the 3D history-view path. All eight edited Rust files parse, and a standalone probe of the recovered helper passed seven cases. Production compilation, the original-emission regression, and the independent history-view rebuild remain open. See `shows-inputs-recovery-2026-12-20.md`. The Nakagin diagnosis needs a progress witness for the actual projection cursor, because funded work alone can also occur in a repeating no-op.

The SQLite manifest blocker is a partially landed split, not a local import typo. The child package still points at source designed to compile as a module of the parent. See `sqlite-physical-split-dec20.md` for the required source and consumer changes.

Fleet status showed worker records, but remote test `20261220T045830774Z-13-96ncgu` stopped before placement because the requesting replica had no live cut. The missing English and German fault text obscured that refusal. The typed no-cut tests now pass along with the pin and measured-memory suites, 13 tests and 129 assertions in the combined run.

The follow-up fleet run `20261220T050100579Z-13-b30c1z` confirmed the repaired error end to end. It reported no live replica cut from `g1-m04` and refused placement. Native fallback was used for the available independent test suites.

The documented SQLite physical crate extraction was reapplied. The child now owns the receiving frames, the parent exposes only the helper boundary, and the OS and companion consumers use the child. Six source files parse and `cargo metadata --offline --no-deps` passes. Run `20261220T050146328Z-2-7s4hwg` passed Cargo manifest preflight and resolved 4,057 CLI imports. It then hit `EROFS` creating the default runtime directory under `/run/user/1000`. Run `20261220T050234716Z-2-w3hpd4` uses the documented local service mode and the temporary runtime-directory fallback.

The native inventory subprocess fix passed four real-worker tests and 60 assertions under Bun. Direct Node 24 inventory observation also passed. See `snapshot-stdin-eperm-2026-12-20.md`. A native Cargo run targeting the recovered mutation-apply test reached the shared `repo` installation. Run `20261220T045939983Z-2-rk8u2r` exited 1 before running the test. The installation could not settle its lock offline without `serde_json` in the shared registry and then failed on a missing file during snapshot chmod. No newer compiler launcher was verified.

The current generated sources contain seven 2D, three 3D, and three 5D owner-wire laws. Their Cargo execution is still required. The retired 2D `test-store-close` target and script registration remain absent. A direct Unix-domain socket listener in the writable temporary directory also failed with `EPERM`, independently of the React HTTP port and default runtime-directory checks.

The local activation retry `20261220T050234716Z-2-w3hpd4` is terminal, exit 1. The source clone reached the held lane and fell back to the live tree after another `EPERM` write. Cargo manifests passed, and 4,058 CLI imports resolved. The graph service then could not listen on its temporary Unix socket. The explicit local-service environment setting did not remove the graph host prerequisite for this target. The workspace still has no verified current Puzzle component publication, activated React editor, or English/German lifecycle acceptance.
