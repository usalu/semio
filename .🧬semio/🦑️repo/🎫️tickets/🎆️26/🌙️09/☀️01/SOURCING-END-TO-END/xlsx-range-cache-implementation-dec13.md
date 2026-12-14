# XLSX Range Cache Projection — 13 December

The new range-cache owner defines a narrow pure projection over the existing model's ArrayFormulaGroup and XlsxCellValue. It validates worksheet bounds, complete cardinality, and the four cache scalar variants; iteration borrows each value in row-major order and marks the first member as anchor. It does not validate revision, XML identity, formula presence, or issue authority to mutate a Store. No prior API is claimed.

The language-neutral JSON schema and 13 authored law cases cover ordering, cardinality, unsupported values, invalid bounds and the last worksheet cell. The declared Rust integration law consumes the same fixture and checks coordinates, anchor designation and borrowed values. The independently formulated SQLite relational oracle matched all 13 cases through Node's built-in SQLite. The standalone Python SQLite oracle is retained alongside the fixture.

The repo exec invocation intended to run the Python oracle did not return promptly and was canceled. Rust tests and a build were not run during the dependency restore; consequently compilation and integration remain unverified. The Rust law and schema validation must be run through repository infrastructure when the workspace is ready. This package is not yet wired into mutation planning, and the existing Store checks remain authoritative.
