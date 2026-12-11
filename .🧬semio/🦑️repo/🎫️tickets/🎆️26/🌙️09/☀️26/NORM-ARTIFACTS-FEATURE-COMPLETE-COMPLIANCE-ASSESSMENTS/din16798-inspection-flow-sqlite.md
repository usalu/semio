# DIN EN 16798-17 inspection airflow SQLite storage

Supply and extract values have independent optional rows keyed to the existing inspection evidence, each retaining the binary64 value and word/class columns. References are independent non-null text columns on the inspection row, so incomplete evidence and zero are preserved for report assessment. Native admission counts optional rows and maintains copied schema/row limits; native and TypeScript readers reject invalid kind, orphan or duplicate directional rows.

A native regression covers semantic and native text/binary round-trips, optional absence, references and the signed-zero word. The TypeScript suite checks the equivalent path with independent Bun SQLite queries and rejects a duplicate direction. The independently calculated ten-table schema extent is 8,359 bytes.

Node's independent SQLite engine accepted the schema and directional rows and retained their references and signed-zero word; the TypeScript parser reported no syntax diagnostics. Repository test-file timed out after 300 seconds; typecheck and isolated Cargo check were cancelled after remaining queued. This is not an end-to-end pass.
