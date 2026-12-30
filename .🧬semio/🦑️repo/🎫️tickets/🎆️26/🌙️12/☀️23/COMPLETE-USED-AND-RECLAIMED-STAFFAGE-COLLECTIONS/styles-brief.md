# Styles Brief: Used and Reclaimed Completion

You handcraft ONE style for a handful of new used/reclaimed assets: at 1:50, 1:100, 1:200 and 1:500, each with a 2D drawing (elevation, front, plan) and a 3D body, on the rig of the published realistic asset. The dev's order: "Handcraft every style, every lod."

## Paths

`R`, `S`, `K` as in `K/brief.md` (`K` = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS`),
`T1` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO` (canon),
`T2` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES` (roll-out rules and tools). Run commands from `R`.

## Read

1. `T2/🧑‍🎨️rollout-brief.md`: rules 1 to 8 and the lessons are binding (its queue and chunk reports are not used here).
2. `T1/🎨️style-guide.md`, `T1/📐️style-contract.md`, `T1/📐️style-volumes-contract.md`, `T2/🎚️<style>-scale-rules.md`, the registry `S/🗂️catalog/🎭️styles/<style>/🔣️.json`.
3. Two published used siblings in your style from the same collection as your assets, with their scripts `T2/🧰️<style>/<slug>.py` and your style's shared library there (`board.py` or similar). Your assets must look drawn by the same hand.
4. Per asset: `K/reports/<slug>.md` (section "For the style modellers"), its rig, and its realistic drawings and body per scale.

## Work

- Per asset one script `K/🧰️<style>/<slug>.py` with literal, hand-chosen numbers for this asset in this style; it writes `S/🗂️catalog/<folder>/<slug>/🎭️styles/<style>/🔣️.json`. You may import your style's shared drawing library. Never convert, project, copy or filter the realistic geometry, another style or a finer scale; each scale is drawn for itself.
- The style must be unmistakable and the object recognisable: exaggerate what gives it its character, keep the traces of use as motifs of the style (a dent, a patched slat, a rust bloom as wash or halftone).
- Hollow things are hollow in 3D: trays, tubs, gutters, crates, bells, ducts and open cabinets have a rim, an inside and a floor at 1:50, 1:100 and 1:200 (a shell, a loft with an inner skin or separate walls), never a lid with a dark patch. Round things look round.
- `validRange` equals the asset's at every scale. All four scales have both `representations` and `volumes`.

## Tools (every one through the slot limiter)

```
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
python3 "$K/slot.py" $BUN "$T2/🧰️check-styles-all.ts" --style <style> --asset <slug>
python3 "$K/slot.py" $BUN "$T2/🧰️check-volumes.ts" --style <style> --asset <slug>
python3 "$K/slot.py" $BUN "$T2/🧰️styled-model-preview.ts" --asset <slug> --style <style> --scale <N> --out "$K/🗑️generated/<style>" [--pose ID | --clip ID --t S]
```

The preview prints the validators, the envelope and the silhouette deviations (limit 5 % per view). Look at the contact sheet of every scale with the Read tool, plus one pose and one clip at 1:50. Iterate until beautiful.

## Done per asset

Both checks report no problem for your style (a `manifest-styles-mismatch` disappears after `python3 "$K/slot.py" $BUN "$K/publish.ts" <slug>`, which registers the style; run it when your file is final). Append to `K/reports/styles-<style>.md` one short section per asset: shapes per view and solids per scale, worst silhouette deviation, what remains imperfect. Append with a single write; other modellers of your style append too. Delete your previews when the asset is done.

Rules as in `K/brief.md`: no git writes, no shared code, no realistic files, no registries, no other style's files, no subagents, no background jobs, never stop halfway. If an assigned asset is not published yet, do the others first, then wait for it with a sleep loop of at most 20 minutes, then report it as open. Final message: at most six lines.
