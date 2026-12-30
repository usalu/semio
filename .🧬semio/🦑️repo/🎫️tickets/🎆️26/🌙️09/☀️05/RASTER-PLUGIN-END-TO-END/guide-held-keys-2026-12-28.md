# Guide pointer and keyboard ownership

During a held guide drag, Delete or an arrow dispatched a guide edit before pointer release; release could then act on the old positional index after deletion. Enter during a ruler drag similarly dispatched an extra guide. Mounted red run `20261228T161514853Z-70729-g8qfhy` observed all three premature commands.

`🖌️Paint2dHost/📏️view-aids/🟦️.tsx` now keeps editing keys within an active pointer gesture and lets Escape cancel it. Keyboard guide operations still work while idle. The neutral coordinate fixture and independent gl-matrix oracle back five mounted JSDOM cases (`20261228T161600533Z-71774-euqp4u`, 5/5); existing view-aids tests pass 3/3 (`20261228T161609739Z-72011-lnv3mo`). No browser was run.

Fixture/test: `📏️view-aids/🧪️tests/📏️held-keys/{🔣️.json,🟦️.tsx}`. Config: `guide-held-keys.vitest.config.ts`. Frozen B was not modified; parent owns actual B replay.

The isolated successor mounted rerun passed all 5 guide and ruler keyboard cases (`20261228T161702783Z-73402-d9c14x`).
