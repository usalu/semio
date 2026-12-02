# 🧑‍🎨️ Styles Roll-Out: Modeller Brief

Dev request: "Start to model it for the complete library. Handcraft it for every asset for every scale."

Each staffage asset in the live catalog gets one handcrafted rendition per style (goofy, aquarell, manga, futuristic, retro).
Author 3D volumes at **1:50, 1:100, 1:200 and 1:500** and 2D representations at each scale where the realistic asset has a drawing.
The [rollout status](📋️rollout-status.md) records the current catalog and scale totals.

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T1` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO`
(the approval-set ticket; canon and tools), `T2` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES` (this ticket).

## Canon (read before your first chunk)

- `T1/🎨️style-guide.md`, `T1/📐️style-contract.md`, `T1/📐️style-volumes-contract.md`, `T1/🧑‍🎨️modelling-brief.md` (2D rules),
  `T1/🧑‍🎨️volume-modelling-brief.md` (3D rules), `T1/📋️approval-set.md`.
- Your style's six approved renditions `S/🗂️catalog/<cat>/<slug>/🎭️styles/<style>/🔣️.json` for standing-adult, apple-tree, domestic-cat,
  cafe-chair, city-car, street-lamp, and `T1/🧾️<style>-modelling-report.md`, `T1/🧾️<style>-volumes-report.md`. These are the style bible:
  every new asset must look as if the same hand drew it (same proportion rule, same palette, same paint, same line, same 3D look).
- `T2/🎚️<style>-scale-rules.md`: the per-scale generalisation rule of your style (written by the worker of chunk `00-approval`; if it does not exist
  yet when you need it, author 1:50 first; if it is still missing, write it yourself from the approval work and the realistic generalisation).
- `T2/🧾️tools-ready.md`: tool commands for every scale (written by the engine agent). Until it exists use the T1 tools at 1:50
  (`T1/🧾️styled-preview-ready.md`, `T1/🧰️check-styles-all.ts`, `T1/🧰️check-volumes.ts`).

## Work loop

1. `repo tools exec --light python -- T2/🧰️queue.py claim <style> <worker-name> [chunk]` prints your chunk (`id`, `scales`, `assets`) or `EMPTY`.
2. For each asset of the chunk and each scale of the chunk write `representations[<scale>]` and `volumes[<scale>]` of
   `S/🗂️catalog/<cat>/<slug>/🎭️styles/<style>/🔣️.json` (create the file for new assets, `$schema`/`version`/`rendition` like the approved ones;
   chunk `00-approval` only adds 100/200/500 to the existing files and must not change their 1:50).
3. Validate, preview, look at the PNGs yourself (Read tool), iterate until it is beautiful and unmistakably your style.
4. Write `T2/🧾️<style>/<chunk-id>.md` (per asset: what you built, 2D shape count and 3D solid count per scale, envelope, silhouette deviation,
   open issues), then `repo tools exec --light python -- T2/🧰️queue.py done <style> <chunk-id>`.
5. Tell the coordinator which chunk passed, then continue with your next assignment. Reuse your style's
   shared tools (`T2/🧰️<style>/…`, e.g. author/eval/look scripts of earlier workers) to save context, but never a geometry template.

If you have to stop in the middle of a chunk, write what is done into the chunk report and run `queue.py release <style> <chunk-id>` only if
nothing of the chunk was written; otherwise leave it claimed and say so in your summary.

## Rules

1. **Handcrafted, never converted.** Every shape and every solid is authored for this asset in this style, by hand, as literal numbers (directly
   in JSON or in a per-asset ticket script `T2/🧰️<style>/<slug>.py`). Never a generic converter, never copying the realistic geometry or another
   style's, never extruding the 2D mechanically, never a shared template stamped over many assets. Assets that are variants (e.g. two people)
   may share your style's proportion rule but each is drawn as its own figure.
2. **One figure.** The 3D body's side/front/top silhouettes match the 2D elevation/front/plan of the same scale (≤ 5 % deviation).
3. **Every scale.** 1:50 is as rich as the approved renditions. 1:100, 1:200, 1:500 follow `🎚️<style>-scale-rules.md`: fewer, larger shapes and
   solids, the same character (a goofy figure at 1:500 is still unmistakably goofy). Use the realistic asset's own `representations[<scale>]`
   (`validRange`, parts kept/dropped) and `volumes[<scale>].body` as the guide for what survives at that scale. `validRange` equals the asset's.
4. **Rig.** Bind every shape and solid to the asset's bones (weights over joints), so every pose and clip animates it; check one pose and one clip.
5. **Envelope** within the style's `envelope.tolerance` per axis against the realistic body at the same scale, at rest.
6. **Palette** from your style registry only; `material` from the asset's materials; decisions `{en,de}` at every scale.
7. **Valid.** Schema, `validateRendition`, every kernel volume validator, watertight, ground contacts on y = 0.
8. **Never touch** the realistic asset files, the style registries, the manifest or another style's renditions. Report needed registry changes
   in your chunk report (the coordinator applies them).

## Machine

Run previews and checks under a capacity grant (`repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- …`).
Never use `repo exec` or `repo dashboard`, never a git command that modifies anything. Generated output only in `T2/🗑️generated/<style>/`;
delete your own generated files of a chunk when its report is written. Other workers of your style and of other styles run at the same time on
other chunks: never edit files of an asset you did not claim. If the disk runs low, delete your own generated output first.

## Lessons from finished chunks (all styles)

- **Paint order in poses:** the depiction reorders shapes per pose (`depthOrder`) from their rest depth. Rank every 2D shape by its own nearest
  point (true `z`), make shadow planes as deep as their body, draw strokes on a surface as thin bodies, avoid manual top `z` (a raised hand would
  vanish behind a face flat, forearms behind a coat).
- **Registry:** every style registry already has pens for 50/100/200/500 (and per-scale 3D outline for goofy and manga); validate with the real
  registry, never an in-memory patch.
- **Same-colour neighbours:** touching parts of one swatch do not separate in unlit 3D; vary swatch or add a shadow plane.
- **Joints at coarse scales:** keep a limb bound to its own bones at every scale so every pose and clip still animates it.
