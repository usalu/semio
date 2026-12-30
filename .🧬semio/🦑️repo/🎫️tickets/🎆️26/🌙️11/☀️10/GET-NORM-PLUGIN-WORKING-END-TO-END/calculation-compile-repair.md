# XLSX calculation compile and subtotal repair

Exposed the existing wildcard parser and matcher across the worksheet-text crate boundary and expressed the sparse range iterator’s existing double-ended capability. Connected the refreshed-array calculation entry point to authored snapshots.

Added bounded worksheet-local SUBTOTAL evaluation for the range fixture’s average, count, counta and sum modes (including their hidden-row variants), using workbook relationships and existing row visibility projections. Ambiguous filter causes, unsupported modes, uncertain arrays and inputs exceeding the work limit refuse calculation. Cached subtotals are conservatively invalidated when authored snapshots differ or are absent. Existing scalar constants retain their evaluator.

The language-neutral `subtotal-ranges-fixture.json` and `subtotal-scalar-fixture.json` provide spreadsheet expected values. An independent openpyxl/pandas replay reproduced all 10 unambiguous range expectations and deferred 3 ambiguous-filter cases. The existing numpy/pandas/openpyxl oracle passed the scalar fixture. These checks validate expectations rather than executing the Rust implementation. The centrally managed WASI selected closure passed (receipt `20261227T103922496Z-86840-n0cwge`); the Rust subtotal fixture was not run.
