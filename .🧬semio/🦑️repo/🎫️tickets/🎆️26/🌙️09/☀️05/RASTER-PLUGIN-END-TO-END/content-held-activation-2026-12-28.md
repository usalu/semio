# Held content gesture activation

In the mounted shape tool, Enter or Space during a held pointer drag dispatched a default shape immediately; pointer release then dispatched a second shape. Baseline run `20261228T145922942Z-84873-09r8jo` reproduced both unexpected dispatches. Text placement shared the same path.

`🖌️Paint2dHost/✍️editing/🔤️content/🟦️.tsx` now keeps activation and arrow keys within the current pointer gesture, while Escape cancels it, until release. Other shortcuts continue to propagate and ordinary keyboard drawing remains available without a held pointer. Mounted JSDOM witness: 6/6 pass, including text placement and cancellation (`20261228T150019170Z-87595-2il3sr`). Existing content geometry tests: 4/4 pass (`20261228T150034973Z-88319-4l6srm`). The language-neutral `🔤️content/🧪️tests/🖱️pointer-ownership/🔣️.json` supplies coordinates and `gl-matrix` independently checks the geometry. The test is alongside it as `🟦️.tsx`; the ticket-local config is `content-pointer.vitest.config.ts`. No browser or frozen B/Pages work was performed.

The private bundle mirror includes the two matching internal UI activation helpers that its earlier snapshot lacked. All six mounted regressions passed in `20261228T150359988Z-98091-bcxqpx`.
