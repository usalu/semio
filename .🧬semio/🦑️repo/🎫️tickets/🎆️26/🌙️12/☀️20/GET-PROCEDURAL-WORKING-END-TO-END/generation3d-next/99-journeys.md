# 🧭️ 99: browser journeys for repaired 3D behaviour

`99-journeys.patch` applies last (`patch -p1`). No journey has run in a browser and none is known to pass. The live tree is unchanged.

## Added (English and German through the suite's two languages)

| Id | What happens | Steps × ms |
|---|---|---|
| `union-spheres` | Ctrl/Cmd+O delivers a `.txt` document: two radius-1 spheres one radius apart (slider, sphere, `math.vector`, translate, fuse). Fused extents 3×2×2 (±0.05), no error row | 7 × 7500 |
| `spline-two-points` | Opens a cubic `brep.curve.interpolate` with no points, adds two in the inspector, sets x=1. Extents 1×0×0 | 10 × 6000 |
| `step-two-solids` | Opens Import STEP → Export STEP → Import STEP, pastes `two-boxes.step` (from 02b) into Data. The second import must show both boxes and nothing outside them | 8 × 7500 |

Documents and expected values are in `🎬️workflows/🔣️.json`, schema extended. Verifiers added for delivery, field commit and the two solids. Offline tests added with three.js as oracle. Framework fixture recomputed.

## Why the graph is opened from a file

Building it from the catalogue takes about 20 steps. At the 5.013 s floor the suite law allows 11.

## Not reachable, or no journey possible

- **Sweep with the path in the profile plane:** no journey. The operator has a retained job, which calls `plan_straight_sweep`; that still refuses `sweep path direction lies in the profile plane` (`⚙️engine/🧠️native-registry/🛤️straight-sweep`). No patch in the stack changes it. The repair covers only the one-shot path, which the UI does not use.
- **STEP file picker and STEP download:** generation3d imports and exports no STEP format. The only UI route is the STEP text input and output of the two nodes, which the journey uses. The export is checked by reading it again, not as a downloaded file.
- **Notices:** none of the three behaviours shows one. The crossing union is exact, the STEP file is in millimetres, and the spline's degree notice is on the `evaluate` path only (`90-wire.md`). Flow node footers are painted on the canvas, so no DOM step could read them anyway.
- **Coincident or touching spheres (15, 15b):** the retained fuse handles concentric and crossing spheres by its own recipe. The journey does not exercise the patched general engine.

## Checks (static only; no suite test ran)

- `patch -p1 --dry-run` against the live tree applies.
- Ajv under node: the workflow expectations and the matrix validate.
- The TypeScript compiler reports no error in the changed files (checked with 98; see `98-row-key.md`).
- The framework law's Python oracle, on a scratch mirror, reports no disagreement.
- The STEP file's two solids and their bounds were computed with a Python script, not with the new test.
- Pending: `🎬️workflows/🟦️.test.ts`, the journey law, and the three journeys.

## Unverified until a browser runs

- Commit of the 31 KB STEP text through the retained text control, and the field staying editable until then.
- Inspector ids reaching the DOM as written; number axes having role `spinbutton`.
- Txt import of these hand-written documents; no parser was run on them.
- Preview of a bare curve and of an imported compound.
- Retained translate keeping the sphere recipe so that fuse accepts it.
- An unfinished node (spline with fewer than two points) logging no console error, which would fail the row.
- 6000 and 7500 ms per step.

## Tree rows are found by row key

Needs `98-row-key.patch` first (syntax and key format in `98-row-key.md`). Catalogue picks, group opening, node picks and the deleted-row check are declarative matrix steps with `rowKey`; no verifier reads row ids. A catalogue pick clicks the label button named by the terminology entry inside the keyed row, so the visible name is checked in English and German. Group and node names are not checked: there is no label reference for them. Step counts are unchanged.

This also removes a fault of the earlier version of this patch: `edit` and `undo-redo` named a workflow verifier their test files do not register. A new offline test requires registration wherever a row names a workflow verifier.

## Spline "degree adjusted" notice: not asserted

`95-review-generation3d.patch` adds the inspector row "Adjusted"/"Angepasst", but the editor evaluates `brep.curve.interpolate` on the retained job, which lowers the degree without a notice (`95-review-generation3d.md`, table: "`evaluate` only"; neither `90-wire-flow.patch` nor `95-review-flow.patch` adds it). The assertion could not pass.

Once the retained job emits `curve.spline-degree-reduced`:

1. Add to `documents.spline` in `🎬️workflows/🔣️.json` (and require it in the schema): `"notice": {"en": "Too few points for the spline degree: degree 1 was used", "de": "Zu wenige Punkte für den Splinegrad: Grad 1 wurde verwendet"}`.
2. Add the verifier `"spline-notice"`: `const shown = await page.probe<string>("document.body.innerText"); if (!shown.includes(spline.notice[await page.probe<"en" | "de">("navigator.language.slice(0, 2)")])) throw Error("no spline degree notice is shown");`
3. Append `{"do": "verify", "id": "spline-notice"}` to the `spline-two-points` row and set `budgetMs` to 5454.
