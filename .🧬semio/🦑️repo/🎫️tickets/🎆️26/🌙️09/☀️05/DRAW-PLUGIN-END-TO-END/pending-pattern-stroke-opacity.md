# Patterned stroke opacity while its tile loads

The Canvas2D host intentionally paints a stroke-color fallback while a patterned stroke tile is unavailable. The fallback previously ignored the pattern paint opacity. A zero-opacity patterned stroke could therefore flash visibly, and a quarter-opacity stroke could appear four times too opaque until the image decoded.

The host still paints its established fallback, but multiplies the fallback alpha by the authored pattern opacity. The loaded pattern and other stroke paints retain their existing paths. A shared neutral fixture covers zero, quarter and full paint opacity with independent layer and stroke-color alpha.

A Chrome oracle bundled the actual current `drawSceneNode`, drew the same stroke with its image cache empty and then with a decoded tile, and compared both to a native Canvas2D reference stroke. Before the fix, zero-opacity pending pixels were `[255,0,0,102]` while loaded and reference were `[0,0,0,0]`; quarter-opacity pending alpha was 102 instead of 26 (`20270101T142919770Z-28175-zpa9sl`). After the fix all three pending and loaded pixels matched the reference (`20270101T142950797Z-39751-0yml92`). The renderer unit fixture was red first (`20270101T142820861Z-6715-ygvxgn`) and its full 22-test Vitest suite passed afterward (`20270101T142941491Z-36016-yb10br`). Scoped `repo limits` reported zero findings. No signed editor journey or native GPU test is claimed.

The oracle input bundle was created with `repo tools exec --light bun -- build` from the production `Canvas2dHost/🎨️paint/🟦️.ts`, target `browser`, then deleted as generated output. `pending-pattern-opacity-oracle.mjs` and the fixture remain for reproduction.
