# host-surfaces, 2026-12-22

## Part 1: no remount while a scene pages in (live TypeScript)

- `🖼️surface-views`: `PagedSurfaceView` holds the last complete scene (spine and lanes as one pair) and renders the
  same host instance with it until the successor is complete; a thin progress bar lies on top. Selection and
  gesture overlay lanes stay live. The first load shows only progress, as before. An outdated load is dropped.
- Tests: `🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes` (`🔣️held-scene.json`). Two stale tests there were repaired
  (selection is an overlay lane; `icon-render` has a lane).
- The idle pointer-move item was not examined; it belongs to host-input now.
- Not seen in a browser.

## Part 2: content-addressed mesh resources

See `mesh-resources-1222.md` and `mesh-resources-1222.patch`.

## One-time natural source receipts (browser)

The guest hands a completion or cancel receipt to whichever turn of the instance polls first without an event.

Turns that could take it from the TypeScript driver:

- local: settle continuations inside the held lane, calls run beside the lane, the unlaned `queryInstance` turns;
- server-hosted: the follow-up polls of the same action (`driveTurnResult`), redraws and document deliveries between two steps.

Fix: the receipt of every turn is kept per running transfer (`createNaturalSourceReceiptsV1`), local through `watchPluginTurnIngressV1`, hosted through `ReservationPollLanes`. The driver takes a kept receipt before it polls again.

Open: a server-hosted document that closes after another turn took the receipt refuses further actions, so that import is still reported as interrupted.

Tests: `📚️natural-source/🧪️tests/🚪️runtime.test.ts` (5 new, all fail without the fix), `natural-source-hosted.test.ts` (2 new, both fail without the fix).
