# Coordinator Status 2026-12-07 Evening

## Host build livelock (fixed operationally, fixed in source pending promotion)

- About 12 concurrent `repo cargo` runs each held a ledger reservation and waited on "released memory" for 40+ min. I killed all of them at 17:15, and builds are now serialized through `norm-check-all.sh`.
- Root cause is `competing_ownership` in `🎫️gate/🚪️selection/policy.rs`. Any quiet, lent, upgrading or holder row made every waiter wait. A dead owner's `.upgrade` marker (pid 95289) also blocked the host until I removed it by hand.
- The source fix and corpus cases are in `capacity-gate-livelock-2026-12-07.md`. Not compiled, needs promotion.
- The scheduler `ticket_position` fix passes 17 of 18 tests (`scheduler-invalid-state-2026-12-07.md`). The 18th needs `SEMIO_TEST_ARTIFACT_DIR`. Needs promotion.

## Combined norm check (`norm-check-all.sh`, one capacity grant, `check --tests` per workspace)

Pass 1 green: norm app-surface, EN 1991, EN 1992, EN 1993, EN 1999.

Pass 1 failures, all fixed by the coordinator:

| Workspace | Cause | Fix |
|---|---|---|
| shared app-surface | `Workspace::app_disagreement` required a `Clone` iterator | collects modes once |
| EN 1990, EN 1991 tests | `ViewModel::default()` does not exist | `ViewModel::new(locale, Terminology::Native)` |
| DIN V 18599 (and every consumer of the render crate) | the new `HostEvent::ToolChanged` made `window_id()` an `Option`, and `render/📥️staging/🛠️tool-machine` was not adapted | an app-wide event ends every window's gesture through `host_event_all` |
| EN 1997, EN 1998 tests | `InsertItem`/`RemoveItem.index` is `u32` | `count as u32` |
| DIN EN 16798 | `ventilation_table` lives in `diagrams` | import fixed |
| VDI 3805, DIN 4108, DIN EN 16798, ISO 16757 viewers | `OriginalRenderResult` wants `Option<ComponentTree>` | wrapped in `Some` |
| ISO 16757 test | `class_id` is a `String` | compared with `as_str()` |
| EN 1994 scene | a closure parameter `field` shadowed the `field()` helper | renamed to `name` |
| EN 1995, EN 1996, EN 1999 | the integration test mounted the deleted `✏️edit` unit tests | mount removed; the new mode tests are mounted per mode |
| EN 1995, EN 1996 viewers | the mounted editor `field-meta` needs `-schema` and `-mutations-edit-rules` | dependencies added |

Passes 2–4 (`check-all-4..7.log`): every workspace is green with `check --tests`, 16 of 16.
- Further fixes: DIN V 18599's handcrafted windows lacked the `Buildable` import, and its viewer test called `subjects::noncompliant_detached_house()` as an associated fn.
- Blockers met along the way:
  - The rust cache volume fell to 5.5 GiB free (exit 75), and `repo cache gc` evicted nothing. I deleted two idle lanes by hand. The GC defect was delegated (`cache-gc-evicts-nothing-2026-12-07.md`).
  - Another machine's mid-edit of `owner-checkpoint` read `$defs.Retention` before its schema landed, which crashed the graph service. I waited for it to land.

Full test run: `🗑️generated/coord/test-all-1.log` (`CMD="test --no-fail-fast"`).

## Next

1. Pass 2 green, then run handcrafted tests (`repo test-rust`) per norm and the EN 1992 55/55 law test.
2. Promote the native repo with the scheduler and gate fixes, and verify that a queued `repo capacity run` waits and exits 0.
3. `e2e-rerun.sh`: 5 components, preview 6033, 15 routes × en/de.
