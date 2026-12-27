# IFC4x3 native import admission

The editor natural-file owner still calls the buffered synchronous STEP parser. The existing paid TXT-to-IFC reader checks cancellation within work and retires partial ownership, but it does not yield and resume: parser, lexer and traversal continuations live on the call stack. A responsive editor owner needs those continuations, source custody, five-axis allocation receipts and cancellation retirement retained across turns. Routing it through the one-shot receiver would not establish bounded turn latency.

The paid reader formerly scanned a complete number before applying its 65,536-byte token admission. The lexer now refuses as soon as the number crosses that ceiling, with language-neutral integer, fraction and exponent vectors in numeric-limits.json. Both the native and TypeScript tests consume these vectors and assert refusal at the original source offset under their respective admitted limits. This bounds wasted work for invalid oversized numbers; it does not change the editor's buffered route.

The TypeScript reader already checks the length during digit scanning, but its maxNumericCodeUnits defaults to 4,096 and is caller-configurable. The native ceiling is fixed and is not currently a shared physical-format contract. Aligning the independently configured resource policies needs an explicit common admission contract.

The reference-birth blank.ifc has the mandatory typed header records, IFC4X3_ADD2 schema and an empty DATA section, satisfying the native and TypeScript exchange header checks; that does not assert IFC model population or full schema conformance.

Verification: the full TypeScript control.test.ts passed through repo tools exec --light bun (13 passed); repo test-file timed out after 300 seconds and exact repo test-rust was cancelled after remaining pending. The test capacity issue was reported as blocker g1-m18-1061. Existing official source tests compare the native reader with independent IfcOpenShell entity counts, but the new numeric boundary case has not yet been run against an independent implementation.
