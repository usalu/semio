# Transform pointer ownership

While a layer Move drag was held, a second pointer press replaced the gesture, and a cancellation or capture-loss event from a different pointer discarded it. The original pointer’s release silently sent no move; the mounted red run `20261228T164050030Z-9221-c6tjrq` reproduced all three paths.

`✍️editing/🔄️transform/🟦️.tsx` now keeps the first pointer as owner and only its cancellation or lost capture aborts the gesture. Owner cancellation restores the preview; a late capture-loss after release does not change the committed move. The neutral fixture and independent gl-matrix delta oracle exercise the mounted Move tool. New and existing crop/late-refusal cases pass 13/13 (`20261228T164156603Z-10993-9n8vn2`). Tests use JSDOM, not a browser.

Test and fixture: `🔄️transform/🧪️tests/🖱️pointer-owner/{🔣️.json,🟦️.tsx}`; config `transform-pointer-owner.vitest.config.ts`. Frozen B and Pages were untouched.

The isolated successor mirror passed 13 pointer, crop and late-refusal cases (`20261228T164336232Z-15007-zta4w7`). The mirror preserved the separate preview image owner and timeout cleanup.
