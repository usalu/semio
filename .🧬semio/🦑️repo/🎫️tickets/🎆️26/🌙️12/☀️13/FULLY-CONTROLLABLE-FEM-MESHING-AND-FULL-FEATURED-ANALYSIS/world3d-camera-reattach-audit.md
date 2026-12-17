# World3D Camera Reattachment

OrbitControls reports its own camera on gesture end; World3dHost debounces `setCamera` to the exact window. On the stable 3D pan, the authoritative scene camera changed, then reset republished the original guest camera, while rendered WebGL matrices remained at the panned pose.

The external camera reattach effect reset the seed epoch to zero. When the returned guest camera equaled the original attachment text, the projection rig's seed key did not change, so it kept its locally moved camera. The effect now advances the epoch for every genuinely external reattachment. Self-echoes still leave the seed unchanged.

The focused mounted renderer regression for initial pose, gesture echo and reset-to-original passed (1/1; jsdom emitted its standard canvas warning). The stable 3D browser pan/reset probe then passed at receipt `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`, including Results and document isolation. `repo test-file` declined to promote the live tree due unrelated missing infrastructure exports; verification used the repo React Vitest configuration with a ticket-local cache and the real browser.

# Camera Publication Scope

The shell reset funnel awaits `cameraPublicationKey(pluginId, instanceId, guestWindowId)` before dispatching `resetWindowSettings`. Both Canvas2d and World3d register their pending camera publisher only under `CameraPublicationScopeContext`; production window mounts did not supply it. The barrier therefore could not find pending camera work and a rapid reset could race a gesture publication.

The primary, additional, and spawned window mounts now provide that scope. Spawned windows use their guest ID, matching the dispatch funnel's conversion from host window identity. The receipt-pinned live reset browser smoke passed again for 2D and for 3D pan after the host change, including separate Model/Results and document isolation. The existing camera-barrier component suite could not start because its unrelated `boundary-release.json` fixture is missing; this run provides no focused race-test result.

The missing `boundary-release.json` was restored exactly from the original authoring command in the 09:05 session transcript. The complete Canvas2dHost input-contract suite now passes 41/41 using the repo React Vitest configuration. Its pending-camera case triggers a wheel gesture, immediately requests the publication barrier, verifies that publication is dispatched before the barrier completes, and verifies completion only after the authoritative pose is observed; refusal, no-op, and unmount cases also pass. This validates barrier behavior with an explicitly supplied scope; the live window mount smoke verifies the production provider loads, but does not itself automate a rapid reset race.

# Mounted Rapid Reset

The receipt-pinned live browser script `fem-window-reset-smoke.ts` now accepts `--rapid`. It arms a test-only hold of 800 ms timers, generates a real Model wheel gesture, requires a queued timer, invokes the normal Model reset route, and requires the timer to be flushed. Its guest actor trace decodes staged command-page bytes and asserts Model setCamera, queued Model setCamera, Model reset, then Results reset. The script also verifies the Model pose, Results source isolation and document roster.

Both 2D and 3D (`--rapid --pan`) passed with the expected receipt `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`. The timer gate delays scheduled callbacks rather than intercepting completion of an already-dispatched camera action; the trace proves actor order for this queued-publication case.
