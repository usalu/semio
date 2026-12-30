# Installed ownership for already matching Pages files

An existing Pages file could match the candidate exactly and still be absent from the installed receipt. The publisher treated every identical unmanaged file as foreign, even when the caller supplied an exact adoption grant. This prevented a strict installed-custody check from passing for a candidate that reused a file already present in the checkout.

The publisher now verifies and consumes an explicit existing-file digest grant before handling the unchanged case. Matching authorized files enter the installed receipt without a content rewrite. A stale digest is rejected. Matching files without a grant retain the existing unmanaged behavior, and protected paths and immutable release assets retain their existing restrictions. The ticket dry-run plan now emits exact grants for eligible identical files currently missing from ownership.

- The identical-file adoption was rejected as unused before the fix in `20261230T035807577Z-84280-ux7xdm`. The current publication suite passed 45/45 in `20261230T035850133Z-11095-pgkfk9`, including dry-run behavior, stale grant refusal, default unmanaged behavior and receipt-only adoption.
- The Vite-backed controlled release fixture now begins with a matching unmanaged installation icon and a differing old index. The real promotion adopts both and rewrites only the differing file. Release verification, pinned promotion, installed bytes, installed icon ownership and packaged worker checks passed in `20261230T035850129Z-11096-evzmlv`.
- The ticket's adoption-plan fixtures passed six cases in `20261230T035815276Z-88673-2t83qu`, and the existing tree fixture passed in `20261230T035800535Z-79571-fiwgol`. [Promotion plan verification](draw-promotion-receipt-custody-audit-dec30.md)
- The takeover busy status now uses retry guidance in English and German for guarded mutations, timeout or refusal. The mounted save-state suite passed 12/12. [Takeover status verification](draw-takeover-busy-wording-dec30.md)

The fresh native and frontend producers and Chromium validation remain live in host admission. The promotion checks used ticket fixtures and did not update the existing Pages preview.
