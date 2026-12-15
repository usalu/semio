# DLG: the 7 deletion-guard typecheck errors (14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica

## Finding: wiring is the wrong fix, the module is superseded
`M/🪤️deletion-guard` (Sept 2026 design, ticket SOURCING-END-TO-END/replica-mass-deletion-guard.md) was never wired into `M/🟦️.ts`, `M/⌨️command`, `M/🧮️operations`, the replica schema or the engine. Only its own tests import it. The mass-delete incident of 2026-12-08 was solved afterwards by `M/🧯️delete-breaker`, which IS wired (TS `🟦️.ts` lines 40, 41, 69; command; operations; Rust twin `🦀️.rs`, ledger twin, shared vectors, Python oracle, en/de texts, README section at shared-worktree/README.md line 1308):
- rate rule, subtree share rule, root manifests, local `Vacant` fault (unmounted or wiped worktree), peer quarantine with explicit confirm, declared intents, audit log, 24 h trash with restore by path or batch.
Every scenario of the stale `🪤️deletion-guard/🧪️tests/🌪️scenarios.ts` has a counterpart in `🧯️delete-breaker/🧪️tests/🔗️replica.ts` (small delete passes; mass delete held and never reaches the fleet; survives a restart; release = confirm; restore from the store; peer holds and applies or drops only after the operator's answer; en/de texts).

Wiring the old guard would put a second, conflicting gate on the same two sites (`deletions` in `publishOnceV1`, `worktree.removals` in `applyQueueWork`), with a second record (`held-deletions.json` next to the breaker state), a second request file and a second CLI verb (`held` next to the breaker's confirm/intent verbs), and a TS-only twin against the schema-first, multi-implementation rule. It would also reuse the word "held" for deletions while HLD's held PUTS (`held-stale.jsonl`, `heldFoldV1`, `reassertHeldV1`, `sweepHeldV1`, `held-back` event) already own it in this file: a new `status.held` and a `held` event would collide with that vocabulary. HLD's design (a held put is never head; the holder reasserts) has no point of contact with deletions, so nothing in it needs wiring for this feature. I therefore did not implement it.

## Done
- Traced the 7 errors: all in `🪤️deletion-guard/🧪️tests/🌪️scenarios.ts` (imports `resolveHeldV1` from the replica; uses `ReplicaEventV1` `held` with `stage`/`count`, `StatusReportV1.held`, command verb `held`). No other file refers to the module (`/usr/bin/grep` over 🧰️framework: only its own 3 files plus the generated schema-document-index entry for shared-worktree).
- Verified the superseding coverage by running both suites.

## Verified by
bun x3 (repo bun, direct, no cargo): `🪤️deletion-guard/🧪️tests/🟦️.ts` 9/0 x3 (module itself is sound, the pure part); `🧯️delete-breaker/🧪️tests/🔗️replica.ts` 10/0 x3 (the wired replacement, two real replicas). `repo test-file` was too slow during flight 84 and was left to finish by itself (not my pid to kill if it lingers; it only reads).

## Retirement (coordinator yes, after FLIGHT 84c VIEW READY 19:35)
### Done
- Deleted the whole folder `M/🪤️deletion-guard` (7 files, committed and unmodified, so recoverable from HEAD).
- Schema-document-index: the repo graph service timed out for `repo run @semio-tech/dsl-derive-rs:generate-schema-index`, so I ran the producer's own functions (`applySchemaIndexShardsV1`, `staleSchemaIndexShardsV1` in `derive/🧪️tests/🔬️rust-package-commands/🟦️.ts`) with the repo bun: 0 written, 140 unchanged, 0 stale; the shared-worktree shard no longer names `deletion-guard` (grep 0). Nothing edited by hand.
- Reference search (names, not the emoji): only the module, the index shard and September ticket notes matched; the host-capacity `held-request.fixedMegabytes` hit is arithmetic, unrelated. No README, fixture, build-owners or schema ref existed.
- September ticket `SOURCING-END-TO-END/replica-mass-deletion-guard.md`: "Superseded ... by delete-breaker" note added at the top.
- Killed my leftover `repo test-file` (pids 46844, 46882) and my raw tsc run.

### Verified by
- delete-breaker `🔗️replica.ts` 10/0 x3 after the removal (plus 10/0 x3 before).
- NOT confirmed: library typecheck count. `repo typecheck` (MCP, with and without `--local`, on the replica folder) failed twice before checking any file: the served sealed snapshot 32ca5d6db673 lacks `openOffloadSessionV1` in `remote-execution/🚀️offload/🟦️.ts` (a promotion was in flight, drifted-served); not my area. The 7 errors were all in the deleted `🌪️scenarios.ts`, and nothing else imported the module, so the count can only have fallen by 7; re-measure after the promotion lands. My raw tsc died at a 4 GB heap and was stopped by the coordinator's instruction.
- No cargo run (none needed: no Rust file touched).

INSTALL REQUEST (DLG): removal of `🪤️deletion-guard` (7 files) and index shard `shared-worktree.json` (already regenerated); no code change.
