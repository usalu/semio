# Read-Only Worksheet Grid Density

The XLSX viewer now emits ordinary displayed values in the existing positional table-row text. React uses that text for unmaterialized table cells, and wgpu paints it using the same column geometry. If a value exceeds the inline text limit, the row emits a paged read-only surface at that exact position. It emits ordinary child nodes in the preceding columns to preserve the positions understood by both renderers.

The table kit admits inline row projections through the existing node, reconciliation-item and arena limits. The row builder's subtree census pays for the actual materialization, including all paged surface records. Interactive rows continue to reserve the existing child-node estimate.

The neutral fixture requests a 32-row by eight-column window at a nonzero offset in both axes. It includes a 12,000-byte value in its third visible column. The native viewer law compares projected cells with Calamine and asserts the exact retained child position. OpenPyXL independently wrote and reread the 256 cells, including all bytes of the long value. Native verification of the full retained UI output is pending build admission.

At 03:11 UTC all 13 native viewer laws passed. The dense test admitted all 32 rows and all eight columns, verified every visible position through Calamine, and kept the long-value surface in its exact column. The bilingual styled presentation, vacant edge, sparse viewport, and 10,000-row model slice also passed.
