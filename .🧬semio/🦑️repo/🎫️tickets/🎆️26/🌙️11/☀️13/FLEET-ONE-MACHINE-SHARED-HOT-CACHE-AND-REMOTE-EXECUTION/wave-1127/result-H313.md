ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H266/stage-1 (independent), /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H313/h288-stage-1b AFTER H278/stage-verb (or /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H313/h288-stage-1 if verb does not land first), H278/stage-writers fixed in place (gate check pending (train))

# Result H313 (repair partner 8), 21:10
- H266/stage-1: red = missing declarations; staged project-farm/🟨️.d.mts. Workers: typecheck g1-m11, tests g1-m07 and g1-m03 passed.
- H288/stage-1 and stage-1b: 4 stale test-file files re-merged on live (T/🧰️scripts/H313/restage288.py, compose.py). stage-1: typecheck g1-m15 passed, 8/9 tests green, the 9th (mcp build-surface) red on live too, green with stage-verb. stage-1b (composite with verb): typecheck g1-m15, all 10 tests passed on 5 workers.
- H278/stage-writers: TS2769 in driver-writers test fixed (typecheck g1-m01, test g1-m01 passed).
- Capacity-grant finding and the swap hypothesis (refuted, with numbers): W/findings-H313.md.
- Never ran: nothing of the above on the coordinator; the train's cumulative gate still judges the batch.
- H313 retired 21:20: loop watched train until S-F landed 21:17, no unowned red seen after the writers fix; handover: stages above, scripts T/🧰️scripts/H313.
