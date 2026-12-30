# World preview GPU recovery

The initial failed WebGL 2 probe used `WorldCanvasFaultNotice`, which was an accessible alert but had no retry, unlike the context-loss `GpuUnavailableNotice`. Its availability state never changed, so the view could not recover without remounting. This was a real retry defect as well as a stale alert selector: the initial fallback also lacked the shared `gpu.unavailable` code.

World3dHost now uses the shared localized GPU notice for initial refusal and marks the fault retryable. Each Retry probes once; a repeated refusal leaves the alert and Retry focus in place. A successful probe resets the canvas device and restores focus to the viewport. The outline stays mounted and selected through both outcomes.

The expanded Chrome test forces initial refusal, interacts with the outline, retries while still refused, checks exactly one additional probe, alert visibility, Retry focus and retained selection, then enables WebGL and checks canvas recovery, viewport focus and retained selection. The existing actual context-loss and restoration checks remain intact.

- Original failure: `20261229T120447727Z-75739-l3ffhc`, drawing passed and initial-refusal alert timed out.
- A temporary single-module captured worker-wire overlay was needed while a concurrent worker schema had not yet landed. Scoped run `20261229T120859083Z-88012-63rw5p` passed 1 test / 41 assertions. An earlier scoped attempt `20261229T120828561Z-86433-ouefxi` timed out on the initial healthy canvas; its immediate retry passed. The overlay has been removed from the test.
- Once live schemas landed, fully live Chrome run `20261229T121007017Z-90913-l2fa1m` passed both world drawing and outline: 2 tests / 60 assertions. The production renderer source was tested live; the already captured release was not restarted.
