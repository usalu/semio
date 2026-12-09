# RF2 12/07: JW1a refusal (journal test "failed without a named test")

Cause: not the lock change. `build:build-resident:setup-sdk` (genuine birth of every resident test file) calls `nxInstallationPathV1(originalRootOf(...))` = `machinePathV1(root,".nx","installation")`. Lanes (stage/snapshot, `📸️snapshot/📌️read`) declare `SEMIO_MACHINE_STATE_DIRECTORY=<live>/.cache`, which maps `.nx` to `<live>/.cache/nx`; the undeclared live checkout keeps the pointer in `<live>/.nx/installation` (`.cache/nx` does not exist). Recurring since 12/02 (H440, B013550, B134904, B174648, WD3a, OV2a, JW1a).

Fix (in stage JW1a, `🧪️testing/🌱️genuine-birth/🟦️.ts`): `genuineToolkitRootV1(held, environment)` returns the owner of a declared `.cache` state directory for the Nx installation lookup; the stores stay on the lane root (live root there fails "Exact Original workspace required": storage requires workspace == caller root). Test in `genuine-birth/🧪️tests/🟦️.ts` with a Python path oracle. Bases refreshed; the peer's debug-text edit of "Finite genuine test budget required" in the live file is not carried (stage restores the original text).

Proof: stage test: journal 9 pass, lock 8 pass, genuine-birth 5 pass + 1 fail ("harness runs a file beneath the declared genuine birth", target-execution birth, "Original target execution preparation deadline exhausted" at 120 s under load 22; sdk:false, code untouched; same text in B174648). A live run of that test file was started to confirm it is red on live too; if it lands red because of load, requeue.
Queue: JW1a after GP1d GP1a WD3a TH2a TH3a (TP1c no longer queued); precheck OK (JW1b too).

Live confirmation (snapshot 09f09effb6ea, no stage): genuine-birth test file is red on live too, 4 pass 1 fail, same "harness runs a file beneath the declared genuine birth" test (134 s): pre-existing, not caused by JW1a.
