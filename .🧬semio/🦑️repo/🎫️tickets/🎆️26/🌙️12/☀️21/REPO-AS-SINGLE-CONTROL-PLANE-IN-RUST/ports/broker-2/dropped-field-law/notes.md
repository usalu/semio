# Law: a field dropped from a type is found wherever it is built or read

Patch: `../dropped-field-law.patch`, apply **after** `../../names-check/incremental.patch` (agent aff713e6943b612c4). Rebased on 22 December on the tree with turn 4; in a small copy the law and name tests give 25 passed, 2 skipped, 0 failed. The compiler oracle test has a 60 s limit (7 s under load).

## Why
2026-12-22: `sourcePaths` was removed from a function in `native-build/🟦️.ts`, but stayed in the type and in the staged handle. No type check ran; the install failed after 21 minutes of compiling.

## What it does
- `🩺️preflight/🕳️fields` is a collector of the shared name walk: one parse per file, its value stored with the content digest. `requireDefinedNamesV1` (before the install) passes it and fails on a finding; their Rust preflight step is unchanged.
- "Before" is a baseline the law keeps itself (`declared-fields.json` beside the names store): the field names each file declared last time. A file's baseline moves on only when no use of a lost name remains. No git history and no snapshot reader is needed; the first run only records.
- It reports candidates: a same-named field of an unrelated type in an importer is a false positive. It does not see a field whose type still declares it; a removed variable with a remaining shorthand is found by the name check.
- To decide after the first real run: whether false positives need an allow list, the size of the stored facts over the release closure, and moving the report lines into `📖️texts` with a schema for the baseline.

## Bounded type check (design, to build into `repo typecheck`)
- `--memory=<MB>` states the limit; the run books exactly that and passes `--max-old-space-size` to the compiler.
- One compiler process per package, smallest import closure first, each result printed at once, cancellable between packages.
- A package that does not fit is checked for unknown names only and reported as "names only", never "clean".
- A compiler ended by the warden is "not checked", neither success nor a type error.
