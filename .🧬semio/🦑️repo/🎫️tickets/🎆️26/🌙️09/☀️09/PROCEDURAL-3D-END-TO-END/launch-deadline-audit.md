# Launch Deadline Audit

## Current owned launches

At the read-only process snapshot, React31 scheduler root PID 11619 was live and independent acceptance PID 12467 had run 1h31m. Its `SEMIO_PROBE_DEADLINE=10800` gives it roughly 3 hours from its 06:23:40 local start, approximately 09:23:40 local. WGPU mounted owner PID 2104 started approximately 07:09:33 local with `21600 --wgpu-only --keep-serving`; it launched dev root PID 2107. Its acceptance deadline is approximately 13:09:33 local. Precise timers begin in the scripts, not necessarily exactly at process start.

## Consequences

`react-acceptance.ts:18-27,43-69` waits for the recorded root and a serving lease only until its observation deadline; expiration throws in the independent watcher. `watchReactProbe` in `🔍️mounted-launch-policy.mjs:22-29` stops its own probe child if the owner/lease fails, while `react-acceptance.ts:54-63` never stops the scheduler root. `🔍️canonical-react-watch.ts:9-14,37,44-55` also bounds first probe and its marker; `🔍️canonical-react-journey-watch.ts:21-44` rejects an expired marker and bounds later checks by that original deadline. Thus long compilation can exhaust acceptance time or leave too little time for all probes, even if the server later becomes ready.

The WGPU case is materially different. `🔍️mounted-acceptance.ts:50-56,72-96` starts the six-hour phase clock at launch and, on listener wait/check failure or timeout, always stops its owned dev child in `finally`. `🔍️mounted-cleanup.ts:42-57` times and stops the checker; the outer phase then stops the server. `--keep-serving` enters the indefinite ownership hold only after all acceptance checks pass (lines 89-92). The WGPU standalone watcher and each nested browser check also have the remaining acceptance deadline (`🔍️canonical-wgpu-watch.ts:22-24,96-128`, `🔍️watch-evidence.mjs:61-81`). Individual request limits are 30 seconds for a renderer file and 5 seconds for the route, but the outer phase is the launcher-killing authority. A separate observer cannot extend that owner clock. `mountedOptions` sets the default to 10800 seconds and caps explicitly requested mounted phases at 21600 (`🔍️mounted-launch-policy.mjs:32-43`).

## Reattachment

React has an explicit attach entry; with the original launch still alive, a new unique run ID avoids the exclusive marker from the old attempt:

```sh
SEMIO_LANGUAGE=en SEMIO_PROBE_DEADLINE=21600 repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/react-acceptance.ts 11619 /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/procedural-3d-dev-react-31-prepared.log 1796448203627 auto react-retry-31-reattach-01
```

This remains an observation of the original launch, not a second server: the entry checks PID birth, reads cut candidates from its log, requires the serving lease and receipt, then checks listener ancestry to that exact root before and during probes (`react-acceptance.ts:18-63`, `🔍️canonical-react-lease.mjs:12-44`). Select another unique ID if the illustrated one was already used. No attach command was executed by this audit.

WGPU has no analogous mounted-owner reattachment or timer extension: `🔍️mounted-acceptance.ts:14-19,50-55` always creates a fresh launch. Its lower-level `🔍️canonical-wgpu-watch.ts` can observe an existing serving launch when supplied a fresh run ID, the real root PID and exact process start, truthful lower bound and log path, port and listener identity, and either a fresh same-run `wgpu-current-witness.ts` for live mode or the exact prepared-cut record. It rechecks owned ancestry, renderer hashes, activation and served bytes. That standalone operation is not a handoff and does not change or protect the mounted owner deadline; no safe command can be asserted until a real listener and witness exist. Never run mounted acceptance as a supposed attach: it starts another server.
