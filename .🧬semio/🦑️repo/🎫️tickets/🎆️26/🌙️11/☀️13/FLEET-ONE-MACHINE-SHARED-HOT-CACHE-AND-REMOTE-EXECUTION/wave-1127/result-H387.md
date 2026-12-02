ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H387/stage (29 files; STAGED, check pending: last `repo land check` 15:4x: debug-lines, dangling-imports, limits, tests PASSED; typecheck only 2 live-red errors in offload/tests/memo-root (not staged); suite-law first run failed on a missing suite entry (fixed: compile-health added to build-fleet-status), second run stopped on a capacity-grant timeout of the caching suite test file, not on content; rust skipped, no Rust source touched). Land order: independent of H373 by bases, but rust-change/🟦️.ts (rustScopeV1 tail, rustPlanV1) and gate/🟦️.ts overlap H373's hunks: land with --rebase; if it conflicts, H373's shard planner must append rustFamilyGroupsV1 groups after its tiers.

# H387: family passes for API changes, scheduled compile health (11/30)

## 1. Land Rust gate: family passes
- Policy rust-change families: pass tests (check --tests, native) and wasm (check --lib --target wasm32-wasip2); cfg token lists wasm/native.
- New 🌗️families: rustCfgFamiliesV1 (cfg/cfg_attr/cfg! parsed as a tree; negation aware), rustFamilyPassesV1 (for an interface change: touched + direct dependents; tests pass for workspaces whose default check lacks --tests, i.e. plugin workspaces; wasm pass for wasm-shipped (artifact workspace) or wasm-gated crates), rustFamilyGroupsV1.
- rustScopeV1 carries scope.families (none for body-only), rustPlanV1 appends the groups, rustArgumentsV1 uses the family check, groups travel the same fleet/offload path (overlay gate.family added to checkout-test policy, schema, worker). Errors carry family; lines show [wasm] and a bilingual families line.
- Not covered: native-gated code of other OSes (host only), cargo features (feature=wasm needs --features, not passed).
- Tests (fixture + Python oracle): tests/🌗️families (4 tests, ran locally green, 65 expects).

## 2. Periodic compile health
- New 🏥️compile-health: plan (every crate --tests for host; wasm crates for wasm32-wasip2; groups of 24 per workspace), jobs shared by weighted draw over idle machines with takeover, round per tree revision (newest landing; at most one new round per 60 min), idle-only start via the scheduler (queued or non-background running job = busy), yield watch aborts a job after 3 busy polls (state yielded, retried), nice 19 on a snapshot, record published after every job to v1/origins/<origin>/compile-health.json.
- Blame by landing records: window = landings after the last time the job was covered up to the revision; candidates = landings touching the crate or a dependency, nearest dependency first, longer path match first, newer first. Source: landings.md (paths cut to 3 segments, so suffix match, flagged) plus rollback points where this machine landed (full paths).
- repo fleet schedule [--once|--watch] [--plan]; repo fleet status --section health (section, summary, JSON, schema, reader); operations catalog + help snapshots (en/de) updated.
- Tests: compile-health tests (9, local green, 138 expects) incl. oracle for landing parse, blame ranking, plan, ownership.

## Open
- Nothing ran against the real fleet (fake ports only); the first real round compiles ~all crates and is slow. Real-landing bisect by recompiling old revisions is not done (window narrowing only).
- operations help test and fleet-status test passed in the land check tests gate; local ov copy of the operations test failed only for lack of a cache root.
