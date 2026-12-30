# Detail browser parity and responsiveness

Reproduce with the staged Pages release served on `http://127.0.0.1:18765`, a candidate release on another origin, and `repo tools exec node -- <ticket>/detail-browser-parity.mjs http://127.0.0.1:18765 <candidate-origin>`. Start the baseline with `repo tools exec node -- <ticket>/serve.mjs /Users/ueli/Documents/staffage.semio-tech.com 18765`. The harness uses installed Chrome through Playwright, reduced motion, an English locale and a 1280 × 800 viewport. It independently loads each baseline pose and compares the candidate SVG serialization and its inspection-related SVG descendants exactly. It changes poses individually and then on a fresh page in rapid succession, checking the last requested drawing remains after another 500 ms. It reports maximum animation-frame gap and long tasks; it fails on a mismatch, stale result or page exception.

For a release baseline compared to itself, the two bicycle front pose changes produced approximately 294–350 ms maximum frame gaps and 315–356 ms long tasks in individual runs. The fresh-page rapid sequence produced two long tasks around 320–343 ms and took about 724–744 ms to reach the final drawing. These are single samples on a shared machine, not a statistical benchmark. The bathtub changes produced roughly 33–67 ms frame gaps and up to 71 ms long tasks in the initial self-comparison.

Compare release builds on the same host and repeat samples before claiming a speedup. The initial SVG probe covers inspection attributes embedded within the SVG. The 500 ms stale-result window is a useful race detector rather than proof that later replies cannot arrive. Neither probe covers model view, network failure or cancellation.

## Accessible inspection and paused clips

Run `repo tools exec node -- <ticket>/detail-browser-inspection.mjs http://127.0.0.1:18765 http://127.0.0.1:18772` against the staged baseline and candidate release. On 26 December this passed: for the front bicycle thermal view, the complete accessible values table, inspector output after Down, Down, Up and Escape, and the thermal and structural model sections were identical. The parking clip was paused and sought to 0, 1 and 2.4 seconds; each serialized SVG and accessible time label matched exactly. These are three sampled instants, not exhaustive animation coverage. Worker failures were not exercised.

The baseline keyboard probe also revealed a separate existing interaction conflict: Left and Right on a focused drawing bubble to the drawing-set stepper as well as selecting an inspected item. The parity probe uses Down and Up, which select the same items without invoking that stepper. Investigate that conflict independently.

## Cancellation and retry

Run `repo tools exec node -- <ticket>/detail-browser-cancel.mjs <candidate-origin>`. The test subclasses the browser's real Worker, captures a genuine detail result, clicks Cancel, then invokes its original message handler with that held result after termination. It verifies the previous SVG remains, clicks Try again, and checks that the requested pose appears. It passed against the release at port 18772 on 26 December. This deliberately simulates a late delivered callback; it does not simulate worker failure or exhaustively test sheet cancellation.
