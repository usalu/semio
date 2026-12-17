# 🧑‍🎨️ Finish the Scale Matrix: Modeller Brief

Dev request: "Finish staffage end to end. Don't add any new assets but finish the matrix for all missing styles, missing lods."

The catalog has 390 assets × 6 styles × 4 scales. Every 3D volume exists at every scale. **84 realistic 2D drawings are still `unavailable`**
(77 assets at 1:500, 7 of them also at 1:200, all `cause: below-printable-feature`), so their 420 styled drawings are missing too. Your job
is to close these cells: a handcrafted realistic drawing and a handcrafted drawing in each of the five styles for every listed asset × scale.
The list is `🗂️batches.json` in this folder; you get one batch.

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T` = this ticket `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END`,
`T1` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO` (style canon),
`T2` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES` (roll-out tools and per-style scale rules).
Repo root: `/Users/ueli/Documents/semio` (run every command from there).

## Read first

- `S/README.md` sections Styles, Front and plan views, Volume (skim the rest).
- `T2/🧑‍🎨️rollout-brief.md` (rules 1–8 and the lessons apply unchanged), `T2/🧾️tools-ready.md` (commands), `T2/🎚️<style>-scale-rules.md` for all five styles.
- `T1/🧑‍🎨️modelling-brief.md` (2D rules).

## Per asset and per missing scale k (200 and/or 500)

1. **Realistic drawing** in `S/🗂️catalog/<cat>/<slug>/🔣️.json`: replace the `asset.representations["k"]` object that has `status: "unavailable"` with
   an authored one: `status: "authored"`, `denominator`, `validRange` (`200` → `{150, 350}`; `500` → `{350, 1000}`; keep the ranges of the
   neighbouring scales contiguous with yours), `pens` (copy the convention of a comparable authored asset at that scale in the same category),
   `hatches`, `geometry` `{elevation, front, plan}`, `decisions` `{essence, proportions, simplified, omitted}` each `{en, de}`.
   - It is a **generalisation**: fewer, larger, merged filled shapes that keep what reads at that scale (the overall silhouette, the one or two
     defining features), exactly as real architectural staffage at 1:500 is drawn. A small appliance at 1:500 is one or two clean filled shapes per
     view with its characteristic outline, not an anonymous speck. Use `asset.representations` of the next finer scale and `asset.volumes["k"].body`
     as the guide: the three views must match the silhouettes of that 3D body (≤ 5 %) — the silhouette guard compares them.
   - It must pass print suitability (`office-laser`: features, gaps, strokes ≥ the profile minimums) and every asset validator.
   - Bind every shape to bones (weights over joints where the next finer scale does), so poses and clips animate it.
   - Edit the file **surgically**: replace only the text of that one `"k": {...}` object (the files have a hand-kept mixed formatting; never
     re-serialise the whole file). Re-read the file right before writing.
2. **Five styled drawings**: add `rendition.representations["k"]` to `S/🗂️catalog/<cat>/<slug>/🎭️styles/<style>/🔣️.json` for goofy, aquarell,
   manga, futuristic, retro, following that style's scale rules and that rendition's own drawing at the next finer scale (same hand, same palette),
   `validRange` equal to the realistic one, matching the styled `volumes["k"]` body that already exists (do not change the volumes unless the
   validator demands it). Again surgical text insertion.
3. **Do not touch** the manifest `S/🗂️catalog/🔣️.json` (the coordinator flips the `representations` entries), the style registries, other assets.
4. Handcrafted, never converted: literal numbers authored for this asset, directly in JSON or via a per-asset script `T/🧰️<slug>.py`. No generic
   converter, no projection of the 3D body, no template stamped over assets.

## Check (iterate until clean)

```
repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --asset <slug> --no-progress
repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- T2/🧰️check-styles-all.ts --asset <slug> --scale <k>
repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- T2/🧰️styled-model-preview.ts --asset <slug> --style <style> --scale <k> --out T/🗑️generated/<batch>
```

The machine is memory-bound and shared by 11 modellers: the capacity gate may queue a command for minutes; that is normal, keep authoring the
next asset meanwhile (run checks in the background). Look at the silhouette PNGs of the preview yourself (Read tool) for at least the realistic
and one style per asset. `--asset` checks also run physics at every scale; if a check is slow, `--no-physics` is fine while iterating, but
the final run of each asset is without it.

## Report

Write `T/🧾️<batch>.md`: per asset and scale the shape counts per view (realistic and per style), suitability result, silhouette deviation,
validator result, open issues. Delete your `T/🗑️generated/<batch>` when done. Never run git commands that modify anything, never `repo dashboard`.
