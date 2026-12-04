# Pane recovery through the macOS fleet

The local Pane retry on frozen snapshot `53afc633c17b` ended with SIGKILL before either named assertion ran. Repo could not attribute this kill to a warden action. The last Cargo output showed a native unit held back while the host was swapping. Repo reported that Cargo refreshed the CAD artifact's lockfile and propagated it back because the live tree still matched the captured version. That tracked writeback remains in place.

One macOS Pane watcher, PID 39326, is live. It waits for fresh effective cache space above reserve and newer accepted cache writes, then checks two consecutive signed scheduler samples for the same compatible macOS worker covering the requester's source cut. It submits one declared test-file operation for the full Pane view-model suite and requires a signed successful result for that exact file and worker with an executed-test census. This route currently waits without a local duplicate or a second broker submission.

All 11 recovery harness tests passed, including SQLite comparison for the minimum executed-test census and rejecting receipts from an unintended worker or an unverified run. The existing Linux command retains its previous arguments and result checks.

Import Progress remains on frozen source `d447f2146853`. CAD Dev reached 574 owner checks in the current inventory pass. The backing-floor observer remains active. The cache role still runs `88882605257f`; the latest mirrored disk closure had advanced to `c38cbb37da5a`, which was different from the newest local closure at the sample. No new running cache closure was confirmed.
