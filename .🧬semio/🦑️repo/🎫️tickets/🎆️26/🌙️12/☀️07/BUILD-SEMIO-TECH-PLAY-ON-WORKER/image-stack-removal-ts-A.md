# Image stack removal, TS fork A (partial)

## Done
- `💾️storage/📁️image` deleted; `📁️directory-partition` backend now owns open/retire (inlined), imports `🧱️fixed` directly. Backend schema and dispatch fixture/test updated (directory-partition only).
- `✍️sealing` moved out of `🔌️backends/🍎️mounted-image` (importers and allowlists rewritten).
- Boot recovery: leaked-image family removed end to end: heal (roster, detach, mount owners), observe (`images` target), act (`detachImage`), plan (`decideLeak`, phase), schema (`leakedImages`, `LeakFact`, `leaked-image`, `detach-image`), corpus fixture (14 plans), Python oracle, tests (SQLite leak test, darwin image tests, heal test rewritten for tickets only).

## Not done (still importing soon-deleted image paths; `refs.py seedsA2.txt` = 115 rows incl. clusters B/C)
- P: host-capacity gate/sampling, `💽️disk` (+tests), state handoff (`📥️source`, transfer, binding, settlement, markers/stage tests), component-pass, receipt retention, cache retirement test, wasm lane-full test, leases reserve test, testing execution/sandbox (reclaim, root, index), tools resolve, `package.json` image exports.
- S: verification tests, platform contract mount/bootstrap/persistent/retirement tests, publication owner/initial/platform/witness (hdiutil, information, silence, attach args; dense 69-130 KB files, needs careful surgery), root-capability entries test, S tests index, cleanup tests (receiver, silence, failed-birth, model fixture, lifetime json, Rust state test), whole tests.
- Deletions blocked until those importers are fixed: `🎛️command/🟦️.ts` + tests, `🍎️mounted-image`, hot-volume, checkout-snapshot volume, sandbox images/image-sweep/tests, disk-probe, host-capacity elastic/leaked tests, `📁️directory/📈️grow`, cargo exact `🍎️image` tests.
- Config cleanups (lease policy `native-image-attach`, sites fixture, project.json, suites, schema-index, allowlists) not started.

## Risks
- No tests or typecheck run. Heal test file import pruning was scripted; verify it compiles.
- Replica may restore older file versions; re-check edited files.

## Final pass (cluster A, under modules/process)

Done: boot-recovery leaked-image family, host-capacity gate/sampling counters and sweep, disk relief types, state-handoff source, recheck window, publication owner/initial/witness/platform, cleanup command (shell/import/schema/receipt kept), component-pass availability, cache-retirement tests, package.json image exports (9 removed), sandbox images/image-sweep (replaced by `sandbox/👤️owner`: owner row, liveness, dead-root sweep, release; schema, fixture, test), hot-volume, checkout-snapshot volume, disk-probe, host-capacity leaked/elastic tests, directory grow, cargo exact image tests, operation lifetime test (modelled the deleted command), JSON path lists pruned (project.json, bazel scopes, allowlists, suites, hermetic, deadlines, statfs, wait, ledger, extracted-function, schema index, raw-senders).

Left for parent: the `🍎️image` dir (`image/roster` still imports sandbox image-sweep, `image/🟦️.ts` imports deleted mounted-image and command), `💿️image-detach`, packages mirror image dir, `native-image-attach` lease policy entry in `🔒️leases/🧭️order/🔣️policy.json` (and sites fixture row if its consumer is gone), R tests still importing `storage/image` (budget history, cargo units, headroom, compiler capacity, bounded, dependencies physical, inputs ledger).

Residual: `attaches` decision machinery and `attachedImages` (always null), dead `nativeStorageMountedAtV1` branches in publication owner, `preparePublicationService` volume events, dead `action`/`receiver` in cleanup `📋️state` (TS+Rust), verification `mounted-image` enum and gate vectors. No tests, typecheck or cargo were run.
