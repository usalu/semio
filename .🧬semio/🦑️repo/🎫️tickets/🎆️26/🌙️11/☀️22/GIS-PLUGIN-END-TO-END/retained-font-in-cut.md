# Retained font preparation inside the cut

Cause: the font batch prepared the live origin workspace, so the held row's root and lock were the origin's. Any lock edit after the cut made `check` fail ("lock in the cut differs from the prepared lock").

Fix:
- `🎛️commands/🛠️dev/📸️cut/🟦️.ts`: new `withRetainedSourceCutPreparationOverlayV1(workspace,invocation,argv,digest,body)` borrows the exact digest cut and its private overlay (the playground variant delegates to it); cuts record `retained` instead of deriving it from the playground argv.
- `🌎️hub/.../📸️retained-font/🟦️.ts`: prepares via `withPreparedNativeCargoBatchV1(..., {cut,overlay})` under `overlay.root`; the claim runs under the cut control.
- `🔤️fonts/📸️prepared/🔏️retained.ts`: `prepareRetainedFontPreparationV1` takes `{cut,overlay}`; `check` requires row.root == overlay root, `retainedSourceRoot` == cut, exact manifest/packages, lock inside the cut equal to the prepared lock, and cut inputs/observations equal (recipe bytes are overlay outputs, as for the component cut). The live origin is never consulted.
- Tests: `🔤️fonts/📸️prepared/🧪️tests/held.test.ts` mutates the origin lock after the cut (must pass) and tampers the cut lock (must be refused); `retained-overlay.test.ts` follows the new function.

Not changed: `📸️retained-component` has the same origin-based shape and needs the same treatment if its cut is older than a lock edit.
Unrelated failures seen in `📸️cut/` overlay and land tests (child process, path length) were not touched.

## Follow-up: retained component

`📸️plan/🔏️retained/🟦️.ts` and `📸️retained-component/🟦️.ts` got the same fix: the Hub prepares inside `withRetainedSourceCutPreparationOverlayV1`; `prepareRetainedComponentClaimV1` takes `{cut,overlay}`; `check` requires row root == overlay root, `retainedSourceRoot` == cut, lock and inputs/observations equal to the cut (recipe bytes skipped, as for the font). The claim and its consumer run under the cut control (`body` receives `context.control` = the cut control so the compiler store and emitter refine it). `📸️plan/✅️held/🟦️.ts` already supported the overlay and is unchanged. `held.test.ts` now mutates the origin lock after the cut (passes) and keeps the tampered-cut-lock refusal.

## Follow-up: borrow-only cut and base move

- `withRetainedSourceCutPreparationOverlayV1` (Hub font and component) is now borrow-only: exact digest, receipt and rows identity via `withExistingCheckoutSnapshotV1` and `verifyCheckoutSnapshotV1`; it no longer reads or compares the live root entries. The playground wrapper keeps the capture-time comparison (`live=true`).
- Re-hold refusal (`exact-managed-checkout-generation-required`): the overlay path did not retire or relabel any generation. Its first use mounted the overlay volume (`~/.lv`, created today), and `checkoutSnapshotBaseV1` then moved from `~/.l/3f08/c` to `~/.lv/o/3f08/c`, so every cut kept under the old base failed the `dirname(root)===base` check. New `checkoutSnapshotBaseOfV1(workspace,id)` returns the base that holds the generation (current, else the plain pre-volume base); used by `withExistingCheckoutSnapshotV1`, `holdCheckoutSnapshotV1`, the cut module and both retained `checkSource`s.
- Tests: font `held.test.ts` (live root gained an entry and a moved lock; re-borrow after the overlay run), `base-of.test.ts`, `retained-overlay.test.ts` follows the split.
