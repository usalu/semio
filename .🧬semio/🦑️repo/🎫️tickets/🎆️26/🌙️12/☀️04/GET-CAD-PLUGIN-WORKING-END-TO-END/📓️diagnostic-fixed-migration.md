# Fixed Diagnostic Constructor Migration

Converted 26 genuine three-field `RetainedDiagnosticSpec` expressions in 15 files outside the diagnostic owner. The replacement preserves the original `level`, `code` and `message` expressions in constructor order, including field shorthand, nontrivial conditional/unwrap expressions and the energy derive macro's quoted expression. The constructor was verified as `pub const fn fixed(level, code, message)` in the diagnostic root at migration time. The migration script is retained beside this report.

A search for remaining exact-name struct literals outside `⚠️diagnostic` returned only five function return signatures in Puzzle code; the two `Spec` aliases do not use struct literals. Owner-local tests still have fixed literals and are left for the owner.

`repo tools exec --light rustfmt -- --version` failed because the selected nightly lacks rustfmt (run `20261220T103044113Z-69536-vwuimn`). A standalone Rust equivalence corpus covers const declarations, shorthand/reordered fields, expressions and conditionals. Its `repo tools exec --light rustc` attempt was cancelled while waiting for machine capacity to avoid disturbing the CAD build (run `20261220T103059808Z-69931-0z05i2`); no compiled or project-test verdict was obtained.
