# Array selection functions

Implemented FILTER, SORT and UNIQUE for existing explicit bounded array owners. FILTER accepts independently shaped computed predicates, supports row or column selection and evaluates its empty fallback lazily. SORT supports row or column sorting and ascending or descending order; UNIQUE supports row or column grouping and exactly-once selection. The bounded matrix input path supports broadcast comparisons and arithmetic for predicates. Error cells are retained, and unresolved dependencies stop evaluation.

The language-neutral six-case fixture passed all six cases against the ticket LibreOffice oracle. Additional native coverage exercises case-insensitive uniqueness and error propagation. Rustfmt parsed the module, with formatting differences. Native compilation and tests are coordinated separately. Dynamic spill creation/resizing and formula-name reference resolution remain outside this path.
