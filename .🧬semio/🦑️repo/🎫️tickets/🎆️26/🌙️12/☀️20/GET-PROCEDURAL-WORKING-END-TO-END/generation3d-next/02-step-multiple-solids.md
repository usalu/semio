# 02 · STEP multiple solids

**Changed:** `import_step_solid` returns the compound of all solids and reports `SolidsCombined`; `MAPPED_ITEM` instances are reported as `PlacementsNotApplied` (still not applied). generation3d already compounded.

**Refusal kept:** the retained flow decoder (`StepSolidDecode`, the flow job path) still refuses a second solid and `MAPPED_ITEM`: it certifies one primitive recipe and publishes one solid; several need a per-solid certification loop and a retained compound publication. The flow STEP import therefore is only repaired on the `evaluate` path.

**Not wired yet:** the same outputs as in `01` (result notices). process3d keeps its own `process3d.media.multiple-solids` refusal (not part of this entry). `export_step` refuses a compound handle (pre-existing, also for generation3d compounds).

**Tests needing a verdict** (none run): step geometry lib tests (`several_solids_import_as_one_reported_compound`), `import-solids.test.ts`.
