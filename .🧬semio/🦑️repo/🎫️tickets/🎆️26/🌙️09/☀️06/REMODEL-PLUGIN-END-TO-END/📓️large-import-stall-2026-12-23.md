# 📓️ Large photo import stall (2026-12-23, 20:10)

Probe: `🧪️remodel-live-journey/🩺️large-import-probe.mjs`, served core of the 19:04 build, guest diagnostics on.

## Measured
- One 38 MB noise photo and five small ones: 0 of 6 photos after 40 s and still 0 after a page read. (A 1.4 MB "large" photo: all 6 in.)
- The page is not idle: more than 27 000 reactor turns in 80 s, `sources=["command_ingress"]`, longest streak above 20 000.

## Who waits
- Host: not waiting. The command-ingress drain (`PluginRuntime/🚚️handle-turn-drive`, `commandIngressDrainContinuesV1`) keeps submitting turns while the guest says `more-work`, with no ceiling. The typed-operation drain (`drainTypedOperationBatches`) does the same.
- Shard worker: its drive stops only on `carried`, `budget`, `steps`, `input`, `closed`; the host asks again.
- Guest: waiting party. The command stays in its ingress lane (`has_runnable_work` covers an occupied lane, so more-work is armed) and no turn advances it. A re-arm is therefore not what is missing here.

## The only gate named in the stuck turns (last line, verbatim)
```
gate=drain-maintenance:source-unfunded fuel=49999945 now_us=Some(48319700) deadline_us=31536000303700 grant=RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 16777216, maximum_release_bytes: 133, maximum_depth: 64 } step_seq=None yield=false loan=RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 16777216, maximum_release_bytes: 1048576, maximum_depth: 4096 } items=1/64 copy=12/1048576 capacity=0/16777216 release=32768/133! depth=2/64
```
`runtime_drain_maintenance_source` (`⚛️reactor/…/♻️reactor-lifecycle/🧯️cleanup-pumps`) quotes 32 768 release bytes and is offered 133, every turn.

## Not settled
- Whether that starved maintenance step blocks the command, or the command's own owner returns pending without noting a gate (`retire_command_ingress` answers Pending silently).
- Why only 133 release bytes are left: the close loan is 1 048 576.
- The 2-of-36 case was not reproduced.

Axes of the same line (demand/offered): `items=1/64 copy=12/1048576 capacity=0/16777216 release=32768/133 depth=2/64`; current grant release 133, loan release 1048576.
