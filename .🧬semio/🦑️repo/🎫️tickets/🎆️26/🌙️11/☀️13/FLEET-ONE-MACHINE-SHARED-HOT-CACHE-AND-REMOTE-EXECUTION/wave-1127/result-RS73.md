# RS73 (12/06): capacity group restage. Precheck OK for all 20 stages (restricted run over the group and its ancestors, 04:0x). NOT proven on the chain: all 7 proof slots were taken for 45 min, the boot job was withdrawn. Only a bun transpile of every touched .ts (it found and I fixed two merge duplicates).
Stage dirs unchanged (edited in place); old trees are not kept. Old dirs under 1205/RS68/<id> are stale 12/05 22:41 leftovers, never queued, ignore.

- H440i -> H440j (added by coordinator): warden tests and replica boot test token-merged on live; queued before H445A0q; FX13c and H445Be now `after` H440j; MOUNTED tests untouched, not weakened, not proven under load.
- H445A0p -> H445A0q: job-slots import conflict kept both imports; 2 refined merges; still HOLD-PV3 (PV3 wait-notice and prose-wait reds were against an older tree; the wait-notice test now expects only typed lines, not re-proven).
- H445Bd -> H445Be: rebased on H440j; dropped run-record/job/schema wording file (the job module is not on live, it is in JH1e; JH1e's own wording "wait for free memory" may trip the prose-waits law); still HOLD-PV3 for the 3 prose-wait schemas.
- N2f -> N2g: status file kept both (live's liftPreviousFormatGrantV1 + stage's sweptAtV1).
- H447h -> H447i: cargo-grant imports kept both.
- L5c -> L5d: refined merge on decision.
- H461i -> H461j: rebased on H445A0q's gate tree (its base was an older A0 tree); grantLine/extra kept with live's `line=hostWaitingLineV1(..)`; evaluation line from live; removed a duplicated storage-gate block the merge created.
- H478g -> H478h: live already has lane admission (lanes/admission). Dropped the duplicate gate-wiring module and its test; kept only `reservedLedgerV1` (moved into live admission module) + test, `aloneLine` for a lone lane step, ledger wrap in the gate. New title.
- G1n -> G1o: host-capacity merge: floor=Math.max(estimate.floor, highWater), scale(..., floor, planFloor); scheduler and ticket token-merged.
- A1l -> A1m: command file token-merged.
- MM1a5 -> MM1a6, MM1e8 -> MM1e9: decision/sampling token-merged; after A2f now A2g (RS74).
- MM1b6 -> MM1b7, MM1d3 -> MM1d4, MM1c-a8 -> MM1c-a9: rebased on new A1m/MM1a6 trees (clean).
- JH2a7 -> JH2a8: job files already based on JH1e's tree; `after` JH1d -> JH1e (JH1e is queued now).
- JH2b8 -> JH2b9: scheduler token-merged.
- HR2b2h -> HR2b2i: the stage splits decision into law/host/wire/generation; 27 live line changes of the old decision file ported into the moved code (`port.py` line anchors; freeObserved block merged by tokens; imports of observation added); duplicate sweptAtV1 removed.
- HR2b4d -> HR2b4e, MM1g-a7 -> MM1g-a8: rebased clean / decision type token-merged.
- queue: ids bumped, every `after` rewritten, H440j inserted before H445A0q; one atomic write each.
