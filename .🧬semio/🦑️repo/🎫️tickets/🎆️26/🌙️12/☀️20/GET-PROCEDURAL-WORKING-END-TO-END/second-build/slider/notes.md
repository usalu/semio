# Slider range editing in the 3D editor

## What changed
- One rule, `set_slider_range` in the shared graph authoring: `min`/`max` need min < max, `step` > 0, the number must be finite; the value is clamped into the new range; a refusal is an en/de notice (`<graph>.graph.sliderBoundsCrossed`, `sliderStepNotPositive`, `sliderNumberNotFinite`). The 2D `setNodeParam` path and edits inside clusters (2D and 3D) use it too, so 2D now refuses what it stored before.
- `patchFlowWidgets` takes `field` = `value`, `min`, `max` or `step`. A range field gives one `update-widget` leaf per slider, one command and so one undo step.
- The 3D inspector replaces the read-only range line with three number inputs that commit on blur.
- No new mutation, no schema or schema index change, no host patch: the existing input renderer already sends a number as `value`.
- Precision is not done: `Widget::InputSlider` has no such field.

## Patches
- `01-slider-range-3d.patch`: the change as in the second-build tree `import27`. Dry run on copies of the touched files gives the tree's files byte for byte.
- `01a-slider-range-3d-after-c12-c14.patch`: use this one instead when `c-12` to `c-14` are applied first; `01` collides with them in `set_param`. Dry run passed, the merged file parses.

## Checked
- `rustfmt` parses every touched Rust file.
- The 13 shared cases pass an `ajv` + `lodash` model (run under Node 24 with a stand-in for `bun:test`).
- By reading: imports, the two new manifest dependencies of `editor-commands-2`, borrows in `set_param`, callers of the split `editable_field`.

## Not verified
- Nothing was compiled. The one fleet attempt (`fleet run --on=any cargo check`) was stopped by my 400 s limit while the requester was still waiting for memory and sealing snapshots; it never reached a worker.
- No Rust test and no `bun test` ran. No `Cargo.lock` was edited, so the build must be allowed to update them.
- Nothing was seen rendered. After a refusal the input may keep the typed text until the document changes.
- Notices reach the user as one `en: … | de: …` line, as other procedural notices do.
