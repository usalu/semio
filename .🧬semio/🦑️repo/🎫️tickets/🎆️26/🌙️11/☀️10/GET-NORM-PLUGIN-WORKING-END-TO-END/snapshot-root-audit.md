# Snapshot Root Audit

The observed missing Hub files in held lane source-bf30dda1 are consistent with a stale cached effective root set, but the available evidence does not establish that as the specific cause.

In snapshot/advance/🟦️.ts:264–267, a feed-backed non-stale base reuses state.workspaceRoots; it does not rediscover current workspace roots. Lines 321–327 admit feed paths only through the cached closure or cargoRoster. cargoRoster at 310–313 accepts top-level Cargo manifests, but nested manifests only if already in that closure. Only a settled roster event triggers relist (353–355, 394). Thus a new implicit root discovered through a change to an already-unrecognized nested manifest, or through dependency-owner configuration without a qualifying Cargo event, can remain invisible while feed activity continually refreshes verifiedAtMs (389–391). This is a plausible general failure mode, not proof of this run’s history.

The native inventory request itself receives effective.roots (snapshot/🟦️.ts:183–186); the code shown does bind roots to the request. The remaining question is which roots were saved in the prior base state and which events it processed; the held runs were left untouched.

Regression: start with a feed-backed base without a root, change workspace or dependency-owner declarations so a new top-level root becomes implicitly reachable, deliver the corresponding feed/journal events, and assert the next advance includes the new root and its nested files without an explicit target declaration. Cover removal and closure changes as well.

## Implementation and verification

Feed-observed changed Cargo rosters and root package.json now trigger effective-root rediscovery; pending journal events still wait for materialization. A changed root set forces the existing full capture, while unchanged feeds retain the journal fast path. A feed-only regression covers Cargo membership and workspace owners, compares against a full capture and the existing Python tree hash oracle. The regression failed before the change. Managed Bun verification of the feed and advance suites passed: 58 tests, 489 assertions.

A feed roster path overlapping extraPaths reproduced a missed invalidation. The candidate now checks its fingerprint even when already batched, without double-counting missed paths; pending journal settlement remains authoritative. The feed suite passed all 6 tests after the fix, including full-listing and Python tree oracle comparisons.

## Bounded hang investigation

The isolated parallel-lane test passed in 2.14 seconds (20261220T031849102Z-42169-yalbdl). The feed and advance suites together passed 58 tests in 12.46 seconds, including the parallel test in 555 ms (20261220T031859346Z-42728-jlekxe). The reported combined-run hang did not reproduce; intermittent race or effects from other files remain possible. No source was changed for this investigation.

## Retained Rust preimage search

The worker imports readRetainedRustSelectorV1, retainedRustSelectionV1, RetainedRustCargoMetadataV1, and retainedRustExecutablePlanV1; only the last is absent in the live owner. Bounded hidden searches of source lanes, .cache/w, .cache/boot-recovery and .cache/b/l/boot-recovery and m found no authored preimage. The broad source-lane search hit its 15-second cap, so this is not exhaustive. No source was changed.

## Plan handoff investigation

Read-only source searches did not locate the plan cache handoff or establish a supported exact-pin retry. The dry-run reaching graph.host.plan alone does not establish that a reusable seal was published. No recommendation to reuse the held source without recapture can be justified from the evidence collected. No lane or source was changed.

## Graph unsealed fallback stall

load/🟦️.ts:686 falls back to baseline source; 763–765 attempts verified selected publication under shared selection custody (605–624). However inputs/💾️storage/🟨️.mjs:313–326 acquires the shared shard before rechecks, ledger open and optional LRU eviction and only then enters that callback; a held shard alone does not establish that the attempt began. The ledger acquisition is bounded at 5s (119–129); eviction has a cancellation budget but individual I/O may block (289–298). Within the attempt the first await is module imports (263), then inventory (479), including memo, bounded journal operations and facts checks (295–309). There is no demonstrated self-lock: eviction excludes its own resource and queued lease waits are published, whereas ordinary filesystem, SQLite and unresolved promises need not appear in lease registry. A process stack sample or phase markers around storage lines 320–326 and load lines 263/479 would distinguish these possibilities before changing correctness behavior.
