# Navigator held recenter ownership

Raster Navigator captures its linked Composite at pointer-down. Before this change, if that link changed while the pointer was held, Enter immediately recentered the new Composite and pointer-up then recentered the original one. The mounted red run `20261228T152528513Z-71542-8e3wb9` reproduced the unintended first command. Keyboard camera movement during the same gesture could also change the world point used on release.

`🖌️Paint2dHost/🟦️.tsx` now keeps Enter and camera movement keys within the active pointer recenter gesture. After release, Enter again targets the current link. Composing keystrokes are left to their owner. The existing language-neutral Navigator fixture and independent Three.js inverse matrix verify the exact original target and point. Focused mounted tests pass 2/2 (`20261228T152605600Z-72385-6foreh`); 13 relevant new and existing Navigator cases pass (`20261228T152623079Z-72745-b7hvu6`, 21 unrelated cases skipped). JSDOM was used, not a browser.

Test: `🖌️Paint2dHost/🧪️tests/🧭️navigator-held-key/🟦️.tsx`; ticket-local config `navigator-held-key.vitest.config.ts`. Frozen B and Pages were untouched.

The private successor source also passed 8 selected mounted cases, including both new witnesses, in `20261228T152746865Z-74411-8boluk`.
