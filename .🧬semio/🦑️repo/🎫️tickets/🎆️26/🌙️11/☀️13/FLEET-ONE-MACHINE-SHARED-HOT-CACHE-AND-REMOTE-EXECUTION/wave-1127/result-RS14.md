ready to land: PN1b, N5c, US1b (queue head after RP1c).

# RS14 (12/04 15:40): restage of the two stale stages of B145710 and the chained US1

Method: 3-way `git merge-file`, hand-resolved, atomic writes (including `base/<sha256>` blobs), ids bumped in `stage.json` and in the queue. Stage dirs unchanged (`1204/PN1/stage`, `1204/RS8/N5b`, `1204/US1/stage`). None of them was in flight (B115344 and B151633 do not list them). One overlay `~/.l/3f08/boot-RS14` (nice 15, transpiler cache off) with the union of the three, deleted. Scratch: `/Users/ueli/semio-wave-sp/1204/RS14/`.

- PN1b (was PN1): 5 of 9 live files had moved; 4 merged clean, `🔌️client/🟦️.ts` had one conflict (import line: live added `checkoutTestLogNoticeV1`, stage added `checkoutTestPinOrderV1`): both kept. All 5 bases updated.
- N5c (was N5b): 4 files had moved (offload `🟦️.ts`, offload schema, unit-cache schema clean). `📜️script.ts` had 3 conflicts against UC1/BC1b (placement lines): kept live's `finalFacts`/`placement(...)` calls and `previewPeak`, and the stage's `spans` recorder, `event(..., measured)`, `fallbackCause`, pre-submission `client.bound`, `spans.measure("cache-read")` and `reportSpans`; `placement("fleet-cache")` added to the hit path.
- US1b (was US1): chain rule: bases of `📜️script.ts`, unit-cache schema and `💾️store` are N5c's tree files (blobs copied from them). Two script conflicts: `event` now carries both `measured` and `failure`; the catch keeps live's `placement("unreadable-input")` and US1's typed `keyFailureV1` (the live `unreadable-extern` message is now the typed `extern` cause with `detail`). The `fixed=` line merged at token level: US1's typed toolchain wrapper plus live's `expected`/`neutralExpected`.
- Queue: `PN1b ... LP1b`, `N5c ... LP1b`, `US1b ... LP1b,N5c` after RP1c; N6 `after` N5b rewritten to N5c; old US1 line removed.

## Proof (union overlay)
- Tests (13 touched files plus the failure-event test): all pass: sources 7, breaker 3, fallback 5, spans 2, key-receipt 4, endpoint-breaker 5, ranked tests 1+1+1, placement 12, pre-submission 3, checkout-test 35, breaker-deadline 2, failure-event 1 (key-receipt and failure-event need `SEMIO_TEST_ARTIFACT_DIR`; they failed only before it was set).
- Stage-restricted typecheck (28 scripts plus importers): 0 errors in any touched file. The 12 reported errors are in untouched importer files (`fleet/📡️client/🧪️tests`, `🔁️refused-unit`, `launcher`, `🎟️token`, checkout-test `🌐️scheduler`, `🎯️target-platform`, `🔮️need-and-wait` tests), not from these stages.
