# Stable 3D Transform Window Setting

The mounted Chromium run of `fem-gumball-window-smoke.ts` passed on 3D stable at `http://127.0.0.1:6098/`. It verified the receipt before and after the run: `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`.

The test selected a different Results source through the normal Results action, activated Model → Utilities → Transform, disabled Rotate using its visible checkbox, and waited for the authoritative published value to become false. Closing and reopening Transform retained false. After closing Transform, the normal Model reset action restored the published Rotate value to true; the Results source and document roster remained unchanged. This covers separate Model and Results window ownership and the visible toggle lifecycle, not isolation between two Model windows.

Run with `FEM_EXPECTED_DIGEST` set to the receipt above and `repo tools exec --light bun -- <ticket>/fem-gumball-window-smoke.ts`. The current stable source and port are intentionally pinned by the fixture.

The existing queued-camera reset smoke was also rerun successfully on 2D and 3D with `--rapid`, adding `--pan` for 3D. A separate 3D `--rapid` Focus attempt restored the views but failed its existing actor-order assertion because the trace contained one pre-reset setCamera instead of the two assumed by that assertion. That Focus run is not claimed as a pass or as a proven product defect.
