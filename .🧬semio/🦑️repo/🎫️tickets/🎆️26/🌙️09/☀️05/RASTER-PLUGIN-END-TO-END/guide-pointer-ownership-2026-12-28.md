# Guide pointer ownership

The view-aid guide gesture previously accepted a second press as a replacement, treated any pointer cancellation as its own, and did not retire on lost pointer capture. The mounted red cases showed dropped valid releases and a late move after capture loss (`20261228T163805901Z-4742-6xnh1s`).

`🖌️Paint2dHost/📏️view-aids/🟦️.tsx` now admits only one held pointer and cancels only when that pointer is cancelled or loses capture. A late capture-loss notification after release does not duplicate or undo the command. The existing language-neutral coordinate fixture and React Testing Library mounted witness cover foreign press/cancel/loss, owner loss, normal release and earlier keyboard/retirement cases: 15/15 pass (`20261228T163845487Z-5745-vy9015`). Tests use JSDOM, not a browser.

Test: `📏️view-aids/🧪️tests/📏️held-keys/🟦️.tsx`; ticket config `guide-held-keys.vitest.config.ts`. Frozen B and Pages were untouched.

The isolated successor mirror passed all 15 mounted cases (`20261228T163942314Z-7236-olh47z`).
