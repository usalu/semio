ready to land: /Users/ueli/semio-wave-sp/1201/H403/LT1 (queued `LT1b ... LP1b` at the queue head; precheck OK for LT1b)

# RS21: restage LT1 as LT1b

- Cause: live moved `🧭️flow/🟦️.ts` (TY2 drift recheck: landChangedStagedV1, landDriftedV1, landClaimHoldV1, settle loop). `📖️texts/🔣️.json` also moved (merged clean).
- Flow: 3-way merge, one conflict hunk (import lines only). Resolved by taking live's imports and adding `landPresentV1` to the `../🟦️.ts` import. Both LT1 (present/hunk notices) and live's settle/hold code kept. Texts base also bumped (clean merge). Land `🟦️.ts` and tests were unchanged on live.
- Bases rewritten atomically: flow 49aa941b..., texts a974eecd...; stage tree flow/texts replaced with the merged bytes.
- Queue: `LT1b` at head after LP1b (LP1b already landed 09:53); no other `after` named LT1.
- Proof (overlay `~/.l/3f08/boot-RS21`, nice 15, transpiler cache off, deleted): proof.py layered 6 files, 0 rebase conflicts, tsc 0 errors in stage files; direct `bun test` land/🧪️tests/🟦️.ts: 76 pass / 0 fail (--timeout 60000, load ~46). Scratch: /Users/ueli/semio-wave-sp/1204/RS21/.
- Other queued precheck problems (not mine): GI1d door, TY1c and TC1g tests.
