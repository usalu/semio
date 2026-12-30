# Storage credit for finished compiler units, 22 December 2026

## What happened

The direct 3D playground build compiled 966 units, was retried after two units waited for memory, and was then refused storage: 5011 MiB needed (2963 predicted plus 2048 reserve), 4506 MiB free. The retry charged the finished units again.

## Cause

The broker records a unit under a key that includes its codegen units, for example `semio-ui-styling@semio_ui_styling|wasm32-wasip2|prototype+lto-off+cgu-16|lib`. The planner built the key of the same unit without `+cgu-16`, and build scripts without their package version. Of the 966 recorded keys, 965 carry a codegen-unit suffix, so practically none could match. Two lookups depended on that match:

- the credit for units an earlier attempt of the same invocation finished
- the measured output size of a unit, so predictions fell back to the median of the unit's kind

## Fix

`unitGraphHistoryKeyV1` now reads `profile.codegen_units` and the package version from Cargo's unit graph. The vectors in the component-pass fixture pair a graph unit with the broker's request and one expected key; TypeScript and a separate Python oracle both check them.

## Checks

Repo run `20261222T035920288Z-76891-hxfglx`: component-pass 20 of 20, warm batch credit 4 of 4, retained credit 3 of 3, history profile 1 of 1. Storage gate 28 of 30: the two failures look for `verifyProvisional` and `waitProvisional` in `driver-stages`, which does not declare them; this change did not touch that file.

A real build at 05:27 retried twice and logged no credit, although 1199 finished units (3.2 GiB) were still in the same lane. So the key was one defect, not the only one; the second cause is not known yet. The ledger, lane, source digest and output files were checked by reading and look right. Another worker landed an equivalent key fix at 05:33 together with other storage changes.

## Space removed from the compiler image

- four finished component runs from earlier work on this ticket: `wb9QiMX`, `wJzkSpf`, `wmKuCVA`, `w4rXni2`
- two transpile stage-cache entries of 19 and 21 December (415 MB, regenerable)
- 67 Cargo provenance captures from before 22 December

None was open or referenced by a published receipt when removed.

Added at 06:52, for the same reason (none open, no process running from them):

- five superseded helper builds under `published`: `4764ab…`, `cb6901…`, `9d3997…`, `69787c…`, `5f53b0…`
- 70 provenance records from before 22 December
