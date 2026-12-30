# XLSX base source recheck, 09:05 UTC

The actual guest source gate failed on editor/🖌️fill/🦀️.rs at unit 715/825 (20261227T090458231Z-99053-2l6s30). A static source-reader scan of 46 XLSX base manifests using unquoted wasm32-wasip2 non-test cfg found three other unresolved authored module declarations (20261227T090518160Z-1425-83muvj): inferences/📘️workbook/🦀️.rs declares subtotal-rows.rs; diff/🪡️worksheet-cells/🦀️.rs declares pane.rs; inferences/🔢️number-format/🦀️.rs declares 🎨️inherited-style/🦀️.rs. Calculation also reported generated-needs-compiler, which is not a missing authored file.

Read-only comparison 20261227T090545517Z-3955-0fx01y found the fill, subtotal-rows and inherited-style declarations in both the failed df773f89c304 snapshot and live tree. The pane declaration appeared only in the live tree, so it is a separate newer source transition. This scan does not establish exact Cargo feature selection or later units, and no authored source was changed. The relevant owner was notified to verify peer convergence before restoration.

## Later exact-unit preflight availability, 09:07 UTC

The failed guest run directory contains only output.log and run.json. Its progress samples end at unit 715/825; the log does not include the remaining unit roster or their compiler cfg/features (20261227T090754348Z-14324-q1n8pr). The admission implementation captures the Cargo graph in memory and exits on source failure before returning it, as documented in store-engine-boundary-0745.md. The existing 679-manifest inventory is a conservative path superset, not the exact ordered unit graph, and cannot determine the later unit features. No speculative exact-config claim or new Cargo run was made; the XLSX scan above retains its stated feature-selection limitation.
