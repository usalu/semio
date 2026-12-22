# Rectangular formula literals

The schema fixture exercises bounded rectangular numeric, string, Boolean and error literals, grammar rejection, scalar aggregation and explicit array owners. Literal arrays introduce no reference dependencies, and a regression checks that references following literals remain tracked.

LibreOffice independently confirmed 11 common scalar and array cases, including TRANSPOSE, HSTACK, FILTER and errors. LibreOffice counts Boolean constants in mixed SUM/COUNT arrays differently from Excel, so the two mixed cases use Excel semantics and are excluded from that oracle. Excel documents that aggregate references and arrays ignore logical values and text.

The Rust parser and affected evaluator and test files pass rustfmt syntax parsing. Native tests are queued by the main worker and were not duplicated. Named arrays, arbitrary composed array expressions in scalar aggregates and automatic spill ownership remain outside this slice.
