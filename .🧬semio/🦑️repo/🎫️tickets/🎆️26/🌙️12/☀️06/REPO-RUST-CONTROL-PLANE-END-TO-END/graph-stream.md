# 🕸️ Graph Stream C (2026-12-06)

## Status
Fast native refusal added (no sealed generation: instant instead of ~10 s). The profiled fresh whole read was stopped on the coordinator's request (memory starvation); no generation is sealed yet.

## Findings
1. Native show/graph/inputs already exist. They are not catalogue `nativeHandlers`. `🏃️script-runtime/🦀️.rs` `try_run` selects them from the catalogue `nativeGraphRequests` (current-graph, current-catalogue, pinned-catalogue, pinned-inputs) and serves them through `🗂️queries/🦀️.rs` `current`/`current_catalogue` and `pinned_inputs.rs`, reading the sealed generation with `public_catalogue`/`projection::current`. Fixture verifiers against the TS output are in the ticket `UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE` (`verify-public-show-matrix.ts`, `verify-current-catalogue-output.ts`). Adding `nativeHandlers` for show/graph would duplicate that path, so I did not.
2. Why `repo show projects` falls to bun and exits 1: the native route needs a sealed generation of the whole workspace. None exists on this machine (`.cache/b/g/m/generations/members.jsonl` last written Dec 3, no published head). The TS fallback then waits about 8.3 s at `door.capacity` for `build:implementation-source` and refuses with `neverSealed`. The refusal is by design: the whole read takes hours, and only `repo graph --graph-policy fresh` starts it.
3. Why none was sealed: no whole read has completed. Run records show only `--graph-policy=current` attempts (exit 1, one exit 130). The store holds partial work (27k build-input closures, an admission file touched today), which points to whole reads that were cut off or starved. Memory is tight (16 GB, many agents), and capacity admission makes the graph job wait for 922 MB.
4. A fresh whole read was started at about 15:50 (`repo graph --graph-policy=fresh --json --file=...`). The log is in `🗑️generated/fresh-graph.log`. After 9 minutes it was still restoring the fleet dependency generation (`Store dependency fleet restore`) and had not yet reached the inference or sealing phase. Once it seals, `repo show projects` is served by the existing native path.

## Measurements
- `repo show projects` before a seal: 10.6 s wall, rc 1 (8.3 s capacity wait, then refusal).
- The native sealed-read path could not be measured because no generation is sealed yet.

## Follow-ups
- Let the fresh read finish, then run `repo show projects` and time it against the 200 ms target.
- The read-only fallback should not queue at `door.capacity`. A cheap native refusal when no sealed head exists would make the failure instant. The TS door sits in `🚪️door/🟦️.ts`.
- `repo cargo` was unusable here (loader error reported by the coordinator). Use native cargo with `-p`.
- `inputs` and `reset` already have native pinned routes (`pinned_inputs.rs`, `📖️documents/reset.rs`). `reset` still has no handler. `stage` is untouched.

## Update (expanded mandate)
Profile of the fresh whole read (about 18 min before it was stopped; 1.4 GB observed):
- The first phase is `dependencies` (the catalogue declares `requires: dependencies` for graph). It restores the fleet dependency generation for every scope (`.`, mit-bestand, s, hub, teaching, ...) at roughly 500 MB per scope. `store-ownership` exclusive resources held 341 s, and source listing/stat ran 100k+ operations through bun. Inference of the graph itself had not started after 9 minutes. The "hours" are therefore dependency restore plus bun-side per-project inference. Porting that inference (hundreds of TS modules under `🕸️graph`) to parallel incremental Rust is not feasible in this stream; the Rust generation readers cover reads only. No sealing writer exists in Rust.
- The earlier "8.7 s at door.capacity" is misattributed: `door.capacity` wraps the admitted body, and the time is the TS command reading `build:implementation-source` before it refuses. It is not a queue wait, so a TS door change on `effect: query` would not remove it. The fix is to refuse natively.
- Change: when the native current read finds `HeadError::NoLocalGeneration`, `queries/🦀️.rs` `current` now prints the authored refusal (`never_sealed` in `public_catalogue.rs`, texts from the shared generation message schema, en and de) to stderr and exits 1 without starting bun. The fleet and progress parts of the TS message are omitted because native cannot see them.
- Test: `never_sealed_refusal_matches_the_typescript_oracle` compares against `🧪️tests/never-sealed.json`, generated from `renderGenerationMessageV1` in bun.
- Native `reset`: not done. `project_reset` (the plan) is already Rust, but the command also takes custody and writes the tombstone, which needs a native writer.
- Still open: a native sealing writer and incremental discovery keyed by file stamps; the whole read stays the only way to seal.
