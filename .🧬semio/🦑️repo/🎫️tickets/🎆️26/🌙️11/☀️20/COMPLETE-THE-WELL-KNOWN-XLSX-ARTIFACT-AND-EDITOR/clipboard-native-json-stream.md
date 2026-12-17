# Native Clipboard JSON Stream

The current clipboard decoder materializes the entire native packet via serde_json. The isolated Pack patch adds source spans and a fixed-depth grammar stream without a materialized document or decoded string allocations. The shared number lexer now exposes lexical advancement before numeric conversion, and the same existing Unicode scalar decoder validates escapes, UTF-8 and surrogate pairs. Each lexical or grammar action runs under its own remaining Work and physical receipt. The grammar retains exact child boundaries without accepting missing separators, trailing content or unfinished values. The payload consumer can therefore read selected cells or array declarations directly from the original packet bytes.

The cursor validates JSON structure and lexical spelling. The worksheet consumer still needs to record last-wins known fields, validate finite number conversion even in superseded values, enforce exact row and column semantics, and connect the row and array event spans to typed clipboard preparation. The full native packet pipeline is still unmounted. The generic Pack nesting policy is used in the cut and should be compared against serde_json at the boundary as part of the XLSX packet tests.

Seven neutral byte-span cases passed against Python's JSON decoder, and fourteen grammar cases matched both Python and SQLite. These are independent contract checks. The native Rust stage still needs compilation, mounted coverage, and a maximum-size throughput measurement.

The verified eight-member cut is `🗑️generated/native-json/native-json-span-cut.tar.gz`, SHA-256 `8d396a0cf2e6cb8f9530d38a836faa18d2c775b195b1cf7b8d475b5db639926f`. [Native packet audit](📋️native-json-clipboard-audit.md)
