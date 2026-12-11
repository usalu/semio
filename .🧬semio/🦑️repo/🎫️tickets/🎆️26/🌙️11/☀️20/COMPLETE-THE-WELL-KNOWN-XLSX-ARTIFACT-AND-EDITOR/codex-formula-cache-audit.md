# Formula Cache Audit

Before this change, `xlsx_with_recalculated_caches` recalculated the entire projected workbook after applying a mutation. Parse failures became `#VALUE!`, while names and unknown function calls became `#NAME?`. These evaluator limitations could overwrite valid imported caches and propagate false errors to their consumers.

The calculator now projects scoped defined names, distinguishes unsupported expressions from actual Excel errors, and reuses an imported cache only when its statically classified dependencies and defined-name bindings are unchanged. Changed or opaque dependencies invalidate both unsupported formula caches and their affected consumers. Circular formulas retain their imported caches only while their static inputs remain unchanged. Defined references with relative or unqualified cell references remain unsupported rather than being evaluated with guessed semantics.

The planner requests a full calculation on load for uncomputed formulas when the workbook is not in manual mode. For manual mode, affected unsupported caches are cleared without enabling automatic calculation; the existing behavior for supported formulas still calculates them immediately. If malformed calculation properties prevent a metadata update, the cache invalidations are retained. The calculator implements a subset of Excel's formula grammar and conservatively invalidates unclassified constructs.

The OOXML fixture and `formula_cache_oracle.py` were generated and checked using openpyxl 3.1.5 and formulas 1.3.4. Openpyxl reads the formula text and preexisting caches. The formulas library independently calculates MEDIAN. The expected invalidation behavior comes from the repository's calculation policy. Tests cover unrelated and dependent edits, scoped-name binding changes, cycles, real errors, automatic and manual modes, undo and save/reopen.

The older `repo test-file` run was interrupted after repeated fleet rerouting. The published Office browser component later reproduced the regression after an unrelated edit. A managed native build compiled the changed production libraries in snapshot `51d2ebe266e1`. Its tests used five incorrect one-based column coordinates. The corrected native calculation and XLSX interchange tests passed all 12 checks against the libraries selected by that build's fingerprints. Openpyxl independently verified the three emitted workbook cases. See [current checkout verification](codex-xlsx-current-verification.md).

## Deep linear dependencies

One-reference formula chains now claim dependency frames iteratively and calculate in reverse order through the existing scalar evaluator. The same memo and active-cycle tracking handle claimed cells. The neutral reverse-ordered fixture contains 8,192 links, and all 43 calculation laws pass. SQLite independently reproduced the full chain and LibreOffice reproduced its 512-link case. The general branching evaluator still traverses nested formulas synchronously.

## Direct two-reference dependency chains

The heap-backed evaluator now follows direct references on both sides of a binary expression or comparison. It preserves left-to-right error propagation and checks numeric conversion before entering an expression's right operand. The 8,192-row one- and two-reference chains and a short-circuited reference case passed within the 44-case native suite. SQLite independently reproduced both long chains, and LibreOffice reproduced 512 links from each fixture. This covers direct eager expressions. Function- and range-driven recalculation still needs general retained evaluation.

## Formula-free workbook edits

Ordinary scalar edits that cannot create formulas now use a borrowed worksheet scan to check whether the workbook needs recalculation. A complete absence result skips the unpublished workbook clone, typed projections, and calculation graph. If the editor already has a clipboard preview, the same check skips cache computation on a formula-free result. Unresolved worksheet sources and formula-producing operations continue through the existing checked path.

The neutral fixture edits the same input with and without a formula on another worksheet. LibreOffice and openpyxl independently verified both outcomes. The native command test also checks the number of emitted mutations and whether the cross-sheet cache is refreshed. The browser build currently running is based on an earlier source cut.
