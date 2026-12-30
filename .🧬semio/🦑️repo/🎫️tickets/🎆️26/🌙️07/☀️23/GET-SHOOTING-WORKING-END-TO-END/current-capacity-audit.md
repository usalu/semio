# Shooting native browser core capacity audit

Read-only snapshot at 2026-12-30 approximately 05:08 UTC. No jobs, scheduling, leases or product files were changed.

No immediately usable, authorized compile route was established. Local `repo capacity status --json --summary` reported 4,434 MB available, a 2,457 MB floor, **-645 MB admission headroom**, 15 running grants and 19 waiting requests. `repo leases status --json` reported no lease cycles; memory admission, not a proven stale lock, is the blocker. The graph service PID 92838 had two graph-plan waiters requesting 2,048 and 2,905 MB, both reported as memory blocked. Old grants alone do not prove they are stale or safe to remove.

`repo fleet status --json --section=hosts` reported one free host, g1-m12, with no execution record. `repo fleet why-not-ready g1-m12` returned exit 1: the readiness loop is not running and its readiness record is approximately 11,573 minutes old despite a recent host report. The workers view says its native stage failed and withholds tools, cargo and run. The other reporting hosts were busy or refusing headroom; the remaining hosts were offline or unknown. A free host sample is therefore not evidence of an available compile agent.

`repo fleet status --json --section=sealed` reported no drift or blocked entries for repo command and graph-query slices. These are repo infrastructure slices, not evidence that the current Shooting native browser core is compiled. `repo cache status --json --tasks` with the semio backend reported 12 entries totalling 5,037,462 bytes; it did not identify an exact matching Shooting action or output. The previously observed physical package cannot establish current-source equivalence without a matching action key and verified output. No safe cache shortcut was established.

Read-only checks to repeat as capacity changes:

```sh
repo capacity status --json --summary
repo leases status --json
repo fleet status --json --section=hosts
repo fleet why-not-ready g1-m12
repo fleet status --json --section=sealed
repo cache status --json --tasks --tool=semio
```

Continue the existing canonical run when admission becomes available; do not launch a duplicate on the evidence above. A route via g1-m12 requires its normal readiness and execution capability to be restored and confirmed first. Confirm any cache hit against the current task's exact action key and output before treating it as a current build.

## Installed Pages entry timeout

Read-only review of the old installed Pages acceptance on 2026-12-30: run `20261230T075616962Z-63354-4cz2c5` logged a decoded 256×256 root drawing, then timed out after 120 seconds waiting for `.semio-icon-render-host img` to become visible. The direct entry's HTTP status and File menu checks precede that wait in the current harness; the log alone does not identify a failed request, browser exception, or rendering cause. No diagnostic JSON was present in that output, so the cause cannot be established from it.

The focused direct-error-page run `20261230T075912298Z-82948-jy0u9e` subsequently exited 0 in 12.676 seconds and logged HTTP 200 and a decoded 256×256 drawing for `/404.html`. That is evidence of an intermittent or context-dependent failure, not proof of its cause or of all entries in the same browser session. The acceptance script opens a fresh page for each entry but retains the browser process; each page waits separately for DOM content, File menu, and image, with 120-second limits. `production-release.md` records that the earlier accepted package passed all four entry routes before installation; its installed normalized receipt is `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. This review did not start a browser or modify the checkout.
