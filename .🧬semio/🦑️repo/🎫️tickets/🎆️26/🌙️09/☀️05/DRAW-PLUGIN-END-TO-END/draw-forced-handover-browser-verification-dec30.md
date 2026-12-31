# Forced writer handover

A displaced Draw editor can use **Open as a copy** or **Save File** to preserve its live edits. The mounted regression exercises the recovery UI with the real archive and image custody. It checks that one recovered copy contains the unsaved archive and referenced image, that Save File emits the live archive, and that opening a copy with missing image bytes produces a visible refusal. It also checks that the original document's saved record remains unchanged. The final focused run passed 3/3 tests (`20261230T193605098Z-13710-f9kano`), and the full mounted twin-document suite passed 22/22 (`20261230T193537675Z-84159-iobhcl`). Sharp independently decoded the test PNG to the expected RGBA pixel (`20261230T193545996Z-93468-iefnpk`). See [the mounted regression report](draw-force-handover-copy-fix-dec30.md).

The isolated browser harness runs the production tab, library, IndexedDB record store, blob store, and custody modules. Two pages use actual Web Locks, IndexedDB, and BroadcastChannel. The fixture suppresses delivery of the handover request to the original owner after recording that the browser delivered it, forcing the unresponsive-owner branch. The replacement advances the epoch, leaves exactly one writer lock held, and saves revision two. The old owner reports exactly one claim loss after clearing its local epoch. A direct stale store write with current document custody and the matching revision is rejected as `follower`, and the saved replacement bytes remain intact.

| Verification | Result | Run |
| --- | --- | --- |
| Chromium 156.0.8078.4 | Passed the two-page storage and lock probe | `20261230T193553403Z-99763-82cyf1` |
| WebKit 27.2 | Passed the same probe | `20261230T193553393Z-99762-anie3c` |
| Firefox Nightly | The installed browser exited before navigation with “Could not find profile folder.” A dedicated profile and an independent Node.js launch also failed. | `20261230T193512859Z-56140-o4odtd`, `20261230T193526613Z-72125-pbt0mp`, `20261230T193633488Z-45878-85l8ve` |
| Release source policy | Three tests passed, including absence and stale-hash checks for the library shell and its translation schema. | `20261230T193553386Z-99761-prty73` |

The browser harness runs against the authored modules with a test-sized handover wait. The mounted regression covers the Draw dialog and archive interactions. The full Pages candidate and its acceptance remain pending. Checked producer receipts at `20261230T193600771Z-8714-zhbrzm` still show the native and frontend producers queued behind the host memory budget.

Run the fixture through `repo tools exec --light bun -- <ticket>/draw-force-handover-browser-dec30.mjs chromium`, or use `webkit` or `firefox` in the same command.
