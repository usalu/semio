# Dashboard Enrolled Fleet Attempt

At 21:04 UTC on 4 December 2026 the read-only fleet status worker section reported 16 ready, one absent and one silent, with a warning that the section was incomplete because a reader did not answer within five seconds. Ready is a reported liveness state, not proof of operation admission. The first selected worker `g1-m02` had a recently updated ready row, normal pressure and 7,059 MB available; `g1-m01` also reported ready and calm. These observations can change immediately.

The installed public Repo executable SHA-256 `02387166e41c7dddb04012f56254f4200e3f009f04446fcc41dbe74e902e9e96` was invoked with the dashboard-authored exact shape:

```text
repo fleet run --on=g1-m02 test-file -- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile/🧪️tests/🟦️.ts
```

The selected worker declined with category `refused`; the public command exited 2 and reported no worker could take the operation, 17 workers observed, one compatible because pinned to `g1-m02`, and two with headroom. The same command pinned to `g1-m01` also exited 2, reported `g1-m01: declined (refused)`, one compatible and one with headroom. The command offered no more specific worker refusal in its public output. Neither attempt reported acceptance or a test result; neither is evidence of remote test execution or a local test fallback. The registered run owner kept its own output/log under `.cache/f/runs` for each request. No interactive dashboard was launched. A real accepted enrolled-worker result remains unverified.

## Exact Rust migration gap

The native `🚢️fleet-status/⌨️command/🦀️.rs:219,263–265` route admits `fleet status` sections, not `fleet run`. Current `🚢️fleet-status/⌨️command/🟦️.ts:64–65` delegates `fleet run` to `🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts:17–45,51–97`. The TypeScript owner parses the typed operation and `--` literal tail, issues the requester record and cancellation scope, and calls the remote operation client. `🔌️client/🟦️.ts:52–66,77–102,113–117` captures replica cut, chooses eligible named workers, stages the bounded operation request, authenticates transport, follows progress, handles refusals and verifies result origin and operation; native-source requests additionally verify the worker signature. The command validates requested test paths, counts and unverified outcomes before success. A Rust migration must preserve those authority and identity checks, timeout/cancellation, progress and terminal result behavior; a Rust parser or the existing native fleet status reader alone is not the remote-run implementation.

The preceding `dashboard-fleet-real-routing-acceptance.md` provides actual dashboard declaration to real command parser and client staging with a simulated ship refusal, the bilingual headless dashboard fixture, and a neutral acceptance case and verifier. Neither that fixture nor these declined enrolled attempts proves a signed successful worker result. A future admitted worker run should capture exact request, observed accepted origin, authenticated terminal receipt and dashboard session correlation; verify no local fallback and test cancellation separately. Do not substitute an unverified requester status for worker evidence.

## Actual selected-worker keyboard request on 5 December

On the real checkout the German Fleet pane showed g1-m02. The first early shortcut reported that the workspace worker-test command was unavailable. The standalone command inventory independently returned the authored command after 7.42 seconds. A separate attempt that changed only the socket directory encountered a daemon readiness failure. The corrected test uses its own named daemon instance, socket directory and preferences, and waits for both the selected worker action and the published command inventory.

The frozen dashboard 54370aa85e66 then opened the selected worker form. A keyboard submission produced one daemon session, command ID tool:workspace/fleet-test-worker. The independent public run record matched the PID, selected worker g1-m02, tracked fixture, literal argument separator and exit code 2. The actual cache health endpoint returned HTTP 503 with a localized one-second retry hint before worker acceptance. This run establishes end-to-end keyboard routing and surfaced refusal. Positive remote completion and cancellation of an accepted operation still require a healthy store. [Task and public receipt](🗑️generated/routes/enrolled-keyboard-7pggiht4/result.json) · [Task output](🗑️generated/routes/enrolled-keyboard-7pggiht4/task.log)
