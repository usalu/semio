# Diagnostic Constructor Caller Audit

The restored diagnostic provider makes the message field private; fixed messages must use `RetainedDiagnosticSpec::fixed(level, code, message)`.

Migrated production callers in Energy's model rename and change-version modules and its mutation derive macro, plus IDML's retained diff apply and retained mutation modules. Migrated tests in Energy native scalar, native text, native singleton, retained model and retained zone; retained diff and sequence tests; and diagnostic unsigned test. Severity, code, message, and assertions are preserved.

A focused scan after the edits found no remaining old literals under Energy, IDML, or retained diff. Other production callers exist in Drawing, Layout and Remodel and were reported to the coordinator for separate ownership.

This is source-level validation only; no Cargo build or test was run.

Parser-only verification: nightly rustc `-Z parse-crate-root-only --edition 2024` passed for all 19 requested files (Energy and IDML callers and tests, retained diagnostic external tests, five diagnostic provider files, and Remodel parameter-leaf). The sequence test first failed with E0753 because an existing duplicate Severity import preceded its inner crate doc; removing that duplicate fixed it, and rerun `20261220T104247574Z-56173-moyq65` passed. These checks do not expand macros, resolve dependencies, type-check or execute tests. The capacity bypass was used only for these parser-only invocations.
