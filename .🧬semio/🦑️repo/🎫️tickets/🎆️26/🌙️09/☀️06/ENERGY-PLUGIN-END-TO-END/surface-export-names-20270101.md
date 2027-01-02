# Index surface result labels once per export

Surface CSV and XLSX export now builds one lazy index of borrowed names and stable IDs from the original surface and opening tables. The name lookup no longer searches the model from the start for every result row or projects the matching rows' geometry. A missing ID still yields an empty label, surface matches still take precedence over opening matches, and the existing run revision guard still controls whether the export can proceed. The index is created only when the writer requests its first row label.

Previously N result rows could traverse up to N original model rows each. The new path traverses the model rows once, then looks up each result ID in the index. This is operation accounting, separate from the cost of serializing CSV or XLSX.

The source witness failed on the previous per-row search in `20270101T155938992Z-32921-fnx2wk`. The mounted independent SQLite/Ajv lookup passed 2 tests and 11 assertions in `20270101T160013335Z-36321-t66kcq`. Direct native test source admission passed at 260,613 bytes and 3,749 active lines in `20270101T160013343Z-36322-kmqymg`, and the reducer passed Rust grammar. The authored native law verifies a label points into the retained snapshot and checks multilingual, absent and repeated result IDs. Native and actual browser export timing still await execution.
