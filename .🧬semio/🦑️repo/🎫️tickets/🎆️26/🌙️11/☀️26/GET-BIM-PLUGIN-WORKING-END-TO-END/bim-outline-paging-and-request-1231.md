# BIM outline paging and Section request checkpoint

## Paged outline interaction

The shared canvas and world outline keep the current focus target while a page command is in flight. The listbox reports busy, the paging controls are disabled, and repeated paging or selection keys cannot act on the old page. The destination row becomes active when the new page appears. A rejected request leaves the original row active and lets the user retry. The world outline now uses the same operation-settlement promise as the other gated world interactions.

- The [shared-source review](bim-outline-paging-shared-review.json) records the exact renderer source applied to the worktree. The canonical regression initially reproduced missing pending-state handling in run `20261231T182840751Z-17603-aoc8a4`. After the fix, run `20261231T182953971Z-31643-7z6a79` passed all ten renderer tests.
- The [Chromium component harness](bim-outline-paging-chromium.ts) bundled and mounted the exact working-tree outline source with a fixture controller. Run `20261231T183246910Z-64368-2ibgzy` passed in Chromium 156 for English and German. It used keyboard input to focus a row, requested a page, checked suppression of repeated paging and Space, then verified focus and selection on the new page. This is browser evidence for the renderer component. Full BIM guest, native and packaged-site acceptance remain pending.
- The [frozen follow-up review](bim-outline-paging-frozen-review.json) projects the same change onto the held renderer source. Its keyboard harness passed two tests and 28 assertions in run `20261231T183100516Z-44282-6mlbnt`.

## Section configuration and remaining preview work

The [configuration projection review](bim-section-request-visibility-1231.md) removes unused camera-history and navigation allocations from a Section outline request. Run `20261231T183100511Z-44279-wxae4c` passed its two contract and syntax checks. The visibility vectors and last shared request alias still need metered ownership, and Rust execution is pending.

The [sheet annotation audit](bim-sheet-preview-annotation-starvation.md) reproduced a visible label omission when the scan budget is consumed by earlier off-frame labels. The [scan draft](annotation-preview-scan-review.md) describes resumable traversal and cancellation requirements. Scheduling and retained-output ownership are still needed before the browser preview changes.

The composed `🗑️generated/bim-paging-and-request-followup-exact.json` has 84 changes with SHA-256 `0919ced9f65ce83c37682e33ac106e9a47b9f0765dd9f4235805249479e6ec08`. Run `20261231T183100510Z-44280-qmg53r` verified 38 layered replacements, 14 frozen replacements and 32 additions with no preimage mismatches. The sealed 76-row validation candidate is a distinct source selection.

## Release and performance evidence

The native resolver `20261231T160934492Z-52946-eoa579`, native verifier `20261231T161052548Z-55134-vdpc9z`, package observer `20261231T182209112Z-41776-3yxfzt` and evidence observer `20261231T182213530Z-42669-cf07xh` were live on the latest check. The framework lock at 247 of 254 remains subject to machine capacity admission. No candidate source receipt or new Pages build is available.

The candidate speed verifier gates interaction and frame budgets. It records model-opening durations and currently checks that both views made progress to completion. The code defines no allowed maximum for model-opening time, and this work observed no exact candidate baseline from which to set one.
