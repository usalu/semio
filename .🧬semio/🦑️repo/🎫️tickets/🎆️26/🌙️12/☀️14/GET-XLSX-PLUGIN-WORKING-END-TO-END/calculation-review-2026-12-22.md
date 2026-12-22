# XLSX calculation / mutation review, 2026-12-22

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`, `C` = `B/🧬️schema/🧮️calculation`.

**All Rust edits are uncompiled** (build slots were in use).

## Defects fixed

| # | Defect | Fix | Failing fixture case |
|---|--------|-----|----------------------|
| 1 | `VALUE` written but not mod-declared or dispatched | `C/🔤️text/🦀️.rs:13,26`; match arm `C/🦀️.rs:962` | `value-number-fixture.json`, test `C/🧪️tests/🔬️unit/🦀️.rs:1218` |
| 2 | `SUBTOTAL` (constants) written but not wired | `C/📈️statistics/🦀️.rs:6`; `C/🦀️.rs:798` | `subtotal-scalar-fixture.json`, same test |
| 3 | `PIVOTBY` written but not wired; eta reducer only known for `GROUPBY` | `C/📋️array-calculation/shape.rs:15,19,82`; `C/🦀️.rs:995,999`; `C/dependency-chain.rs`; `C/📋️array-calculation/🦀️.rs` | `pivotby.json`, test `C/🧪️tests/🔬️unit/🦀️.rs:1233` |
| 4 | `PIVOTBY` descending sort indexed out of bounds (panic) | `C/📋️array-calculation/pivotby.rs:76,77` | new descending case in `pivotby.json` |
| 5 | `PIVOTBY` lacked `_xlfn.` storage prefix and eta storage pair | `📦️storage/future-functions.txt`, `eta-references.json` | `eta-references.json` |
| 6 | The three functions were missing from the catalog, signatures and German labels | `C/🎛️functions/{🔣️.json,signatures.json,signature-labels.json}` | `formula-signature.test.ts`, registry test |
| 7 | Unit test file used `plan_spill`/`XlsxSpillPlan` without import (compile error) | `C/🧪️tests/🔬️unit/🦀️.rs:1` | n/a |
| 8 | `🧬️dynamic-array-metadata.json` registered in no test; dynamic metadata reuse/append/undo untested | `B/🧬️schema/🧬️mutations/🧪️tests/🔬️array-laws/🦀️.rs:206` | the fixture itself (not known to fail) |

Checks run: `formula-signature.test.ts` (16), functions `registry.test.ts` (1), `format-fixtures.test.ts` (1) pass. pandas reproduced all 7 `pivotby.json` cases. A stdlib XML script confirmed the expected indices in the metadata fixture. No Cargo run.

No `todo!`/`unimplemented!` found; every other new `.rs` file is mod-declared.

## Suspected, unproven, not changed
Excel behaviour below is from memory; verify in real Excel before changing any expected value.

1. `VALUE(TRUE())` returns 1 (fixture cites LibreOffice); Excel likely returns `#VALUE!`.
2. `ADDRESS` with a sheet name always quotes (`'Sheet1'!$AB$3`, `🔎️lookup.json` D14); Excel likely omits quotes.
3. `YEARFRAC` basis 0 shares the DAYS360 US rule (`C/🕰️date-time/interval.rs`): an end-of-February end date becomes day 31. `YEARFRAC(2021-01-01,2021-02-28,0)` gives 60/360; Excel likely 57/360. Also affects security functions.
4. `SUMIF`/`SUMIFS` count booleans in the sum range (`C/🔎️criteria/aggregates.rs`); Excel may ignore them.
5. `BITLSHIFT(1,48)` expects 281474976710656 in the engineering fixture; Excel likely `#NUM!` above 2^48-1.
6. Undo of a dynamic-array creation is a `SetArrayAnchor` carrying metadata; `array_anchor_fields` returns `None` for it (`🧮️set-array-anchor/🦀️.rs`), so `🧳️retained-store/array-anchor-source.rs` would fault. The mounted-store path for undoing an automatic spill needs a test.

## Known limits (deliberate)
`SUBTOTAL` accepts authored constants only, kinds 1, 9, 101, 109; references (so hidden rows and nested `SUBTOTAL`) are `Unsupported` and keep the cache. `AGGREGATE` supports options 4 and 6, operations 1–12. Automatic spill refuses sheets with merged cells.

## Missing third-party oracle
No formula-recalculation fixture has a committed generator script that reproduces its values, except as noted: `📚️sheet-span.json` names OpenPyXL tokenization plus Python aggregation. Everything else in `🧮️formula-recalculation` (lookup, criteria, sums, averages, date/time, coupons, odd-period, accrint, amortization, maturity, yield, euroconvert, regression, statistics, matrix, complex, database, lambda, array shaping, groupby, pivotby, filterxml, information), plus `📊️distributions.json`, `📊️bessel.json`, `📊️variance-tests.json`, `value-number`, `subtotal-scalar`, `ets` and the metadata fixture, has at most a textual claim. `.venv` has numpy, scipy, pandas and openpyxl, enough to script distributions, Bessel, tests, matrix, regression, groupby and pivotby; financial and Excel-specific text/date behaviour has no installed oracle.

Python oracles that do exist cover general chain, viewport index, relationship base, worksheet pin, workbook formulas, range cache and array selection.

## Not reviewed in depth
Bessel, the second half of distributions, value-to-text/char-code/text-format, lambda internals, editor diffs, number-format canonical, draft-preview literal and cursor diffs.

## Cargo targets
- `semio-s-artifact-stdio-xlsx-base-calculation`: `calculation_laws`, `array_calculation_laws`, `text_format_laws`, `--lib`
- `semio-s-artifact-stdio-xlsx-base`: `array_mutation_laws` (new test), `mutation_laws`, `formula_mutation_laws`, `editor_laws`, `mounted_store`, `canonical_save_laws`
- `semio-s-artifact-stdio-xlsx-base-vocabulary`: storage notation tests
