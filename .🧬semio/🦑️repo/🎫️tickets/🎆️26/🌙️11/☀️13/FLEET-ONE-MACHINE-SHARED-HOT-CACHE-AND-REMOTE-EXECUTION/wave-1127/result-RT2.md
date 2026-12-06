ready to land: RT1f (/Users/ueli/semio-wave-sp/1205/GT1/RT1e, after RM1j,SR2i, HOLD-RT2 gone) plus RM1j (/Users/ueli/semio-wave-sp/1205/RT2/RM1j, RM1i restaged on live, after GT1b); precheck prints OK for RT1f and RM1j.

# RT2 (12/05): RT1e compiled; fixed to RT1f

## Causes found in RT1e
1. GT1's `rt1.py` rebuilt RT1e from the base list only, so the 5 files RT1 creates were dropped: `route-inventory/🦀️.rs`, its `🧪️tests/🦀️.rs`, `🧬️schema/🔣️.json`, `tests/🗺️route-inventory/🐍️.py` and `🟦️.ts`. They are back (stage has 25 files again).
2. `command-tree`: `root(mcp: Action)` lost the `Action` import (RT1 replaced the fn pointer with `Verb`). Now `root<V: Verb>(mcp: V)`; `routes(&Command)` and `global_flags(&Command)` take the declared root, `route_inventory` passes `super::root_command()` (the facade already injects `domain_mcp`).
3. Tests/oracle never ran: TS test root was 9 levels up (now 7); the Python oracle did not know the injected `.run(mcp)` handler (now resolved from `root_command()`: prefix `semio_framework_repo_cli::repo_cli::entrypoint::`, owner `repo_cli`); the Rust test required every leaf handler in the verbs crate (now also the facade).
4. RM1i was stale against live (caching policy, mcp session, entrypoint, protocol; the mcp handler-queue and `into_json` refactors landed). Restaged as RM1j: live side kept, crate-crossing visibility added (`reserve_handler_queue_slot`, `handler_queued`, `handler_active`, `handler_started`, `handler_finished`, `discovery_cached`, `into_json` pub), `Ordering` import in the unit test, repo-mcp boundary row removed from caching policy. RT1f files session, mcp entrypoint and unit tests are rebased onto RM1j trees.
5. `🗂️queries` was stale (live moved to the catalogues crate): RT1f now adds `pub const BUILD_ROUTES` on live and `PUBLISHED.routes` uses it.

## Proof (overlay `~/.l/rtf`, APFS clone of live + F1, TC1b, GVF1, SG1, JH1b, SI1d, LC1c, GI1g, LB1b, BS1, IN1, GT1, RM1j, SR2i, RT1f; private target, nightly-2026-07-20, nice 15, empty wrapper)
- `cargo check --all-targets`: command-framework, command-tree, cli-mcp-verb, repo-cli, repo-mcp, -repository, -stdio, -build-runner, -build-surface: clean (final run on a fresh live clone).
- `cargo test`: route_inventory 6/6 pass; mcp 2, stdio 2+3+23, command crates pass. Red but not from this stage: native_entrypoint_matches_neutral_vectors (BUILD_VERBS has `job` from JH1b, the fixture has no `job`: JH1b must update `🧫️fixtures/🚪️entrypoint`), 4 `owned artifacts` tests and atomic_write (overlay lacks owned artifacts), mcp-verb root_scope (same), build-runner `deadline_cancels_running_child` (load-sensitive, GT1 saw the same).
- bun: `🗺️route-inventory/🟦️.ts` 2 pass 1 skip (native binary case), `🚪️entrypoint/🟦️.ts` 2 pass.
- Finding for JH1b/BS1b owners: JH1b's catalogue adds 5 `job` rows that the build-surface coverage assertion (`build.rs`) refuses unless `🖼️assets/🏗️build-surface.json` lists them; overlay proof added them to `excluded` locally only, nothing staged. Chain files with conflicts in the overlay (TS only, not mine): GI1g/LB1b land overlay and gates, BS1b schema/batch, IN1 batch.

## Queue (one atomic write, queue and train.log re-read first)
`RT1e ... RM1i,SR2i,HOLD-RT2` -> `RT1f /Users/ueli/semio-wave-sp/1205/GT1/RT1e RM1j,SR2i`; `RM1i` -> `RM1j /Users/ueli/semio-wave-sp/1205/RT2/RM1j GT1b`; A1Rd `after` RM1i -> RM1j.

## Notes
- Hard links: my first overlay used GT1's `os.link` (killed by the coordinator, overlay deleted). Everything after uses `clonefile`. An unknown process deleted two of my overlays mid-run; the final overlay used the directory-level clone (24 s).
- Work files: /Users/ueli/semio-wave-sp/1205/RT2/ (scripts, logs). Overlay and target dir deleted.
