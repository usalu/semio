# Backspace undo that vanished: root cause (Dec 15)

## Symptom
Journey `journey-layers-arrange-28.mjs` step 33 failed on k16 under load: after the Backspace delete, Mod+z left `{"layers":1,"selected":0}` for 29 s. Idle reruns pass. Under 28 CPU hogs it failed in about a third to a half of the runs, on either the first undo or the Backspace undo.

## Root cause
The ShellHost program-dispatch funnel (`program-dispatch/🟦️.ts`) reruns any command that settles `interactive-job.stale`, assuming it "was cancelled unapplied". That is false for undo and redo. They commit with `CommitPolicy::RebaseOnLive`, so they are never stale at validation. Under load the reserved history commit applies, and then the operation settles `interactive-job.stale` (a newer commit moved the root while the publication was settling). The shell re-sent the undo. The second undo also reverted the paste, so the state ended at 1 layer and nothing selected. A poll every 150 ms missed the transient 2-layer state.

## Evidence
Deterministic trace under stress (`bsg-en-1`, diagnostics armed), for ONE keypress:

    press Mod+z
    [os-shell] dispatch program undo seq=14
    [TRACE] history route action=undo            <- applied
    [os-shell] stale retry (invoke) action=undo attempt=0
    [TRACE] history route action=undo            <- applied a second time (~220 ms later)

A second Mod+z later only popped one more step, and a wedged `setCamera` op was refused as `completion-unconfirmed` after 30 s (secondary symptom, shown as the usual notice).

## Fix
`program-dispatch/🟦️.ts`: `staleRerunnableV1(verb)` is false for `undo` and `redo`. All three stale rerun sites (actor path, invoke throw, completion stale) no longer rerun them. A history verb that settles stale has already applied, so it is reported as applied. A thrown stale is refused through the normal path, with the existing en and de `interactive-job.stale` notice. The history step is applied exactly once, and a failure is never silent.

## Regression tests
`🧪️tests/🏁️operation-fault-settle/🟦️.ts`, group "history verbs are never rerun on stale": undo and redo, once stale on completion and once stale on invocation. Each asserts exactly one invocation. They failed before the fix (they timed out on the rerun) and pass now. The 14 "declared fault respects ... notice origin" tests in that file were already failing before this change (detail text mismatch) and are unrelated.

## Results
- Stress, step 33 only, 28 hogs: 5/5 pass after the fix. Before the fix, 1 of 2 to 3 of 6 failed.
- Full layers journey against the served k16 build, idle: en 38/38 PASS, de 38/38 PASS.
