# 🧑‍🎨️ Styled 3D Volumes: Modelling Brief

One Fable modeller per style handcrafts the 3D body volumes of the six approval assets for its style, at 1:50.

Assets: `👤️humans/standing-adult`, `🌳️vegetation/apple-tree`, `🐕️animals/domestic-cat`, `🛋️furniture/cafe-chair`, `🚜️vehicles/city-car`,
`🪑️objects/street-lamp`. Files: `S/🗂️catalog/<category>/<slug>/🎭️styles/<style>/🔣️.json` (S = `🎓️teaching/🏛️architecture/🧍️staffage`).

## What to write

In each of your six rendition files, add `rendition.volumes["50"]`:

```json
{ "status": "authored", "denominator": 50,
  "body": [ { "id": "…", "kind": "box|ellipsoid|capsule|revolve|extrude|loft", "bone": "<asset bone>", "material": "<asset material id>",
              "role": "body|detail|texture|glazing|ground", "tone": 0.5, "swatch": "<style swatch>", "transform": {…}, … } ],
  "decisions": { "essence": {"en","de"}, "proportions": {"en","de"}, "simplified": {"en","de"}, "omitted": {"en","de"} } }
```

The solid kinds and fields are exactly `VolumeSolid` of `S/🧬️schema/🔣️.json` (study the asset's own `volumes["50"].body` as the reference for
frames: coordinates in metres in the rest frame of `bone`, u along the bone, v its normal in the sagittal plane, w lateral, left +). Add only `swatch`.

## Rules

1. **Handcrafted, never converted.** Model every solid by hand for the style; do not copy the realistic solids and do not extrude the 2D shapes
   mechanically. Write the solids directly as JSON or with a small ticket script of literal numbers (`T/🧰️<style>-volumes-*.py`), never a generic converter.
2. **Same figure as your 2D rendition.** The side/front/top silhouettes must match your style's 2D `elevation`/`front`/`plan` of the same asset
   (proportions, exaggerations, parts, swatches): the 3D model is the 2D drawing's body. Fix whichever is wrong if they disagree.
3. **Essence in 3D** (from `🎨️style-guide.md`):
   - goofy: rounded, bulbous, capsules/ellipsoids, 1:3 heads, hose limbs, mitten hands, no sharp edges.
   - aquarell: soft, loose, slightly irregular organic forms, foliage as soft clustered blobs, simplified.
   - manga: crisp, clean, sharp planes, spiky hair mass, large eyes as inset solids, hard folds.
   - futuristic: hard-surface, 45° chamfered plates (extrude with chamfered profiles), panel seams as thin gaps, emissive accent strips
     (swatches marked emissive), wheels as rings, visor.
   - retro: atomic-age geometry, tapered legs (tapered extrudes), boomerang/kidney profiles, triangular torso, lollipop crown, fins.
4. **Rig.** Bind every solid to a bone of the asset's rig (use `weights` where a solid spans a joint), so every pose and clip animates it. Check a
   pose and one clip in the preview: nothing detaches, nothing explodes.
5. **Envelope** within the style's `envelope.tolerance` per axis against the realistic body at rest.
6. **Palette**: every `swatch` from your style registry `S/🗂️catalog/🎭️styles/<style>/🔣️.json`; `material` an id of the asset's `materials`.
7. **Watertight, valid**: every kernel volume validator passes; parts overlap rather than float; ground contacts touch y = 0.
8. **Detail level for 1:50**: as rich as the 2D rendition, not more; typical 20–60 solids per asset.

## Preview

`T/🧰️styled-model-preview.ts` (built by the engine agent; command in `T/🧾️styled-preview-ready.md` once ready): axonometric PNGs from 4 angles,
orthographic silhouettes overlaid on your 2D drawings, validation, envelope. Look at the PNGs yourself (Read tool) after each round and iterate
until it is beautiful and unmistakably your style. If the tool is not ready yet, start authoring from the data and check again later; never wait idle.

## Report

`T/🧾️<style>-volumes-report.md`: per asset what you built, solid count, envelope deviation, preview paths, open issues.
