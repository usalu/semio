# Crates of live that do not compile, 29 December 2026, 02:20; first table brought up to 03:45

## Broken on live now (looked at)
| Crate | Since | Fault | Repair |
|---|---|---|---|
| `semio-os-infinite-world-scene` | 24 Dec, 16:41 | field `stroke_limited` missing | live: the line was put by g1-m10 at 01:30 |
| `semio-os-infinite-world-interaction` | 28 Dec, 04:21 | `EngagementPointerCancel` never left g1-m11; one comparison of ids | `infinite-world-compiles-stage`, live since 03:26 |
| `semio-os-infinite-world-host` | 27 Dec, 18:09 and 18:34 | constant `KEY_PREFIX` not offered; module declared twice | the same, live since 03:26 |
| `semio-framework-repo-fleet-status-readers`, tests only | 20 Dec | `🏗️build-state/🦀️.rs:48` calls `read_offload` with six instead of five arguments | `fleet-status-tests-compile-stage` of remote-cache-exec, 06:30 |
| `semio-renderer-wgpu-engine-board` | 27 Dec, 18:35 (g1-m18) | the variable `press` was removed, one place still names it | `paint-press-field-compiles-stage`, check waiting |
| `semio-framework-repo-cas-status` compiles, but its test `shared_status_cases` is red | 20 Dec | expected values outdated (12 GiB, both languages compute 10) | `hub-keeps-more-free-r2-stage`, 12:30 |

The native window still does not build, because of the board crate. What is built on that one was not tried.

## Failed in the hub's own logs since 26 December
`crates-that-failed.py` reads 18,489 logs in 91 s. It names the last failure of each crate. **It does not know whether a crate was repaired afterwards**, nor for certain whether the run was live or a stage. No new builds were made.

- 28 Dec: `semio-framework-pack-record-retained` (types); `semio-framework-replica-tiers`, `-apply`, `-engine-history`, `-engine` (our own native candidate, not live)
- 27 Dec: `semio-framework-repo-runtime-adoption` (tests), about a dozen test crates of `semio-plugin` with `semio-ui-retained-tree-tree` and `semio-ui-prepared-staging` (a function with 8 arguments called with 5), `semio-plugin-decl-natural-file-media` (missing file), `semio-framework-replication-command-ingress`, `semio-framework-capacity-sampling` and `-ledger` (tests), `semio-framework-pixels-raster`, `semio-os-store-owned-schema-decode`
- 26 Dec: `semio-plugin-instance-docs-envelope`, about two dozen crates of the norm plugin (new cases of `SilosTanksTankMutation` not handled), `semio-s-artifact-fem-2d-io` and `-3d-io`, `semio-ui-text`, `semio-os-store-engine-bundle`, `semio-s-artifact-stdio-dwg-edits`

## Why nobody saw it
Each fault hides the next one: Cargo stops at the first crate, and what is built on it is not tried. `--keep-going` shows independent ones in the same run.
