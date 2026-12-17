# 🧾️ Mutation Vectors Produced, 2026-12-14

Follow-up of `NORM-METADATA-ROSTER-FIX-2026-12-14.md`. Scratch `🗑️generated/vectors-fix/` (deleted at the end).

## Status
Cargo was paused by the coordinator (Rust image nearly full) before the final Rust runs. Rust verdicts below are marked VERIFIED (a run happened) or PENDING (static change, run still owed).

## Vectors for the nine witness leaves
- Witness bundles `🧾️wire-witness` removed; replaced by flat bundles (`🔣️.before/after/mutation/outcome/diff.json`).
- din16798 `change-envelope-pressure-test`, `change-site-wind`, `change-steady-pressure`: `✅apply`, `🟰noop`, `🧹clear`. Applied and clear diffs are the Rust producer output (`SEMIO_MUTATION_VECTORS_PRODUCED_DIR`, 6 files, copied by `regenerate-mutation-vector-diffs.py`); the no-op diff matched the producer without regeneration. VERIFIED: the second din16798 run reported no breach for these three leaves.
- Descriptor correction: the three leaves declared `rejected`, which their `diff()` can never raise (no addressed target, no validation), so the law `descriptor declares X, dispatch reaches Y` failed. `outcomeClasses` is now `["applied","no-op"]` in each leaf `🔣️.json` (production truth, read by the derive and by the manifests).
- en1998 six tank-shell leaves: `✅apply` plus rejected cases (`⛔dupe` open, `❓gone` for the other five, `🚫rule` for `record-tank-shell-basis` with an out-of-vocabulary scope; the leaf schema keeps `scope` a plain string so the wire admits it). Diffs are placeholders until the producer run: PENDING (the en1998 vectors build failed once on another agent's in-progress retrofit evaluator `frp_end_lap`/`estimate_rectangular`, then was cancelled by the pause).
- `🔮️oracles/🔣️.json` vectors of din16798 and en1998 list the new scenarios.
- wire-twins after the new fixtures: 12233 pass, 0 fail (coordinator-reported `record-tank-shell-basis/🚫rule` failure no longer present).

## din16798 `change-vent-inspection-evidence` and `change-vent-monthly-fan-evidence`
Root causes (all three layers):
1. Producer vs schema: Rust fields `cooling_specific_load_w_m2` and `cooling_specific_capacity_w_m2` serialize as `coolingSpecificLoadWM2`/`...CapacityWM2`, while schema, TypeScript twin, SQL, edit rules and every fixture spell `...Wm2`. Fix schema-first: Rust fields renamed `cooling_specific_load_wm2`/`cooling_specific_capacity_wm2` (snapshot, sqlite snapshot, edit rules, inspection report). Resolves "the committed mutation is not the canonical Rust wire" and the produced-diff mismatch of the two inspection vectors.
2. Descriptor classes: both declare `applied, no-op, rejected`; vectors reached `applied, rejected` only, because an unchanged record yields an empty diff and no vector had status `no-op`. Added `🟰noop` (before = after = the apply after-snapshot, same mutation, outcome `no-op`, empty diff identical to the evidence leaves' producer-matched empty diff) to both leaves and registered it in the catalogue.
3. No descriptor change was needed for these two.
PENDING: din16798 vectors rerun (needs cargo).

## mutationManifests
- No generator exists for the current form (`manifestFromLeafDescriptors` in `🌿️mutation-leaves/🟦️.ts` sorts by kind and uses another oracle kind). Synced with a ticket script using the same sources: kind order from `pub const KINDS` of each `🧬️mutations/🦀️.rs`, `outcomes`/`variant`/`operation` from each leaf descriptor `🔣️.json`, existing entry shape and `verified-native-second-implementation` requirement.
- din18599 49, din16798 67: the existing 45 and 60 entries were byte-equal to the recipe; only the missing ones were appended in KINDS order. en1998 374: 38 existing entries had outcome sets differing from the descriptors and now follow them. en1997 208: the file held six duplicate manifests (167 kinds six times); collapsed to one manifest, 56 entries re-aligned to the descriptors. `change-load-case-precautions` has a descriptor directory but is not in en1997 `KINDS` (another agent's work in progress) and is excluded.
- Because the three evidence descriptors changed to `applied, no-op`, their manifest entries were generated before that edit and must be re-synced (done in the final step if listed below).

## en1997 sqlite `bless_semantic_contract`
The recorder test asserts byte equality when not blessing. PENDING (cargo). Contract file SHA-256 before: `1c5ea6f1...7163`.

## en1997 catalogue defect found by the mutation-catalogs test
`mutationCatalogs[0].vectors[34]` (`insert-layer-water`) listed the scenario directory `⛔dupe` three times (ids `insert-layer-water-dupe`, `insert-characteristic-basis-dupe`, `insert-ground-investigation-dupe`; the same concatenation artifact as the six duplicate manifests). `mutationCatalogProblems` rejected the catalog, the live registry dropped it and all 209 en1997 mutations were reported as `mutation-without-fixture`. Duplicates removed (2 entries); the validator now returns no problems for en1997, din16798 and din18599. Not touched (present at HEAD, not blocking): en1997 fixture directories `⛔range` (change-geotechnical-category, change-investigation-depth) and `🧭️middle` (remove-layer, remove-footing, remove-pile) and din18599 `update-climate` (`✅apply`, `🧾️wire-witness` on disk, only `🚫rule` registered) are not registered as scenarios.

## Verdicts
- `repo test-file` catalogue: 3 pass, 0 fail (after all edits).
- wire-twins: 12241 pass, 0 fail.
- mutation-catalogs (1 test fails): the remaining `mutation-without-fixture` breaches belong to en1991 (713), layout (11), procedural generation2d (14) and process3d (16); no norm artifact of this task is listed any more.
- oracle-governance fails for forms/layout/json oracles (`native-second-implementation-partial-coverage`, unrecorded oracle import in layout): unrelated to norm.
- Rust (PENDING, cargo paused by the coordinator): din16798 vectors rerun (expects green: evidence leaves, the two inspection/monthly leaves via the `Wm2` rename and the new `🟰noop`), en1998 vectors with `SEMIO_MUTATION_VECTORS_PRODUCED_DIR` (then `regenerate-mutation-vector-diffs.py` over `🗑️generated/vectors-fix/produced-en1998` into the en1998 fixtures), en1997 `sqlite_snapshot_en1997_regen_semantic_contract_from_the_independent_reader_or_bless`. The en1998 build also needs another agent's retrofit evaluator (`frp_end_lap`, `estimate_rectangular`) to compile. Scratch `🗑️generated/vectors-fix/` is kept until these runs are done.
