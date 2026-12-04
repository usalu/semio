# Host Parent Capacity Audit

On 2026-12-03, `repo capacity status --json` showed PID 26707 holding command grant `2mGxV9KjLK_F6PZ1yxrG2g`, reserved 3600 MB, observed 0 MB, labelled `edit-health typescript`. The same PID waited on `B_p5zqiwAcY4Ek1NDrbAOA`, an `exec` reservation for 4096 MB labelled `typecheck compiler`. The parent record had `lentSinceMs` set, so its displayed reservation did not establish that it was charged.

The snapshot evaluation had 780 MB headroom, with 3125 MB available, a 2048 MB floor, pressure `warn`, and 26369 MB of swap in use. The 4096 MB request therefore did not fit even while the parent was lent. The snapshot also reported 10146 MB unmanaged and a budget binding. Separately, a human-readable snapshot reported -2580 MB spare and a swap-pressure wait. Values change between samples.

The gate lender publishes `lentSinceMs` when the non-retained owner has waited and is childless or its process tree waits (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`, lines 654–667). The admission decision filters lent grants out of `active`, from which unrealized, committed and CPU charges are calculated (`📏️decision/🟦️.ts`, lines 430–443). Thus this sample does not demonstrate a parent charging itself. A separate nested graph plan path supports parent reservation extensions, but this snapshot alone does not establish that it applies to the exec request.

No source change or live-job intervention was made. This observation does not rule out a transient unlent interval or a different nested-reservation defect; neither has been reproduced with a neutral fixture.
