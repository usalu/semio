# From the first Rust run to green (23 Dec, from EN 1996)

EN 1996 needed two complete `test-small`, one golden run and two complete `test-large`. Five causes stood in between; you can look for all of them before your next run. Only tests and files were wrong in causes 1 to 4. Do not loosen a check to get past them.

Set once, from the repository root, with your folder name:

```bash
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996"
```

## 1. Old binary examples

**Symptom:** `missing field '…'`, or a pack that differs from its DSL. In EN 1996 this one cause made 5 of the 9 failures of the large run and one of the small run.

**Cause:** `🎒️.pack.semio` and `*.spr.semio` were written before the snapshot type got its latest field. Only the Rust writer can produce them.

**Search:** lists every binary file older than the snapshot type.

```bash
find "$N" \( -name '🎒️.pack.semio' -o -name '*.spr.semio' \) ! -newer "$(find "$N" -path '*🧬️schema/📸️snapshot/🦀️.rs' | head -1)"
```

The file time is only a hint: a type file can change without changing the format, and copying renews the time. Result on 23 December, about 06:15:

| Norm | Files listed |
|---|---|
| EN 1995 | 5 |
| EN 1992 | 4 |
| EN 1990, 1994, 1997, 1999 | 3 each |
| EN 1991, 1993, 1998, DIN EN 16798 | 2 each |
| DIN 4108, ISO 16757, EN 1996 | none |
| DIN V 18599, VDI 3805 | have no such files |

**Fix:**
1. Finish all changes to the DSL sources and the snapshot type first, otherwise you need the run twice.
2. Ask the coordinator for a golden run (`SEMIO_UPDATE_GOLDEN=1`, named tests only). Give only the test names, never `-p` or `--lib`: a narrowed package list rebuilds the framework. For EN 1996:
   `en1996 golden every_pack_and_json_twin_equals_the_dsl_document_of_its_example snapshot_asset_is_the_pack_print_of_the_dsl_document`
   The second name exists only in norms with a `.spr.semio`.
3. A golden run writes whatever the code produces, so a pass proves nothing yet. Compare the content with the DSL: inflate the sections and look for every id and number. Whole numbers may be stored as integers.
4. Copy the files from `~/norm-frozen` to live at once and check them with `cmp`. The next sync overwrites the frozen tree.

## 2. The test helper does not see insert and remove commands

**Symptom:** "command not found" for a row that inserts or removes something, although the window has it.

**Cause:** a control names its command in `action.name`, a row in `target.activation`; both have `args` beside it. The helper read only the first.

**Search:** a hit without `activation` on the same line or nearby is a finding.

```bash
grep -rnE 'get\("(action|activation)"\)|\["(action|activation)"\]' "$N" --include='*.rs' | grep '🧪️tests'
```

Found in EN 1995, 1996 and 1999, all three fixed. The other norms have no hit for this text; if a test of yours reads commands from the tree in another way, compare by hand.

**Fix:** copy `Command`, `gather` and `collect` from `✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs` of EN 1996.

## 3. The test looks at the window before the evaluation is done

**Symptom:** the text contains "Evaluating…" or `norm-checks.summary.pending` instead of check rows. It depends on load, so a pass on a quiet machine proves nothing.

**Cause:** one paint waits 16 ms (`PAINT_BUDGET`) for the live evaluation; larger documents need more.

**Search:** each hit whose test expects computed checks is a finding; tests of titles or languages may stay.

```bash
grep -rn 'context::render(' "$N" --include='*.rs' | grep '🧰️standard'
```

Every norm has one to three hits. EN 1993 to 1997 and EN 1999 already use `render_settled`; the other nine norms do not.

**Fix:** copy `is_pending` and `render_settled` from `✏️editor/🧪️tests/🔬️unit/🦀️.rs` of EN 1996 or EN 1997, use them in that test and also assert `!context::is_pending(&rendered)`. Without that line a test can pass on a window that never finishes.

## 4. The compliant example has no confirmed pass

**Symptom:** a rule like `summary.pass > 0` fails, although no check fails.

**Cause:** every row of the example cites a norm value that is not confirmed in print, so all are `unverifiedBasis`.

**Search:**

```bash
grep -rnE 'summary\.pass|CheckStatus::Pass' "$N" --include='*.rs' | grep '📚️examples'
```

Then count the statuses of your compliant example with the Python oracle.

**Fix (coordinator's decision, 23 December; it replaces "keep the rule and complete the example"):** while all values are unverified, an honest example cannot show a pass. `summary.pass > 0` could then only be met by a self-made row, such as a geometry check (section 6). Replace it. The test of the compliant example demands:

1. No failure. An input error is a failure too, so this covers it.
2. At least ten compared rows (`rated_utilisation()` is present), each citing a registry row.
3. Every `unverifiedBasis` row names one of its unverified values in its explanation, or it is open for a stated reason and has a remedy.
4. Every warning has a reason and a remedy.
5. The demand for a pass returns by itself: as soon as a compared row rests on confirmed values only, `summary.pass > 0` applies.

On 5: count rows whose cited values are **all** confirmed (`!check.unverified_basis()`). One confirmed value among several still leaves the row open, so "any cited value confirmed" would turn the test red without a fault.

- Never mark a norm value as confirmed for this test.
- Keep the second test, which states for the main rows: exact utilisation, `unverifiedBasis`, the open value cited, no input missing. It separates "waits for the printed standard" from "input forgotten".
- Do this before the golden run of cause 1 if the example's DSL changes.

Model: `compliant_example_dsl_asset_parses_and_keeps_its_promise` in `en1996-mutation-bounds-and-zero-labels.patch`. Not compiled yet.

## 5. SQLite accepts unknown choices

**Symptom:** none; no test failed. Our readers refused unknown values, the database did not (3 of 18 columns in EN 1996).

**Search:** compare the two numbers. If the second is smaller, look for the columns. An equal number is no proof: one line can hold several constraints, and other columns have some too.

```bash
grep -c '"enum"' "$(find "$N" -path '*🧬️schema/📸️snapshot/🔣️.json' | head -1)"
find "$N" -path '*sqlite*' -name '🗄️.sql' -exec cat {} + | grep -ciE '\bIN *\('
```

Smaller on 23 December: EN 1990 (11 and 8), EN 1992 (18 and 13), EN 1993 (43 and 27), EN 1994 (13 and 9), EN 1997 (15 and 14), EN 1998 (21 and 18), DIN EN 16798 (25 and 11).

**Fix:** `CHECK (… IN (…))` with the schema values, adjust `schemaBytes` in `🎛️semantic.json`, and copy the test `EN1996 every choice column is closed in the database itself`. It compares its column list with the schema, so a new choice field cannot be forgotten. Rust reads the same SQL file, so this belongs before a run or into the build pause.

## Smaller causes from the first small run

| Cause | Search |
|---|---|
| Trace selectors in capitals (`M-16`), check ids in small letters; the match is case-sensitive | `grep -rnE '"[A-Z]+-[0-9]+' "$N" --include='*.rs'` in the spec trace, compare with the real ids |
| A document named `-pass` had failing rows that the oracle did not cover | evaluate every `*pass*` and `*compliant*` document |
| A time limit made for release builds fails in debug | `grep -rn -e stays_interactive -e _budget "$N" --include='*.rs'`; test the content always, the time only in release, and add the test to the release list in `build-pause-order-2026-12-22.md`. Ignored is not passed |
| Mutation schemas allow 0 where the snapshot schema wants more than 0 | checked for all norms: 26 fields in EN 1996, 1 in EN 1992 (`newAxisDistance`), none elsewhere |

## Order that saves a run

1. Search for causes 2 to 5 and fix them, compliant example included.
2. `test-small`, then fix what is left.
3. Golden run, compare, copy to live.
4. `test-large`. It also contains the pack test, so `test-small` needs no repeat if only packs had failed there.

## 6. Limits without a source (from EN 1998, 23 December)

**Symptom:** none; the row simply shows `pass` or `fail`.

**Cause:** the program compares with a limit it derived itself, a limit of its calculation model, or a number fixed in the code without a registry entry.

**Search:** go through every place that builds a check and ask: which clause contains this limit, and which registry entry carries its number?

**Fix:**
- No limit in the standard: status `info`, without utilisation and limit.
- Limit of the calculation model: open with a reason; rows that depend on the model must not pass either.
- Check of the entered values: input error.
- Clause known, number only in the code: registry entry marked unverified (in the build pause).
- Requirement that does not exist: remove it.
- Never loosen a rule because an example loses its `pass`; complete the example.

**Reads patches (after the registry step; decided by the coordinator, 23 December):** values, statuses and utilisations stay the same, only source and citation change. There is one exception:
- A warning that cites an unverified row becomes `unverifiedBasis`, through the shared `judge_basis`. Do not leave the citation out to keep the warning.
- The explanation must still say in English and German that the recommended value is not met, with the value, the limit and the remedy. The utilisation and the remedy stay on the row.
- List these rows in the patch description and change their outcome rows in the same patch.
- Example: `unmet_recommendation` and the test `an_unmet_recommendation_on_an_unverified_row_says_so` in `en1990-reads.patch`.

## 7. Four causes of the first large run (from DIN V 18599, 23 December)

These causes made most of the 18 failures of `din18599-test-large-4`. One script finds them for your norm in a few seconds, without a build. Run it from the repository root:

```bash
bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/norm-pre-large-audit.ts" en1997
```

Without a name it reads all norms. It prints one line per finding, starting with `label`, `stack`, `arena` or `receipt`. Exit code 1 means that a label is missing. The other three kinds are places to read, not proven faults.

Result on 23 December, before any fix:

| Norm | 7.1 labels | 7.2 equal keys | 7.3 no arena owner | 7.4 edit asserted through the empty list |
|---|---|---|---|---|
| DIN EN 16798 | 185 | yes, two places | none | 1 |
| DIN V 18599 | 80 | yes | 1 | 5 |
| ISO 16757 | 29 | yes, one place | none | none |
| EN 1997 | 6 | none | none | none |
| EN 1992 | none | none | none | 2 |
| DIN 4108 | none | none | none | 1 |
| all others | none | none | none | none |

### 7.1 A mutation input has no label

**Symptom:** `labelMissing` or `optionLabelMissing` in `compiled_input_metadata_matches_all_native_schema_rows`, `history_edit_inputs_resolve` and the history shards.

**Cause:** a field was added to a schema without `x-semio-ui.label`, and the shared glossary `🔣️input-labels.json` does not know its name. Rust stops at the first gap of each schema, so one run shows only a part. The script uses the collecting reader of the framework (`mutationInputAudit`) and shows every field. It still names only the first unlabelled option of a choice, so repeat it until it is silent.

**Fix:** put the label at the field, usually in the snapshot schema, because the mutation schemas refer to it. The field of the mutation itself (`newFanSchedule`) needs its own label.

```json
"x-semio-ui": { "label": { "en": "Fan schedule", "de": "Ventilatorbetriebszeiten" }, "options": { "none": { "en": "None", "de": "Keine" } } }
```

`every_default_leaf_has_en_de_label` is a different table: add the field to `✏️editor/🏷️field-meta/🦀️.rs` as well. The script does not check that one.

### 7.2 Two neighbours have the same key

**Symptom:** `duplicate-key` while a window is rendered. This is a fault in the program, not in the test.

**Cause:** `render_text`, `stack` and `evidence_draft::render` return finished nodes without an id, and each gets the fallback key `#0`. Two of them in one `stack` collide.

**Search:** read the `stack` lines. A finding is a list with two or more of these nodes side by side. A tree, a drawing or a text editor has its own key.

- DIN EN 16798: `✏️editor/🦀️.rs:257` (`evidence`, `pressure`) and `airflow-evidence-draft.rs:130` (`pressure`, `wind`).
- ISO 16757: `🔍️type5-evidence/🦀️.rs:76` (`guidance`, `attestation`).

**Fix:** give each of these nodes a key of its own before stacking: `node.key = ui_text("…")?`. The cause sits in shared code; the coordinator decides whether `stack` numbers its children itself.

### 7.3 A test renders without an arena owner

**Symptom:** `UI arena has no accepting lifetime registration`.

**Search:** the `arena` lines. The script follows helper functions, also those in other test files of the norm.

**Fix:** first line of the test, or of its render helper:

```rust
let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
```

### 7.4 The mutation list of a dispatch is always empty

**Symptom:** `assert_eq!(saved.mutations.len(), 1)` finds 0, or `!result.mutations.is_empty()` fails, although the document changed.

**Cause:** a command now runs as a job. The dispatch returns only its receipt, with `mutations: Vec::new()`; the edit is published afterwards.

**Fix:** compare `app.snapshot()` before and after. For "exactly one edit", undo once and expect the old document. That is stricter than the count.

The opposite line, `assert!(result.mutations.is_empty())`, can never fail and so proves nothing. Every norm except EN 1999 and DIN 4108 has two of them, in `selected_check_id_is_a_config_only_edit` and `view_actions_never_emit_artifact_mutations_under_the_real_registry`. Compare the snapshot there too.

### 7.5 The scene budget test evaluates the whole document after every edit (from EN 1994)

**Symptom:** `a_drag_preview_stays_within_the_budget_on_a_large_document` fails in the scenario `commit`. In EN 1994, p95 was 21.2 s against the 8 s allowed in debug. The sign of this cause: one commit takes as long as the cold start (p50 12.7 s against 12.2 s).

**Cause:** the test calls the full evaluation after each edit. The editor and the viewer do not; they run only the check units the edit changes.

**Where to look:** `🎬️scene/🧪️tests/🔬️live/🦀️.rs`, the loop above `gate_scenario("<norm>", "commit", …)`. If it calls `report_of(&document)` or `evaluate(&document)`, it is affected. Found by reading on 23 December in EN 1990, 1991, 1992, 1993, 1995, 1996, 1997, 1998 and 1999. Whether a norm exceeds its budget depends on the size of its document: EN 1997 stays far below it (commit p95 0.7 to 1.1 s). The other five norms have no such file.

**Fix:** use the shared evaluation, and leave the budget as it is. `En1994Units` is the type named in `live_report!` of your norm; the test crate needs the crate that exports it.

```rust
let session = SharedEvaluation::<En1994Units>::new(document.clone());
session.report_for(&document, &CancelToken::never());
// in the loop, after the edit:
let report = session.report_for(&document, &CancelToken::never());
```

Both names come from `semio_s_plugin_norm_compliance::incremental_evaluation`. The first `report_for` is the cold evaluation and stays outside the measurement. EN 1994 also measures the evaluation alone, as `commit-evaluation`. The fix is in the live tree of EN 1994, not compiled or measured yet.
