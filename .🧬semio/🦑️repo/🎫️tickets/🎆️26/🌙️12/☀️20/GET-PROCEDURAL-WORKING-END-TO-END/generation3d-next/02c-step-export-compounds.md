# 02c · STEP export of compounds

`export_step` expands compounds (`geometry_solids`), writes each solid once and one product per solid (`semio_solid`, `semio_solid_2`, …). Single-solid output is unchanged.

Still partial: the flow retained `ExportStep` (`StepWrite`) takes one certified solid and refuses a compound. An empty compound alone has nothing to export.

Unverified. Needs: step-geometry lib tests. Stack: after 02b.
