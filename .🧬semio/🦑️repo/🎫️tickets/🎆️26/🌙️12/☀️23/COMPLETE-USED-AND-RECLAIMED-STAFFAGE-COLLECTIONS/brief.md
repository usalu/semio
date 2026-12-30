# Realistic Author Brief: Used and Reclaimed Completion

You author ONE new staffage asset from nothing to published: the realistic model (rig, poses, clips, 2D at four scales, 3D at four scales, thermal, structure). Its row is in `K/assign.md` (`grep '| <slug> |' K/assign.md`). Other modellers draw the five styles afterwards on your rig. The dev's order: "Complete the staffage with more used/reclaimed assets. Handcraft every style, every lod."

## Paths

- `R` = `/Users/ueli/Documents/semio` (rules: `R/CLAUDE.md`), `S` = `R/🎓️teaching/🏛️architecture/🧍️staffage`.
- `K` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS` (this ticket).
- `T` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE` (tools; never edit).
- `W` = `R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/<wave>`: the wave of your collection. `reclaimed-components` → `RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION`, `used-household-objects` → `USED-HOUSEHOLD-OBJECTS-STAFFAGE-COLLECTION`, `used-park-objects` → `USED-PARK-OBJECTS-STAFFAGE-COLLECTION`, `used-instruments` → `USED-MUSICAL-INSTRUMENTS-STAFFAGE-COLLECTION`, `used-hvac-components` → `USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION`.

## Read, in this order

1. `W/brief.md` completely: it is binding for content (what "used" means here, poses, clips, thermal, structure, provenance, tags, quality bar), except where this file differs.
2. `T/r3-tools.md` sections 1, 2, 3a; `T/validator.md` items 1 to 19 (`grep -n '^## \|^[0-9]*\. ' T/validator.md`, then read those parts only); the volume rules and rulings in `T/design.md`.
3. In `S/README.md` the sections Conventions, Power, Front and plan views ("Solid placements"), Volume, 3D models (find them with grep). `S/🧬️schema/🟦️.ts` for the types as you need them.
4. One finished asset of your wave closest to your subject: its generator `W/assets/<sibling>/author-*.py` shows the whole document being built, its report `W/reports/<sibling>.md` the pitfalls. Read the generator in pieces. You may take its helper functions (frames, shape and solid constructors, JSON writer) into your own script; never its geometry.

Never dump a whole asset JSON into your context.

## Differences from W/brief.md

- Your files: `K/assets/<slug>/` (candidate `🔣️.json`, one authoritative `author-<slug>.py`, `distinction.json`) and `K/reports/<slug>.md`. Requests go to `K/requests.md`.
- **All four scales are authored in 2D and in 3D. `unavailable` is not allowed at any scale.** A small object at 1:500 is one or a few clean, filled, slightly widened shapes per view that keep its characteristic outline, with a 3D body that matches it (≥ 95 % silhouette overlap) and passes print suitability (`office-laser`). State the widening in `decisions`.
- Each scale is its own model, drawn by hand for its smallest feature; never the finer list with entries deleted, never one scale function that scales or filters another.
- **Changed schema since the old generators:** `tags` are objects `{ "id": slug, "title": { "en", "de" } }`. Take the title of every existing id from `K/tags.json`; a new id gets a new handwritten title in both languages. If the validator reports another difference to an old generator, the live schema and the published catalog file of the sibling are right.
- People are never part of the asset; hands, riders and sitters are loads at anchors, as the siblings do it.
- Every trace of use that a title, summary or note names is drawn at 1:50: marks that change the form (dents, bends, missing or replaced parts, tape, cut ends) in 3D and 2D, thin surface marks (rust, lime, scratches, label ghosts, paint chips) at least in 2D. This is no reason to reopen an accepted asset; profiles at 1:50 have their true section.
- 2D: a view may take its outlines from the same hand-chosen numbers as the solids of its scale, but every one of the three views gets its own inner line work, hatching and line hierarchy by hand; a bare projection is not a drawing.
- No material `colour`: the realistic style is monochrome in the whole catalogue; difference reads through `tone` and `hatch`.
- Sources: never claim to have consulted, measured or looked up something you did not open. Standards and handbooks you cite from general knowledge are fine as references, but `provenance.notes` says so in both languages in one sentence: "Standards and literature are cited from general knowledge; the documents were not opened for this model." / "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."
- No brand names, logos or real type-plate text.

## Tools

The Mac has 16 GB and many modellers work at once. Run EVERY tool through the slot limiter, one at a time, in the foreground:

```
cd "$T"; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); C="$K/assets/<slug>/🔣️.json"
python3 "$K/slot.py" $BUN r3-validate.ts --file "$C" --no-print          # inner loop, 1 s
python3 "$K/slot.py" $BUN r3-validate.ts --file "$C" --scale N --rules silhouette,connected --no-print
python3 "$K/slot.py" $BUN r3-validate.ts --file "$C" --volumes           # full proof
python3 "$K/slot.py" $BUN r3-sheet.ts --file "$C" --scale N [--list body|thermal|structure] [--pose ID] [--clip ID --t S]
python3 "$K/slot.py" $BUN r3-2d.ts --file "$C" --scale N [--pose ID]
python3 "$K/slot.py" $BUN "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C"     # whole product pipeline, must print ✓
python3 "$K/slot.py" $BUN "$K/publish.ts" <slug>                         # the only way into catalog and manifest
```

The sheets land in `T/🗑️generated/r3-sheet/file/<slug>.*.png` and `T/🗑️generated/r3-2d/file/<slug>.*.png`. Look at them with the Read tool: body and 2D at all four scales, thermal and structure at 1:50, every pose at 1:50, one instant of every clip. If it does not look like something a professional modeller would sign, fix it. Delete your own PNGs when published.

## Done means

1. Full proof prints `VALID` with zero findings, the check CLI prints `✓`, you looked at the sheets.
2. `publish.ts <slug>` ran, then `$BUN r3-validate.ts <category>/<slug> --catalog-only` prints `VALID`.
3. The report states: reference table with sources, model against reference, poses and clips, solid counts per scale and list, last lines of the proofs, which sheets you opened, a short section `## For the style modellers` (bone ids with what hangs on them, material ids, which parts give the object its character, which traces of use matter), and what remains imperfect.

Rules: no git command that changes anything; no `repo dashboard`, no tickets or goals; touch no other asset, no shared code, no `AGENTS.md`; never weaken a rule to pass; delete nothing you did not create; no subagents, no background jobs. Never stop to ask, never stop halfway. Final message: at most five lines (published or not, report path, what is open).
