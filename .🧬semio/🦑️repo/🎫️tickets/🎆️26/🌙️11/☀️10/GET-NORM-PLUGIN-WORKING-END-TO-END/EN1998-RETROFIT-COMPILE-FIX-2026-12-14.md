# 🧩 EN 1998 Retrofit Compile Fix, 2026-12-14

Scope: own Cargo workspace `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/`. Cargo was paused by the coordinator mid-task; every Rust verdict below is marked VERIFIED (a compiler ran) or PENDING (static change, run owed).

## Errors and root causes
1. `frp_end_lap::estimate` called by `end_lap_parameters` (evaluators `🧱️retrofit/🦀️.rs`) without a `mod frp_end_lap`; `frp-end-lap.rs` existed unreferenced. Fix: `#[path = "frp-end-lap.rs"] mod frp_end_lap;`. Added test `shared_end_lap_cases` over `🧪️tests/🔬️unit/frp-end-lap.tsv` (NumPy oracle `frp-end-lap-oracle.py` already existed).
2. `FrpSpliceClamp::estimate_rectangular(height, radius)` called by `rectangular_frp_splice` (C98-31) but never defined. Fix in `🧱️retrofit/🧵️frp-splice/🦀️.rs`: shared private `pressure()` (A.38, requires pressure above the existing one); `estimate_rectangular` rejects non-positive height/radius and 2r > min(width, height), thickness = A.37 / (2r / max(width, height)) (A.4.4.4(2)). Formula taken from the independent SQLite oracle `verify-en1998-rectangular-splice.py`; test `rounded_rectangular_splice_vectors` runs the eight vectors of `frp-rect-splice.tsv`.
3. Found by the first compile-only run (VERIFIED): ten `E0597 row does not live long enough` in `📇️catalogue/🧪️tests/🔬️unit/🦀️.rs` (crate `worked-examples`): closures `|key| match key {..}` infer one lifetime. Fix: `|key: &str|` on all ten.
4. Found by the second compile-only run (VERIFIED): six `E0080 Mutations requires an approved semantic verb` in `🧬️mutations/🏭️silos-tanks-tank`: the tank-shell leaves declared verb `record`, not in `APPROVED_VERBS`. Fix: `implementation!` in `🛢️shell-events.rs` takes a verb per leaf: open-assessment `create`, withdraw-assessment `remove`, document-section `add`, withdraw-section `remove`, record-basis `set`, record-roster-evidence `set`. Kinds, records and labels unchanged; no JSON/TS/GraphQL/proto/fixture refers to the verb.

## Extra scope: en1998 mutation-catalogs (374 `mutation-without-fixture`)
Root cause (static, VERIFIED with the TS probes): `mutationCatalogProblems` rejected the single catalogue `en1998-1-any` because 12 leaf/fixture directories were named with an abbreviated slug instead of their `semanticKind` (`vectors[n].(source)MutationDirectoryName does not render mutationId`); the live registry dropped the catalogue and all 374 kinds were reported.
Fix: renamed 12 leaf directories and their 12 fixture directories to `📍️<semanticKind>` and rewrote the emoji-prefixed references (leaf `owner`, `🔮️oracles`, `.feature`, `🟦️.ts`, `🔗️isolation-systems`/`pier-bases`/`critical-regions-*` `#[path]` mounts, taxonomy fixture, schema index and catalog files):
stiffness, yield-disp-m, vs-m-s, unit-weight-n-m3 (isolation system / pier base) and concrete-fcd, hoop-fywd, long-bar-dia, long-bar-max, long-steel-area, restr-bar-count, restr-bar-space, steel-fyd (critical region) now carry their full kinds. Schema `$id` URLs (bare, not directory names) were left untouched. Longest path 183 chars.
Result: `en1991-catalog-probe.ts` catalogue `[]`, manifest `[]`; `mutation-registry-probe.ts en1998`: catalogue 374 vectors, `breaches 0`.

## PENDING (cargo paused)
- compile-only `--no-run` after fixes 3 and 4 and the renames (the renamed `#[path]` mounts need a compiler run).
- the full `--workspace` test run and its counts.
- producer run: `SEMIO_MUTATION_VECTORS_PRODUCED_DIR` with the en1998 vectors law, then `regenerate-mutation-vector-diffs.py` to replace the six tank-shell placeholder `🔣️.diff.json`.

## Files changed
- `🧬️schema/📐️formulas/🧱️retrofit/🧵️frp-splice/🦀️.rs`
- `🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/🧱️retrofit/🦀️.rs`, `frp-end-lap.rs`
- `🧬️schema/📐️formulas/📇️catalogue/🧪️tests/🔬️unit/🦀️.rs`
- `🧬️schema/🧬️mutations/🏭️silos-tanks-tank/🛢️shell-events.rs`
- 12 renamed leaf dirs and 12 renamed fixture dirs, plus their referencing files listed above and the framework schema index/catalog files.
