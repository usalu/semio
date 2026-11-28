# History edit scenario (2026-11-28): BLOCKED by a guest panic at document load

Generator `gen-actions-historyedit.py` -> `process-actions-historyedit.json` (written, NOT validated). Run result: 0 steps executed, every attempt (tags he-hprobe, port 9551, three runs 18:30-18:40) stalls at "wait for the initial document".

## Blocking defect (not mine, affects every browser scenario)
Hub wasm built 18:22:35 panics while loading the Demo document: `[semio-plugin panic] ... value/retirement/arc-custody/sealed/packages/rust/../../rs:175:172: sealed source requires original granted handback`, then `plugin.guest-panic ... (reactor.poll)`, `shell.documentTransfer.load-failed process#1`. Root cause: `Drop for SealedShared` (`🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs:175`) has `debug_assert!(std::thread::panicking(), ...)` when the last alias is dropped without explicit retire; the prototype wasm keeps debug assertions, so a leaked last owner in the typed-operation load path aborts the guest. Same panic in other agents' runs (b1830-*, mx-mexplore, wx-explore live logs). Also logged in `editor-failures-b.md` as "concurrent retirement edits" churn. Needs the retiring owner in the load path found (Rust) and a hub rebuild; receipt unchanged since 18:22:35.

## Planned coverage (generator steps; unvalidated)
| step | feature | result |
|---|---|---|
| HE0-HE2 | baseline, Add Step x2, Commit Checkpoint rows | not run |
| HF1-HF3 | setHistoryCommandFilter onlyMutations / withoutMutations / all | not run |
| HE3 | historyEditBegin (row Edit), band stage editing | not run |
| HE4 | historyEditExit (band) | not run |
| HE5 | historyEditBegin + historyEditDiscard | not run |
| HE6 | historyEditWithdraw | not run |
| HE7 | revertToCommand (row action Backwards, context menu) | not run |
| VW1 | viewer History panel read-only | not run |
Not yet written (need live DOM of the draft editor): historyEditInput, UseSelection, Accept, Finalize, finalizeHistoryEdit dialog Back/New alternative/Overwrite (historyEditBack/Commit), Restore, Rerun, CancelReplay (replay is short; likely unreachable). setSnapshot: host-only tool (`editor/rs:140,349`, lane HostOnly, not in palette); probably reachable only via Import Document: assert a "Set Document" command row after import.

## UI facts from source
Row ids `framework.history.entry.<seq>` / `framework.history.mutation.<id>`; mutation row actions Edit, Withdraw (Restore when accepted); command row revert is menu action "Backwards" (`entrySeq`); filter select `framework.history.filter.control`; shell band controls ids `ui.timeTravel.accept|discard|exit`, `shell.time-travel.cancel-replay|rerun|finalize|back`; editor ids `framework.history.editor.accept|discard|withdraw`.

Reproduce once the hub is rebuilt: `cd $T && python3 gen-actions-historyedit.py && V=h PAIRS="historyedit:9551" ./run-actions.sh`.
