# Content placement pointer ownership

A second pointer press could replace an active shape or text placement; unrelated pointer cancellation or capture loss could discard it. The original pointer release then dispatched nothing. Mounted red run `20261228T164606908Z-19778-zsmzbc` reproduced all six cases.

The content overlay now preserves the first pointer and limits cancellation or capture loss to its owner. Owner cancellation still discards placement, and late capture loss after release does not duplicate it. The existing neutral coordinate fixture and gl-matrix oracle validate the shape placement. The focused JSDOM suite passed 14/14 in `20261228T164628311Z-20451-4n5rsr` using `content-pointer.vitest.config.ts`. Frozen B and Pages were untouched.

Production: `✍️editing/🔤️content/🟦️.tsx`; test: `✍️editing/🔤️content/🧪️tests/🖱️pointer-ownership/🟦️.tsx`.

The isolated successor mirror passed all 14 mounted content-placement cases (`20261228T164725283Z-22407-p9urgt`).
