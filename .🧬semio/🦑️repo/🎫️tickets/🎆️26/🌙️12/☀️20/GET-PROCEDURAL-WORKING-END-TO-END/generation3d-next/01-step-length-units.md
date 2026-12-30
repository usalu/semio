# 01 · STEP length units

**Changed** (`STEP` = the step `📐️geometry` folder): all SI prefixes and `CONVERSION_BASED_UNIT` chains are read and scaled by the declared factor, per representation context; an unreadable factor is read as millimetres (`import_step_reported`, `import_step_solid`). Solids are built in instance-id order. Typed report: `StepAdjustment` (`code()`, `text()` EN/DE) in `📏️import-contract`. `declared_millimetres` removed; `import_step_solid` now returns `(handle, adjustments)`.

**Refusals kept**
- `import_step_in` / `import_step` (generation3d, session `importStep`, process3d reference solids) refuse an unreadable factor: they have no way to report it.
- Retained flow decoder: refuses an unreadable factor (same reason) and two differing units (it certifies one solid and does not follow representation contexts). Converted units are now accepted.

**Not wired yet** (`00-result-notices.patch` did not exist): flow `ImportStep::evaluate` and CAD `import_step_object` drop `_adjustments`; the retained flow job, generation3d `brep.interchange.importStep` and session `importStep` emit none. Do not apply without wiring if silent conversion is unacceptable.

**Tests needing a verdict** (none run): `semio-s-artifact-stdio-step-geometry` and `semio-s-artifact-stdio-step` lib tests, `import-adjustments.test.ts`, flow brep `original_step_import_*`, CAD io and editor tests. Also compile: flow brep extension, CAD io, process3d. The retained decoder's converted-unit path has no own test.
