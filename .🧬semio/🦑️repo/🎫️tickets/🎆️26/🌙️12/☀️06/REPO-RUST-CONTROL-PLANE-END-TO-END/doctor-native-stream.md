# Native `repo doctor` stream / Native `repo doctor`

## What was done / Was getan wurde
- The doctor core (policy, rules, texts, analysis, report, arguments) is Rust crate `semio-framework-repo-doctor`; its oracle tests (generated from the TS, `doctor-oracle.ts`) were byte-identical before the TS was deleted.
- The probes (tools, storage, leases, capacity, sessions, graph, dependencies, caches, processes, host, replica, typecheck) and the six repairs (`leases-registry`, `host-leaked-images`, `agent-sessions`, `caches-dead-publications`, `storage-images`, `storage-grow`) are native in `doctor/🔎️probes/🦀️.rs`; the external tool surface (`df`, `ps`, `hdiutil`, `plutil`, `diskutil`) is behind `doctor/🔌️ports/🦀️.rs` (`DiskImages` trait).
- The command (`doctor/⌨️command/🦀️.rs`) runs probes in phases on a bounded worker pool under one deadline (0.8 of the budget), per-probe timeouts, cancellation (exit 130), progress to stderr unless `--json`/`--facts`, `--fix [--dry-run]`, `--only`, `--strict`, `--facts`; `--build-routes` returns `None` and is served by `build_queries::show_fast_build_query`.
- Catalogue: `doctor` `nativeHandlers = ["doctor::try_run","build_queries::show_fast_build_query"]`, `effect` kept; bun never starts.
- Scenario tests of the four failing TS probe tests (leases, caches, capacity, `--fix` end to end) exist in Rust (`🧪️tests/🔎️probes/🦀️.rs`), plus command tests (`🧪️tests/⌨️command/🦀️.rs`) and a strict retention-shape test.
- Measured: built `t/debug/repo doctor` 0.57 s (target under 1 s).

## Deleted TS / Gelöschtes TS
command, runner, analysis, report, probes index, probe files for leases, capacity, processes, sessions, graph, dependencies, tools, the python test and empty probe folders; dead `runDoctorCliV1` branch in `📜️script.ts`. Importers checked: only door loaders and registries below; no shims.

## Registry edits / Registereinträge
Door `🔣️.json`, `🟦️.ts`, `README.md`, door tests and fixtures, scheduling closure `🔣️.json`, laws (direct-tool-spawn ledger, language-catalogs allowlist, image-lease-readers allowlist), literal-deadlines budget (tests/probes ceiling 2), `📜️script.ts` doctor branch.

## Kept TS and why / Behaltenes TS
- storage probe + image lease: the grow engine is imported by the sidecar ready check.
- caches probe, replica probe, typecheck probe, ports, contract, root policy/rules/texts/schema JSON: documented gaps below; their TS tests remain.

## Gaps / Lücken
- storage-grow engine not native: repair reports a precise bilingual "unavailable".
- replica backlog reader not native: probe resolves the store gate, reports "unavailable".
- remote retention for the grouped fleet-server case returns nothing natively.
- typecheck reads the stored report only (no re-measure).
- exclusive image lease for repairs approximated by lease check; `agent-sessions` reclaim minimal.
- Capacity observed MB measured live by the Rust reader.

## Blockers during work / Blockaden
Front door and `repo capacity run` broken by other agents; used the direct cargo recipe with a private target dir; file-lock contention with other agents. The TS `repo doctor --json` comparison through the installed binary was not possible; core equality rests on the oracle JSON.

## Verified / Verifiziert
- cli crate `doctor::` 12 passed (6 probes incl. leases, caches, capacity, fix end to end, retention shape; 6 command).
- core crate: 8 oracle tests passed.

## Gaps closed / Geschlossene Lücken

- Storage-grow engine / Speicher-Wachstums-Engine: neutral crates `semio-framework-native-image-grow` (hdiutil cycle, admission, receipt, retry on status 35), `semio-framework-native-image-shard-growth`, `semio-framework-native-directory-grow` (non-darwin hosts, crash-safe growth, `measure_usage`) and `semio-framework-repo-cache-elastic` (sizing laws, independent Python oracle `🐍️.py` + `oracle.json`). The doctor `probes/💾️storage/📈️grow` module takes the exclusive `native-fixed-image:<dir>` lease and runs them. The sidecar ready check stays TS and calls `repo doctor --grow --json` (new option; with `--json`, `--dry-run`, `--lang` only; exit 1 on a failed row, 130 on cancel).
- Replica backlog reader: Rust `probes/🌊️replica`, tests with the TS fixtures as oracle.
- Typecheck re-measure: Rust `🏗️build/🔬️typecheck/📊️library` with `oracle.json` from the TS report functions (generated before deletion, `typecheck-library-oracle.ts`).
- Remote retention for the grouped fleet server: `fleet_area_home` reads the record from the fleet cache area of the ledger partition; test added.
- Deleted TS: doctor `probes/💾️storage`, `image-lease`, `⚡️caches`, `📋️contract`, `🔬️typecheck`, `🌊️replica`, the TS probe tests and `💾️small-image` test (JSON/Python fixtures kept, used by the Rust test). `readUnderImageLeaseV1` removed from the `image-lease-readers` law policy, fixture and docstring; statfs fixture `routed` entry removed. Storage-read/plan/repair tests ported to Rust (`💾️storage/🧪️tests`).
- Kept TS: `🍎️image/📈️grow/🟦️.ts` (reset/maintenance, storage gate, sidecar text), TS elastic module, `readBacklogFactsV1` (fleet-status TS), `🔌️ports/🟦️.ts` (TS tests).
- Verified: `cargo test -p semio-framework-repo-cli --lib -- doctor::` 29 passed (incl. real throwaway UDIF image grown 64 to 96 MiB under the ticket generated folder, since deleted); core, image-grow, directory-grow, shard-growth, elastic crate tests passed. Built `repo` (debug, scratch target): `repo doctor`, `repo doctor --json` run native (profile shows `cli.native`, no bun spawn by doctor; `bun` strings in output are other agents' processes it reports); `repo doctor --grow --json [--dry-run]` returns `[]` here. Not installed into `~/.local/bin`.
- Caveats: Windows needs its own `Files::identity` for directory-grow; typecheck re-measure does not apply the compiler capacity gate and concurrent runs share one buildinfo; the shard `Darwin` world was not run on a real shard image; I added the missing `store-gate` and `serde_json` dependencies to the dashboard `plane-read` crate Cargo.toml to unblock the build.
- The bullets in "Gaps" above are superseded by this section.

