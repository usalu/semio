ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H382/stage (repo land check: All gates passed for 11 files; nothing applied). Land order: independent; touches replica/🟦️.ts (about 3890 of 4000 lines).

# H382: pre-replication compile check ("edit health")

Design: a new module replica/🚒️edit-health, hooked next to the claims notice at the point where the replica publishes local edits (publishOnceV1). The replica never waits, never refuses, never holds an edit back.
- Coalesce (1.5 s), per lane (typescript, rust) at most every 3 s / 30 s, one lane at a time, under the host capacity grant, cancelled on close, load ceiling per CPU (4 / 1.5).
- TypeScript: the incremental repo typecheck engine (build-info cache, importers, .mjs/.d.mts drift). Rust: one touched crate through rustLocalV1 (repo cargo check), only below load 1.5 per CPU.
- Failing files are carried into the next check: only a clean check clears them; an unchecked run never clears a break; a record counts for 180 s, a broken lane is re-checked every 60 s.
- Verdict: origins/<origin>/edit-health.json in the store (+ .cache/f/edit-health.json first), naming the editor agent via this machine's live claims; one bilingual edit-health event per change (broken / recovered).
- Peers: new command "edit-health [--own] [--json] [--wait S]" (exit 1 while a broken tree is stated) and awaitHealthyTreeV1 (bounded wait, goes on when store unreadable / wait ends / cancel).
- Daemon only: run passes editHealth:true; openReplicaV1 elsewhere stays off.
- Also fixed a live type error found by the gate: replayOwnTail callback (work=>work() ignored the step argument), which failed the typecheck of every stage touching replica/🟦️.ts.

Proof (repo land check, SEMIO_LAND_CACHE clone overlay, on this machine, no fleet worker: cas 507):
- new tests 22 pass (language-agnostic fixture + Python oracle, Ajv schema, fake clock/compiler/ports); replica tests 70 pass, 8 and 12 pass for neighbours; limits passed; dangling-imports passed.
- run 3 (final stage): ALL GATES PASSED (typecheck 250 s, suite-law, tests, limits, dangling-imports); run 2 had: typecheck failed on 3 errors (live replayOwnTail bug, one test cast) - both fixed in the stage; suite-law gate stopped by a 120 s capacity wait (infrastructure).
Never ran: the real typecheck/cargo adapters against a real tree (only fakes), the daemon end to end, Windows.

Open: wire awaitHealthyTreeV1 into land start / long builds; a PostToolUse hook that prints "edit-health --own" for the agent (settings.json untouched); lazy adapters import library modules - check sidecar code identity does not restart on typecheck edits; replica/🟦️.ts near its 4000-line limit (split planned).

# Rev 2 (stage-2, lands after H382/stage and H390/stage)

ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H382/stage-2 (delta, 12 files, bases = the files as they are after H382 and H390 landed; "after" names both). Proof: the same final tree as one superset stage /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H382/chk (bases = live), `repo land check` under the land-slot wrapper with a clone overlay: ALL GATES PASSED for 25 files (typecheck 134 s, suite-law, tests, limits without NEAR, dangling-imports); tests incl. edit-health 25, replica 70, conflicts 5, compaction 17, land flow 68 + 1 new.
- Waits: new `🚒️edit-health/⏳️wait` (waitForHealthyTreeV1, editHealthWithoutFixesV1, editHealthStoreRootV1): a typed bilingual line "waiting for <origin>'s broken edit of <files> (edited by <agent>)", bounded 120 s, SEMIO_EDIT_HEALTH=off switch, SEMIO_EDIT_HEALTH_WAITED marks children, a command that names a failing file is the fix and never waits. Hooked in `repo cargo|test-file|typecheck` (build/⌨️command/🏃️invocation, before capacity admission) and in `repo land` (flow, after the base check, before the overlay build; port `healthy` for tests; new test file land/🧪️tests/⏳️health).
- Split: replica/🟦️.ts 3897 -> 3001 lines (no NEAR warning): `🧮️operations` (seed, join, snapshot, compact, verify, status, boot admission) and `🛬️materialise` (apply of an incoming entry, blob tending, H390's keepLost/noteConflict/tendConflictsV1) plus `🚒️edit-health/🔗️replica` (the wiring). The main file re-exports the moved public names, so no importer changed; about 25 internals of the main file gained `export` (cycle main <-> operations is call-time only).
- H390 included: merged by three-way merge (replayOwnTail fix identical in both, event unions combined: edit-health + conflict, command operation union: edit-health + conflicts).
- Note: a test of the land flow tests file (overlay base volume) failed once in an earlier run and passed in the final one (landed H379 code vs old test); not touched by this stage.
Never ran: the wait on a real broken tree, real adapters.
