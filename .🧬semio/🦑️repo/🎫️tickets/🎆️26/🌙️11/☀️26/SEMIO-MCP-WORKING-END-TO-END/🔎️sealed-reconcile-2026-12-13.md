# Sealed module reconcile (2026-12-13)

Backups: `🗑️generated/flight67-backup/sealed2/` (whole module, launchd `.mjs`, authorizers `🟦️.ts`).

## Priority fix: graph service "Strict inherited partition admission required"
Cause: `allowedEnvironmentV1` (launchd plist env, `🏡️resident/.../🍎️launchd/🟨️.mjs`) lost its `RUN_NAME_V1` filter in the archivist commit, so the persistent service inherited `SEMIO_SEALED_PARTITION_PIN/ROOT/DIGEST` and `SEMIO_SEALED_DOOR_DIGEST` of the short-lived client; the pin ends with that client's door, so the service door refused to start. Fix: filter restored (the client-kill test `the launchd job carries no partition pin...` already pinned this law and now passes). Verified: after promotion, `repo run semio-hub-note-component:component:prototype` reaches graph.host.plan / reading the graph slice, no refusal.

## Decisions
- Single flight (HEAD design) wins: `resolveSealedImplementationV1` never joins a promotion in flight (`satisfied`/"joined" in the lock removed). A command waits for the lock with progress (`waiting`, reason promotion-in-flight, en/de), cancellation (signal) and the policy bound; a snapshot is served after a wait only when it is fresh against the live tree (`served()` and post-wait). A timed-out wait answers `busy`; the trampoline refuses for current commands (`currentRefused`, exit 75). `SealedDepsV1.current` and the promoter/trampoline plumbing for it are gone (no function left: the lock semantics apply to every command). Background claim (`claimBackgroundPromotionV1`) stays for the explicit-rule background refresh in the trampoline.
- Kept HEAD~1 guards: module-quiet/companions, import and schema resolution, verdictKeep, detail rows.
- Sweep test is right: `collectSealedStoreV1`'s global byte-budget sweep now takes each peer entry's lock without waiting (`sweepLockedV1`), skips a busy or unknown (no valid pointer) owner.
- Installed-drift test is right: `sealedCanaryTransientV1` (killed, silent or installed-drift refusal en/de is transient, retried) and `nxAuthorizerTransientResolutionV1` (host pressure codes on an error/cause chain rethrow instead of recording the package absent) in the authorizers.
- Promoter: `isolatedSealedRootsV1` / `isolatedStore` restored (HEAD dropped them, roots.test and `🪟️isolated` need them).
- Interleavings: the Python model served any moved pointer; it now serves only a pointer fresh against the tree (`world.current == world.tree`); 16 of 400 corpus `expected` regenerated, laws (`explore quick`, 3 negative controls) hold.
- Single-flight tests: the join test became "a follower never joins ... waits to its bound, busy, both languages"; `current:true` dropped from the two wait tests.

## Files
`📤️promotion/🟦️.ts`, `🔁️promoter/🟦️.ts`, `🚦️trampoline/🟦️.ts`, `🧪️tests/🛫️single-flight/🟦️.ts`, `🧪️tests/🔀️interleavings/🐍️.py` + `🔣️.json`, authorizers `🟦️.ts` (all below `🏛️sealed` unless noted), `🏡️resident/🏗️composition/🌐️host/🍎️launchd/🟨️.mjs`.

## Results (bun test per dir)
verification 29/0, drift (no tests), status 6/0, establish 3/1 (see below), establish lifetime 5/0, execution/graph 8/0, promoter capacity 1/0, promoter roots 2/0, trampoline fallback 5/0, custody 1/0, self-heal 24/0, workspace 2/0, processes 3/0, closure 3/0, interleavings 3/0, partition promotion 1/1 (see below), retention 10/0, partition 2/0, fallback 3/0, concurrency 1/0, sweep 1/0, store 23/0, store flux 3/0, trampoline 18/0, refusal-text 2/0, exit 1/0, native-bypass 2/0, blocked-reason 2/0, fallback 3/0, single-flight 5/0, policy 1/0, module-quiet 5/0, installed-drift-retry 2/0, verdict 5/0, isolated 4/0, orphan 3/0.
Not from this module (left alone): establish `partitionEntryKeysV1` expects a `🦀️cargo` kernel the kernel schema (`⌨️command/🧭️selection`) no longer lists; partition promotion expects two `this.originalRoot);` in `📜️script.ts` (has one). Child/fixture helper files are not tests.
`repo service host status` after `SEMIO_REPO_SEAL=promote`: no "not promoted"/"promotion failed".
