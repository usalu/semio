# 📦 Norm update 2026-12-26: hub disk behind fleet head (not applied)

Status: prepared only. The live tree was not touched. Nothing was applied or committed.

## 1. Counts

- Set: 883 norm files (📕 in path, state `differs` in hubdiff.json, head origin `g1-m16` for 881, `g1-m08` for 2).
- Earlier list of 683 is a strict subset of the 883. The 200 extra paths are all `en1993` mutation fixtures and the `en1993` standard files, written by g1-m16 at 18:39–18:41 on 17 December in the same batch as the 683.
- File types in the set: 858 `.json`, 22 `.rs`, 2 `.ts`, 1 `.sql`.
- Before (hub disk) and head differ for all 883. Every head sha256 matches the g1-m16 snapshot head (`snapshots/g1-m16/1798165914320-…json`).
- Fleet deletes among norm paths: 1,255 (both store and g1-m16 agree). Of those, 741 are missing on the hub disk and 514 are under `.cache/f`, which the mesh refuses to read. None of the 741 readable paths is present on the hub disk.

## 2. Where the files are

- Head content: `~/.local/share/semio/norm-head-2026-12-26/tree/<repo path>`
- Hub content before: `~/.local/share/semio/norm-head-2026-12-26/before/<repo path>`
- Manifest (path, sha256 before, sha256 head, bytes, head origin, head time): `~/.local/share/semio/norm-head-2026-12-26/manifest.json`
- Copy of the manifest in this ticket: `./norm-update-2026-12-26.manifest.json`. No source copies are in the ticket.
- Every file in both trees was re-hashed after writing; 0 mismatches.

## 3. Why the hub put its old version back on 17 December 12:23 (what the journals prove)

Proven by the journal records (local replica of `origins/*/segments`, times CET):

- g1-m16 wrote 12 norm paths at 18:39:15–18:39:31, 17 December. Each record's `base` is the hub's version (`3055694e`, `b5cbb873`, …). g1-m16 edited the hub's version.
- The hub wrote 7 records at 12:23:46–12:23:47 for norm paths. Each one puts the hub's old sha, but its `base` is the g1-m16 sha (for example `3055694e` with base `1e02314d`).
- No hub journal record contains a g1-m16 sha (`1e02314d`, `6c66f7f9`, `74e6e94f`, `125d6174`). The hub never journaled the 18:39 batch.
- Hub journal window 12:24–12:28: 19 records, all under `🧰️framework`. The file times of the old versions (12:24–12:28 local) are consistent with these writes.
- Hub snapshot 16 December 03:38 holds the old shas; g1-m16 snapshot 18 December 03:34 holds the new ones.
- The hub's latest snapshot (26 December 03:44) holds the g1-m16 18:39 entries for all 12 paths, while the hub disk still holds the old content (re-read at 05:24 and again at 06:00). The store and the worktree on the hub disagree.

Inferred, not proven:

- The base field of the 12:23 records cannot be a sha that existed before 18:39. Either the hub's HLC or base is wrong, or the 12:23 records are a replay that carried a later base. The journal alone cannot say which.
- Plausible explanation: the hub restored its old worktree at 12:23 (for example a rollback), without the 18:39 change ever being applied to the hub's disk, and the store later took the g1-m16 entries without applying them. This is an inference.

## 4. Closure check

- References in the 883 head files: 5 `include_str!`/`include_bytes!`, 20 `#[path]` module declarations, 4 TS relative imports, 2 JSON file references. All 31 resolve to live norm paths in the store or the head. Nothing is missing.
- Caveat: this checks the store's norm paths, not the disk, and only norm-internal references.
- The fleet deletes no file the hub still holds on disk (see section 1).

## 5. Equality with g1-m11

- g1-m11 (compile worker): all 883 files equal the head sha256 (883/883, no deviation).
- Other norm files on g1-m11 against the hub: not checked. A full check of about 62k store entries needs per-directory listings; not done.

## 6. Removals (before → head), compared per content

Method: JSON compared structurally (arrays of objects with `id` matched by id; other arrays as multisets; keys by name). Rust, TS and SQL compared as multisets of trimmed lines, so moves and reformatting drop out.

JSON, 5 files with a removal or change:

- `🔣️hygienic-airflow.json`: one case changed `usage` `residential` → `residential_living` (value changed, no data removed).
- `third-party-v12-rows.json`: 1 unit string `m2` → `m^2`.
- `third-party-w3-rows.json`: 7 unit strings changed (`m2` → `m^2`, `W/m2` → `W/m^2`).
- `introduce-product/🔣️.diff.json`: the `products.inserted[1]` entry (`product.pr900`) differs in content from the hub's version. Not classified further.
- `add-selection-constraint/🔣️.diff.json`: the flat `removed` / `inserted` keys are replaced by `steps: [{inserted, removed}]`. A format change; the readers of this fixture must match the new shape. Not verified.

Rust, TS, SQL: 91 removed lines and 7 derive/attribute lines replaced by a superset.

- `keyed-row-sections/🦀️.rs`: 61 removed lines. The positional-diff struct is rewritten (`Self { … }`, `pub removed: Vec<usize>`, `pub inserted: …`). Not classified; needs review.
- `spec-trace/🦀️.rs`: 7 lines. Substring matching of check ids is replaced by selector matching (`matches_check_selector`), and the `Realisation::Check` variant changes meaning. Semantic change.
- `check-results/🦀️.rs`: 4 derive lines replaced (superset); no function removed.
- `ventilation/🦀️.rs`: 4 lines. Call sites refactored (`part_1::co2_above_outdoor_ppm`, `required_outdoor_air_for_method` argument list). Not verified.
- `quantities-clauses-and-text/🦀️.rs`: 3 derive lines replaced (superset).
- `catalogue/🦀️.rs` (panels): 3 test lines removed (a test function, a row lookup, an assertion on `tables[5]`). Test removed or rewritten; needs review.
- `edit-rules/🦀️.rs`: 3 import and call lines changed.
- `catalogue/🦀️.rs` (cases, en1990): 2 assert lines replaced. `results.len() == 1` becomes `issues + 1`, and the NotApplicable check moves to `results[issues]`. Intended behaviour change.
- `connections.rs`: 2 lines. `pub fn contains(id)` removed and the `SPECS` init replaced.
- `🧮️units/🦀️.rs`: 1 line (a `rows(…)` call changed).
- `update-renewables/🦀️.rs`: 1 import line changed.
- `mutations/unit/🦀️.rs`: 1 test record line changed (`PvMonthlyEvidence`).
- `localized-text-and-units/🦀️.rs`: 1 doc comment (`19 variants` replaced).
- `🗄️.sql` (vdi3805 sqlite snapshot): 1 `CREATE TABLE vdi3805_curve_unit` line changed. Column change not classified.
- `insert-bindings/🟦️.ts`: 2 lines removed (an expectation of `236` rows and a `string → ""` branch). Not classified.
- `demo-referential-integrity/🟦️.ts`: 2 lines removed (a doc comment and the `catalogueKeys` constant). The constant is removed; needs review.

Summary of counts by kind: JSON value changes 16 (incl. 8 unit strings); JSON key removals 2 (format change); JSON entries changed by content 1; Rust/TS/SQL removed or replaced lines 91; derive/attr replaced 7.

Not classified: `keyed-row-sections/🦀️.rs` (61 lines), `introduce-product/🔣️.diff.json` (entry content), `add-selection-constraint/🔣️.diff.json` (format), the 1 changed `vdi3805` SQL line, `insert-bindings/🟦️.ts`, `demo-referential-integrity/🟦️.ts`, and the panels test. The full removal lists are in the scratchpad (`fleetcheck/removals.json`, `fleetcheck/json-removals.json`), not in the ticket.

## 7. Not verified / open

- Two hub store paths differ from the g1-m16 snapshot and are outside the set: `view-camera.json` (hub-only, g1-m14 put, 25 December) and `export-pdf/🦀️.rs` (hub g1-m17 put, newer than the g1-m16 snapshot). Their disk state was not checked.
- `.git` objects appear in the hub manifest diff (15,324 paths). The rule says `.git` is never shared; this needs a check.
- The 12:23 base anomaly (section 3) is not resolved.
- Whether the Rust side accepts the new fixture fields (`airTreatmentEvidence`, `residential_living`) is not verified; the compile must decide.
- The `native_owned` and `RetireOwned`/`NativeReceive` derive definitions were not located (the background search was stopped).
