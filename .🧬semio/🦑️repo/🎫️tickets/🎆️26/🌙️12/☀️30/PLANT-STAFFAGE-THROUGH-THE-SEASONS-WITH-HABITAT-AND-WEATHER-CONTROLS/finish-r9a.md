# 🍁️ Finisher r9a: field maple, red oak, Japanese maple, sycamore, Norway maple, beech

(work in progress; the final state is written when the last plant has passed its gates)

## How it is done

The method of r8 (`finish-r8.md`), with four additions in `scripts/r9a/`:

- `palm.ts`: true leaf outlines of the six species, every rim seen from the heart of the leaf.
- `layered.ts`: crowns in layers (beech, Japanese maple): main shoots by the rule of `r8/wood.ts`, side shoots in one lying plane, flat sprays of leaves in two ranks.
- `year.ts`: five groups of single tufts that walk one path of colours; neighbouring groups have three greens in summer, so that a leaf stands off from the next one and the crown has depth.
- `red-oak-limbs.ts`: the bowed limbs of the red oak, used by asset and season.

`scripts/r8/leaf.ts` has one optional field more (`stepRad`), `r8/crown.ts` exports two helpers; nothing changes for the plants of r8.

## Generators

`scripts/r8/go.sh <plant> ABCS check <generators…>`; `scripts/r9a/queue.sh` works through a list of such lines.

| Plant | Generators |
|---|---|
| field-maple | r9a/field-maple-asset.ts m02/field-maple.ts |
| norway-maple | r9a/norway-maple-asset.ts m02/norway-maple.ts |
| sycamore-maple | r9a/sycamore-maple-asset.ts m02/sycamore-maple.ts |
| japanese-maple | r9a/japanese-maple-asset.ts m02/japanese-maple.ts |
| red-oak | r9a/red-oak-asset.ts m01/red-oak.ts |
| european-beech | r9a/european-beech-asset.ts m01/european-beech.ts |
