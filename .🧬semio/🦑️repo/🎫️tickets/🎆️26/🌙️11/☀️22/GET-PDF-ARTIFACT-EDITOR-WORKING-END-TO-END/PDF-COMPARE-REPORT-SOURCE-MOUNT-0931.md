# Compare reports bound to the committed revision

The retained Compare producer now binds its original instance, document ID and 32-byte canonical base revision to the report. The shared view lane checks that exact source before accepting a delivered report, acting on a comparison row, or painting highlights. The Compare panel suppresses old rows and displays a localized re-compare message when the document has changed. Explicit Clear still clears the report. A delayed report for a different source leaves a currently valid report alone.

The synchronous unowned Compare branch was removed from the generic page reducer. Both mounted PDF 1.7 profile entry points now choose CompareWork via the same retained factory. The public report schema permits a source-free comparison result for the pure comparison calculation and tests. View publication, highlighting and navigation require its source to match a committed document.

Six invalid source shapes reached the earlier extracted decoder in run 20261228T092928607Z-30401-nbt1xb. The updated extracted decoder passed 38 neutral cases against Ajv, and the extracted view admission matched the five exact-source cases checked independently against SQLite. Runs 20261228T093111015Z-41340-5ayw97 and 20261228T093132189Z-43598-qlc22t passed, the latter on actual Wasm32. A real serde-json report round trip and full 32-byte owner check are wired into the PDF Rust unit module. The complete Rust package and live browser remain pending.

The source is a revision identity. It does not sequence overlapping comparisons against the same revision or invalidate already-created row actions from a superseded report on that same revision. Those need report generation checks before Compare is production-ready.
