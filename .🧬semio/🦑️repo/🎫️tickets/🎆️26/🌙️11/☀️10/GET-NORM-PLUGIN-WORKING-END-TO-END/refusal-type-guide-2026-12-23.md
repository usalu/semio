# Typed refusals: guide for the norm sessions (23 Dec)

The type is in live since 17:21. Convert when the coordinator says it is your turn; do not add rules to the shared table.

`Refusal { code, fields, en, de, kind }`, `kind`: `Open`, `NotApplicable`, `Unconfirmed`, `Exceeded` (compliance crate). `fields` are input keys of the entry; users see labels, never keys. Placeholders in a sentence, filled from the input vocabulary: `{label}` (labels of all `fields`), `{offers}` (choices of the first), `{unit}` (unit of the first).

| Say | Call |
|---|---|
| not entered | `Refusal::missing(key)` |
| one of these is needed | `Refusal::missing_any(&[..])` |
| outside limits | `Refusal::out_of_range(key, 1.0..=4.0)`, `(Bound::Excluded(0.0), Bound::Unbounded)` |
| value not offered | `Refusal::not_offered(key, value)` |
| valid but do not fit together | `Refusal::inconsistent(&[..])` |
| anything that says more | `Refusal::new(code, &[..], en, de)` |
| check not asked for | `Refusal::not_applicable(code, &[..], en, de)` |
| no confirmed rule: advice is to verify this part separately | `Refusal::unconfirmed(code, &[..], en, de)` |
| the calculation proves a failure (row fails, advice: enlarge or reduce) | `Refusal::exceeded(code, &[..], en, de)` |
| not a whole number | `Refusal::whole_number(key)` |

Name in `fields` only the input that failed. Take limits from the constant or registry row that decides, never type them. A trailing full stop is removed. No input to blame: leave `fields` empty, the row then advises on the case. An input the case carries but the entry does not list may be named: its label and remedy come from the vocabulary. German numbers in free sentences: `german_number(format_args!("{x:.2}"))`. EN 1993: the C93-34 to C93-36 rows discard the refusal today; show it with `refusal.row`.

`{value}` is what was entered, set with `.with_value(..)`. Never put typed text into the sentence with `format!`: it could be read as a placeholder. A list note such as "(one value per element)" is cut from labels. Quote with “..” in English and „..“ in German (the script converts straight quotes).

Also: `missing_all(&keys)` when every listed input is missing, `not_finite(key)`, `row_form(key, row, form)` for a row of a list input (`form` such as `r_e:r_t`).

## Examples

Formatted values. In `format!`, write the placeholder as `{{label}}`:
```rust
return Err(format!("unknown class {other}"));
return Err(Refusal::new("value.execution-class", &["class"], format!("The execution class {other} does not exist"), format!("Die Ausführungsklasse {other} gibt es nicht")));
```
Nested helper, one model used with different inputs. The caller passes the key:
```rust
fn positive(v: f64) -> Result<f64, String> { .. Err("Enter a positive value".into()) }
fn positive(key: &str, v: f64) -> Result<f64, Refusal> { .. Err(Refusal::out_of_range(key, (Bound::Excluded(0.0), Bound::Unbounded))) }
```
`?` across models. There is no `From<String>`, on purpose: the compiler shows every place. A crate without the compliance crate keeps its own typed error; map it where the keys are known:
```rust
let state = solve(&section)?;
let state = solve(&section).ok_or_else(|| Refusal::inconsistent(&["m_ed", "n_ed"]))?;
```
Several fields:
```rust
return Err("bar_y_m and bar_a_m2 must have equal non-zero length".into());
return Err(Refusal::new("series.bars-unequal", &short, format!("For bar {bar} this is missing: {{label}}"), format!("Bei Stab {bar} fehlt: {{label}}")));
```
The catalogue call site, and former `reason_copy` rows (they now get remedies too):
```rust
Err(reason) => vec![refused::<Cases>(base, e.id, Some(&case.id), &reason)],
Err(refusal) => vec![refusal.row::<Cases>(base, e.id, Some(&case.id))],
```
Text without a row: `refusal.copy::<Cases>(e.id)`. Without a catalogue entry there are no labels: write the full sentence yourself.

## Steps per norm
1. `Result<_, String>` to `Result<_, Refusal>` in your evaluators; `python3 rustB-refusal-apply.py <norm>-refusal-texts.json <🧬️schema folder> [--write]` replaces the literals; fix what the compiler lists.
2. Tests that read the reason text read `code` and `fields`.
3. Add the law: `semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<Cases>();` and the dev-dependency with `features = ["test-support"]`.

Pattern: `rustB-refusal-2-en1996.patch`. A field the vocabulary does not know fails a debug assertion.

## Draft format (one JSON array per norm, `<norm>-refusal-texts.json`)
```json
{"file": "🧮️evaluators/🦀️.rs", "line": 172, "old": "the literal today", "code": "input.out-of-range", "keys": ["xi_percent"], "en": "..", "de": "..", "kind": "notApplicable"}
```
`file`: any path suffix unique below `🧬️schema`. `line` is a hint. `keys` may hold `{key}` for a variable in scope. `kind` only when not applicable; `code` should be given (default `input.invalid`). For one literal at several places: `"sites": [{"file", "line"}]`. `"text"` is accepted for `"old"`.

## Order of installation (before the large runs, in `~/norm-frozen` terms)
1. `rustB-refusal-1-shared.patch`: adds the type and the law; old path untouched, so EN 1999, the DIN norms, VDI 3805 and ISO 16757 do not change. Its test `the_string_reason_table_is_gone` is red until step 3.
2. One norm at a time: EN 1996 by `rustB-refusal-2-en1996.patch`, then the others.
3. `rustB-refusal-3-remove-table.patch`: deletes the table, `refused`, `reason_copy`, `explain_reason`; keeps the German leak check.

## State and estimate
Not compiled (no cargo builds allowed). Checked: the three patches apply in order to the frozen copy, every changed file parses, `rustB-audit` on EN 1996 with the patches has 0 findings (it does not check types). The apply script dry run places 54 of 54 EN 1998 and 123 of 124 EN 1993 sites.

| Norm | Draft texts | Hand work | Size |
|---|---|---|---|
| EN 1996 | done | none, patch ready | ready |
| EN 1998 | 54, script places all | signatures (about 80), catalogue and `reason_copy` sites, tests | medium |
| EN 1993 | 116, script places 123 of 124 | signatures (about 70), 2 catalogue sites, `solve` must return the failing input, tests | large |
| EN 1990 | to draft (about 60 literals) | about 60 signatures, 7 call sites, document analyses without labels | large |
| EN 1991 | to draft (about 110) | about 35 signatures, many helpers | large |
| EN 1992 | to draft (about 40) | about 40 signatures, `Refusal::Undecided/Exceeded/Absent` in the registry wrap the new type | medium |
| EN 1995 | to draft (about 30) | about 60 signatures, own remedy code goes | medium |
| EN 1997 | to draft (about 55) | about 45 signatures, `gate` takes a `Refusal`, own remedy code goes | medium |
| ISO 16757 | not a table user | translate the typed error behind 7 `{err}` places | small, independent |
