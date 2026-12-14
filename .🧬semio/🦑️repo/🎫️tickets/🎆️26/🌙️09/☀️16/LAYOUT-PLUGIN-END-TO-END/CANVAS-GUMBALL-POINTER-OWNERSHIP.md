# Canvas Gumball Pointer Ownership

The shared React Canvas2d gumball previously accepted a second pointer press and processed any pointer move, release or cancellation while a transform was active. A second touch could replace the live gesture and leave its streamed transaction unresolved or commit another pointer’s coordinates. The overlay now retains the initiating pointer until it ends, ignores competing pointer events, and accepts primary-button starts only. Blur, capture loss and unmount still abort the owner’s live transaction.

A language-neutral event fixture drives a mounted React regression using the existing body/transform corpus. It includes a foreign press, move, cancellation and release, and requires only the owner’s stream and commit. TypeScript transpilation of the changed component and test passed without diagnostics, and an independent lodash event-sequence oracle matched the fixture. The oracle checks the fixture contract, not the mounted implementation.

The existing mounted suite was missing from the renderer Vitest include list; it is now declared there. The repository test-file runner passed all three mounted jsdom tests, including the competing-pointer regression, in run `20261212T085247514Z-60103-ob4cj0` (snapshot `e22312abc3b8`, used files unchanged). The focused repository typecheck did not finish in over 70 seconds and was canceled. Actual browser pointer capture and integrated Layout gesture remain unverified.

## Browser lifecycle review

The available renderer Chromium examples examined either load static jsdom markup into a page or use a hand-built DOM; they do not mount this React overlay in Chromium. They cannot establish this component’s native capture behavior without a browser module-serving harness. No large build was started.

A capture request is made on the pressed SVG child, and move/up/cancel/lost-capture events bubble to the SVG while it remains mounted. A normal release ends the gesture before implicit capture loss, so the subsequent loss has no gesture to abort; a matching loss while active aborts the streamed gesture. Another pointer’s loss is ignored. The component remains mounted when visibility becomes false, however, while its SVG is removed: its effect cleanup does not run then, and capture loss after target disconnection may be retargeted away from the removed SVG. A live gesture could therefore remain open if the utility or metadata changes mid-drag. The visibility transition now calls the same captureLost cancellation when an active gesture exists; the first of visibility loss and capture loss clears the owner, so the second is a no-op.

Touch pointerdown has button zero, so the owner gate admits it. The overlay and host inspected do not themselves declare touch-action; whether an ancestor applies a suitable policy is unverified. A browser can cancel a touch stream when it takes over a pan gesture, so touch dragging requires a real browser check of the computed touch-action and cancellation behavior.

## Visibility regression

The mounted jsdom test reproduced the missing abort before the change (one failure, four passes). After the change, all five tests passed in repository run `20261212T085609365Z-62471-d65vrl`, snapshot `cf126f0f88c8`, with all 410 used files unchanged. The neutral fixture covers both orderings of visibility loss and capture loss, followed by pointer release, requiring exactly one abort and no commit. A separate lodash event-order oracle agreed with the fixture; it does not exercise browser capture. Browser capture, touch behavior and full typecheck remain unverified.

## Chromium proof

The retained ticket-local `gumball-chromium-proof.mjs` serves the actual React gumball module with Vite on an ephemeral 127.0.0.1 port, mounts it with the existing neutral corpus, and launches via the existing Playwright Chromium helper. The pinned Playwright browser was absent, so the helper used installed Google Chrome 158.0.8127.108 via an explicit executable path. The repo-managed run `20261212T090033574Z-65650-lsxwzm` passed: native mouse capture delivered a drag outside the selected body and its release committed; a second captured drag hidden mid-stream emitted exactly one captureLost abort and no commit. Chromium observed gotpointercapture and lostpointercapture. The temporary server and browser closed and the Vite cache was removed.

This verifies the real overlay with native mouse capture, not the full Layout application, touch capture, or a full typecheck. The earlier unverified-browser statements above predate this proof.

## Chromium Touch Drag

In a scrollable page the mounted gumball lost capture when Chrome began scrolling. The native touch sequence streamed two updates, then received pointercancel, aborted, and scrolled 95 pixels (20261212T090922779Z-77526-m7dcx1). The SVG now reserves touch gestures that start on its interactive geometry. The overlay still excludes its background from hit testing.

The same Chromium probe passed using the neutral `gumball-touch-proof.json` trace (20261212T091102774Z-80166-ih6m75). An emulated touch drag captured the pointer and committed without scrolling. A drag begun outside the gumball scrolled the page without dispatching a gumball action. The existing native mouse capture, release and visibility-abort checks passed in the same run. All five mounted overlay tests also passed on the updated source (20261212T091018190Z-79552-1lomg0).

The local Chrome proof exercises the actual shared overlay through a small Vite page. The full signed Layout application, physical touch hardware and the complete typecheck remain pending.
