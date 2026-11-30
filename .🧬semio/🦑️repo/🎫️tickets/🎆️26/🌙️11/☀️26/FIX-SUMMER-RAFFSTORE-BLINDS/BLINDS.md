# Summer Strategy Uses Shared Raffstore Glyph

## What those elements were

Near each window in `Beat1_LastZuerstSenken`, `_blinds` placed the staffage cast
`cooling-summer-strategy-blind`. In the overview house that read as brown boxes
with stray lines — not the Raffstore from the shading scenes.

## Fix

1. `raffstore_glyph` accepts optional `depth` (scales lamella projection for small
   house windows).
2. `_blinds` drops one `raffstore_glyph` per window on the outer leaf
   (`win["outer"]`), with depth capped for overview scale.

## Files

- `🏗️authoring/🎨️visuals/🐍️.py` — `depth=` on `raffstore_glyph`
- `❄️cooling/🎬️clip/🌤️summer-strategy/🐍️.py` — `_blinds`
- matching tests / cases
