retired: handover to H423 (03:3x, 12/01). Stages are in /Users/ueli/semio-wave-sp/1201/H411/ (SP). Tools: SP/restage.py <stage> [--write] [--skip=x] (3-way merge of stale files; recovers bases into <stage>/base), SP/stale.py <stage> (OK/STALE per base), SP/findbase.py.

## Stage state (all merge-only, none land-checked except H384 once; addendum 02:15: lanes run no land checks)
- H384-on-H397: SP/H384-on-H397. Restaged on live at 03:2x after H407 landed (gates merged clean, bases fresh, stale.py clean). Includes the running-budget capacity-fake fix (suite,env,body,_kind,wait). H403 RED at 03:21 was the stale gates conflict: this restage answers it; H423 only needs to re-post READY (my 'H411 takes H419 and H384' line is in coordination.md, no READY line posted yet for this restage).
- H419: SP/H419 = unsplit copy of H419/stage (fresh bases). RED 03:21: land-policy-invalid '/rechecks is not allowed': the stage changes land/🔣️.json (adds "rechecks":{"maximum":3}) AND land/🧬️schema/🔣️.json (adds rechecks to properties + required) in ONE stage, but the checker validates the staged policy with the LIVE schema (gates/🟦️.ts:247 readLandPolicyV1). Plan (not started): split into H419a = schema only with the rechecks PROPERTY added and NOT in required; H419b = everything else incl. policy json and the schema `required` addition, base of the schema = H419a output, stage.json "after":["<H419a id>"] (format as SP/../H404/H382s2/stage.json). H423 owns this.
- H407: SP/H407 (RESTAGED, queued by H403 02:46; landed 03:16).
- H400: SP/H400 (RESTAGED 02:5x: no longer edits the helper sidecars/tests/child.ts; test writes its own chatty.ts). Queued after H414.
- H398: SP/H398-stage: includes land/🔣️.json overlay.inputs += the two 🎓️teaching files named by the bench catalogue (fix for the bench 'every edited file exists' refusal; overlay lacks 🎓️teaching). Queued after H408.
- H387: SP/H387-stage, H381: SP/H381-stage, H390: SP/H399-H390 (replica conflict ledger; H382/stage-2 needs it first). All posted RESTAGED/READY; tail of the queue.
- H394 closure test: 2 failures are an overlay artifact (git absent in land overlay: git grep returns 0), live passes 4/0; see coordination.md line 'H394 closure-test attribution'.

## Findings for the gate owners
- landDeclaredTestsV1 (land/🔬️gates/🟦️.ts ~275) treats every written .ts under /🧪️tests/ as a test file; a stage editing a helper there (child.ts, daemon.ts) is refused ('no rule gives it a runner'). Not fixed; stages avoid editing such helpers.
- Land overlay holds only roots 🧰️framework, .storybook + overlay.inputs: tests that read other tracked files (🎓️teaching, git) fail in overlay and pass live; cure = overlay.inputs (done in H398 for the bench catalogue).
- A stage that changes land policy json and its schema together cannot pass (live schema validates the staged policy): split in two stages.

## Housekeeping
Monitors stopped. ~/.l-H411 and ~/.l-H411b removed. Logs T/🗑️generated/H411/ (check-H384.txt, check-H387.txt, check-H400.txt, closure-live.txt): delete when done. No processes of mine are running.
