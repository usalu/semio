# IFC editor R230 release evidence

R230 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,542,762 bytes with inventory `00436aff9c6a1ac541ad5f5dbc8447fa2a279e871868f4b9eff9dc4c69988498`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The native inspector edits the height of an exclusively owned upright IFC4.3 hollow circular column. Radius and wall thickness remain source-identical. An invalid bore or shared profile refuses editing. Chromium verified one-row native source change, unchanged neighboring column, retained bore, equivalent numeric no-op and byte-exact Undo and Redo. WebIFC independently measured the download. [Design and oracle](ifc-hollow-height-plan.md)

Exact focused Chromium passed 10 tests and 106 assertions in five files in `20261229T190137719Z-26361-2g6cqb`. Ordinary-source neutral tests passed 4 tests and 11 assertions for positive bore validation, exclusive ownership, cancellation and shared or invalid refusal in `20261229T190227063Z-27700-088akv`.

Independent package authentication `20261229T190131712Z-26248-r0ncs3`, source install `20261229T190219199Z-27389-2zqoz5`, ordinary build `20261229T190227063Z-27699-s0ijk6`, strict TypeScript `20261229T190227063Z-27701-lo40n7`, stage `20261229T190236178Z-27969-qdtowh` and installed match `20261229T190241657Z-28184-46pcwe`.

Complete exact Chromium passed 148 tests and 1,447 assertions in 117 files. Batch `20261229T190219199Z-27390-fsq0it` integrity independently confirmed in `20261229T190611003Z-35774-l1j1zj` against case inventory `c477137b3fd353a45beb93ff2c13434a728e38370329ec960fad8a13c908917e`.
