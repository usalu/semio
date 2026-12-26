# 👻️ A layer missing on screen after a reload (raster-colour, 2026-12-24)

## Not reproduced
On 127.0.0.1:6187: a 700 × 700 noise PNG layer plus an empty paint layer (the brush stroke did not take), two reloads. Both layers appeared together. Document load after reload took long (progress bar for tens of seconds, no layers during it).

## One gap found by reading, patched
`useSceneImages` asks for a referenced image once and re-asks only when the answer or the scene changes (`⚛️receive/🟦️.ts`): while a request is issued it arms no timer. A lost request therefore leaves that layer blank until the next change or reload. `image-request-retry-on-l2n.patch` (sha256 starts `27a81f2e`) asks anew after 5 s without any answer; law in the paint host's `image-content` test. Dry run clean; the two `.ts` files parse; **not type-checked, test not run**. Whether this is what raster-site saw is unproven.

## Seen on the way (not fixed)
1. Trap: an action refused for bad input (`setActiveExample` without `example_id`, from the Actions menu), then an image dropped on the canvas → `original-turn.semantic InvariantViolated: typed producer changed its original action storage or factory`, plugin dies. Seen once; a drop after a fresh load did not trap.
2. Actions › Set Active Example dispatches without its argument and only shows "The action's input is not valid."
3. Importing the 700 × 700 noise PNG took about 40 s.
