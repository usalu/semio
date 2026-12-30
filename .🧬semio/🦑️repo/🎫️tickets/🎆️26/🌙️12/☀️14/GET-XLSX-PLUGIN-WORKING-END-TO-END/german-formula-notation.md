# German formula notation

Ordinary worksheet cell editing converts German function names, decimal and argument separators, booleans, and errors to canonical workbook notation on input, and converts them back for editing. The shared vocabulary lexer preserves quoted strings, sheet references, structured references, and arrays. Raw workbook parsing is unchanged. The language-neutral table contains 394 function-name pairs and nine error-name pairs; no runtime library was added.

The neutral fixture covers 21 examples and 30 independently checked Microsoft function names. Openpyxl 3.1.5 tokenized and reconstructed all 21 expected canonical expressions. An isolated native Rust probe compiled the actual notation module and passed all German fixture round trips and all 394 function names in both directions. Rustfmt parsed the changed implementation and test files. The full repository Rust editor test timed out after 300 seconds in the shared queue (blocker g1-m11-918); the editor action and Calamine workbook-reader test was added but has not run.

Unclosed, unsupported, or oversized lexical input falls back to existing unchanged formula handling. The array-formula tool now passes its displayed locale and canonicalizes its authored input at action admission; see `german-array-formula.md`. External tabular paste remains a separate entry path without that locale.
