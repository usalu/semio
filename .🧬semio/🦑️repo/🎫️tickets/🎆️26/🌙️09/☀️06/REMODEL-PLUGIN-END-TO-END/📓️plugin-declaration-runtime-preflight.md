# Plugin declaration, window, runtime preflight

Read-only lexical inventory of 37 live non-test package manifests under plugin declaration, window and runtime paths, including new untracked split packages. The scan follows literal mounted Rust file paths and checks literal `include_str!` and `include_bytes!` targets. None encountered were absent at inspection. Apart from the separately owned declaration view/window-transient blocker, no additional confirmed missing production `semio_*` direct dependency was identified.

Flagged candidates were inspected: the empty-state `semio_format` references are through the `store::` reexport, and the staged-form, child-row, app, interpreter-runtime and reactor-instances references are test-only with matching dev dependencies.

This lexical check does not expand macros, verify optional-feature selection or types, follow dynamic module paths, or establish compilation. No build or source edit was made.
