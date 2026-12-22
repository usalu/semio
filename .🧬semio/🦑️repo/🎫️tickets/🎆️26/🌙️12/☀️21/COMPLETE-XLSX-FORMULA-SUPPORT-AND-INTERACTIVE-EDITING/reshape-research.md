# Worksheet array reshaping

CHOOSECOLS, CHOOSEROWS, TOCOL, TOROW, WRAPROWS, WRAPCOLS and EXPAND operate on bounded explicit array owners. Selection supports positive and negative indices, including index arrays. Flattening honors row/column scan order and blank/error ignore flags; wrapping and expansion retain per-cell errors and default to #N/A padding. Output size remains bounded, and unresolved inputs do not become cached scalar results.

The schema fixture covers shapes, ordering, selection, padding and errors. NumPy confirms seven numerical cases and LibreOffice confirms 13 shared cases. LibreOffice differs for TOCOL error filtering and WRAPROWS with zero count; those cases retain Excel behavior. Fixture-driven Rust integration tests and a blank/error range test were added; full workspace testing is queued by the main worker. The affected Rust files pass rustfmt syntax parsing.
