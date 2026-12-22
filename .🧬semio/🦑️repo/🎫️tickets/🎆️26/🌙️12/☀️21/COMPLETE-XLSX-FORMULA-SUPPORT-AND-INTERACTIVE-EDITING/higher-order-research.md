# Higher-order worksheet calculations

MAP, BYROW, BYCOL and SCAN produce bounded results through explicit array owners; REDUCE produces a scalar. Each uses validated LAMBDA arity and the typed lexical binder. SCAN and REDUCE visit matrices in row-major order. Omitted SCAN initial value uses zero; omitted REDUCE initial value uses the first element, as described in the [REDUCE behavior analysis](https://www.ablebits.com/office-addins-blog/excel-reduce-function/) and [SCAN documentation](https://support.microsoft.com/en-us/excel/functions/scan-function).

The schema fixture covers one/two-input MAP, per-axis SUM, row-major SCAN, REDUCE initialization and arity errors. NumPy and SymPy independently verified nine results. The touched Rust files pass syntax parsing; full workspace tests are queued by the main worker.

Current boundaries: MAP rejects unequal shapes as unsupported rather than guessing padding; BYROW and BYCOL reject inputs with genuinely blank cells because literal binding cannot yet preserve blank identity; lambda arguments must be direct LAMBDA declarations and lambda results must be scalar. Arbitrary higher-order nested arrays and named lambda invocation require further evaluator work.

MAKEARRAY applies a two-parameter LAMBDA to one-based coordinates, validates positive dimensions and bounded work, and includes [Microsoft's documented r/c multiplication-table example](https://support.microsoft.com/en-us/excel/functions/makearray-function). NumPy and SymPy now verify eleven higher-order results.
