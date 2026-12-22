# XLSX formula coverage (stage `formulas`, 2026-12-22)

Stage: `/private/tmp/claude-501/s/738254330466/scratchpad/formulas`. **Nothing is compiled or run in Rust.** `rustfmt` parses the staged files; fixture values with a `python` expression (24 of 25) were reproduced; registry, signatures and German labels are consistent. Source: effective tree (`stage-full` copies where they exist).

## 1. Registry against Microsoft's alphabetical list

<https://support.microsoft.com/en-us/office/excel-functions-alphabetical-b3944572-255d-4efb-bb96-c6d90033e188>. Names A–LET were read verbatim, LINEST–ZTEST through a summarizing fetch; 522 names in total. Every registry name is on it.

| | before | with stage |
|---|---|---|
| present | 487 | 495 |
| missing | 35 | 27 |

Added: `DOLLAR`, `LENB`, `LEFTB`, `MIDB`, `REPLACEB`, `RIGHTB`, `FINDB`, `SEARCHB` (single-byte behaviour, which Microsoft documents for non-DBCS languages; `DOLLAR` is en-US, the engine has no locale).

### Still missing

Today an unknown name is `Unsupported`: an unchanged cache is kept, a cache whose dependencies changed is cleared, a new formula gets none.

| Function | Offline? | What it should return |
|---|---|---|
| `TODAY`, `NOW`, `RAND`, `RANDBETWEEN`, `RANDARRAY` | yes, with a host clock and seed | see design A |
| `GETPIVOTDATA` | yes, needs a pivot model the snapshot lacks | keep cache |
| `FORECAST.ETS`, `.CONFINT`, `.SEASONALITY` | yes, but Microsoft does not publish the exact AAA algorithm | keep cache; not implemented without an exact oracle |
| `INFO` | host (version, directory, mode) | host service, else keep cache |
| `PHONETIC` | needs phonetic runs from shared strings | keep cache |
| `CUBEKPIMEMBER`, `CUBEMEMBER`, `CUBEMEMBERPROPERTY`, `CUBERANKEDMEMBER`, `CUBESET`, `CUBESETCOUNT`, `CUBEVALUE` | no (OLAP connection) | keep cache; without one `#N/A` |
| `WEBSERVICE`, `STOCKHISTORY`, `RTD`, `IMAGE`, `TRANSLATE`, `DETECTLANGUAGE`, `FIELDVALUE` | no (network, linked data) | keep cache; without one the function's own error (`#VALUE!`, `#BLOCKED!`, `#CONNECT!`, `#FIELD!`; the last three are not in `ERROR_LITERALS`) |
| `CALL`, `REGISTER.ID` | native code | never execute; keep cache |

The "without a cache" values are a proposal, not implemented and not verified against Excel.

### Registered but returning errors or keeping the cache for legitimate input

Every registry name is dispatched; none returns a constant in place of a result. Partial coverage, most used first:

- `SUBTOTAL`: authored constants only, kinds 1, 9, 101, 109. `SUBTOTAL(9,A1:A10)` is `Unsupported`. Correct support needs hidden and filtered rows, which the calculation workbook does not carry. **Largest gap.**
- `INDEX` with row or column 0, or a 3D area: `Unsupported`.
- `TEXT`: only canonical formats. `FIXED`/`DOLLAR`: more than 9 decimals `Unsupported`.
- `AGGREGATE`: options 4 and 6, operations 1–12.
- `XLOOKUP`/`MATCH` families: `Unsupported` over array-formula areas; `XLOOKUP` returning a row or column (not one cell) `Unsupported`.
- `LARGE`/`SMALL`: a computed or 3D array is `Unsupported`.
- `DATE*`, `VALUE`: ambiguous `1/2/2020` style text is `Unsupported` (no locale).
- A shaped function (`FILTER`, `SEQUENCE`, …) as a whole scalar formula has no value; it needs array metadata.

Arguments: the handlers inspected check arity; no handler was found that drops an argument. This was a sample of the handler heads, not a proof for all 495.

## 2. Engine rules

### Wrong, fixed in this stage

| Minimal formula | Expected (source) | Before |
|---|---|---|
| `B2: =A1:A3*2`, `=Amounts+1`, `=_xlfn.SINGLE(A1:A3)` | row's cell ([implicit intersection](https://support.microsoft.com/en-us/office/implicit-intersection-operator-ce3be07b-0101-4450-a24e-c1c999be2b34)) | `#VALUE!`, `SINGLE` unknown |
| `=(1/3)&""` | `0.333333333333333` ([15 digits](https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3)) | 16–17 digits |
| `=-D1&""` (D1 blank) | `0` | `-0` |
| `=VALUE("$1,000")`, `="1,000"+1` | 1000, 1001 ([VALUE](https://support.microsoft.com/en-us/office/value-function-257d0108-07dc-437d-ae1c-bc2d3953d8c2)) | `Unsupported`, `#VALUE!` |
| `=VALUE("16:48:00")-VALUE("12:00:00")` | 0.2 (same) | `Unsupported` |
| `=YEAR("2008-07-05")` | 2008 | `Unsupported` |
| `=IFS(0,"a",2,"b")` | `b` ([IFS](https://support.microsoft.com/en-us/office/ifs-function-36329a26-37b2-467c-972b-4a39bd951d45)) | `#VALUE!` |
| reverse chain through `INDEX`/lookups, thousands long | no crash | unbounded native recursion |
| chain through defined names | calculated | native recursion, unbounded outside draft preview |

Intersection applies to ranges and range names that are operands of operators at the top of a scalar cell formula, and to `SINGLE`. Ranges inside function arguments are untouched on purpose: many functions still evaluate array arguments through the scalar path, where intersecting would turn today's `#VALUE!` into a silently wrong number (`SUMPRODUCT((MONTH(A1:A9)=1)*B1:B9)`). So `=ABS(A1:A3)` still gives `#VALUE!` where Excel intersects.

Native nesting of formula evaluations is now capped at 32 (deeper is `Unsupported`, not memoized, so later cells still calculate), and defined-name nesting at 64. A name standing for one plain absolute reference is prepared iteratively. Regression risk: a reverse chain reached only through `LET` bindings or unprepared branches that worked at depth 33+ now stays uncalculated.

### Wrong or absent, not changed

| Rule | Minimal formula | Expected | Now | Note |
|---|---|---|---|---|
| 15-digit comparison | `=0.1+0.2=0.3` | `TRUE` | `FALSE` | from product knowledge; no Microsoft statement found that fixes the rule for comparisons |
| Exponent spelling | `=1E+21&""` | `1E+21` | all digits | thresholds unsourced |
| Date text in arithmetic | `="2020-01-01"+1` | 43832 | `#VALUE!` | coercion has no date system there |
| Intersection operator | `=SUM(A1:B2 B1:C2)`, `#NULL!` | overlap sum | unparsed | parser |
| Union | `=SUM((A1,C1))` | sum of both | unparsed | parser |
| Range of expressions | `=SUM(A1:INDEX(A:A,3))` | sum | unparsed | parser |
| `@` typed | `=@A1:A3` | intersection | unparsed | files store `_xlfn.SINGLE`, which now works |
| Structured references | `=SUM(Table1[Amount])` | sum | unparsed | workbook has no table model |
| R1C1 entry | `=R[-1]C` | relative cell | a name | `INDIRECT(…,FALSE)` and `ADDRESS` do support R1C1 |
| Circular references | `A1: =A1+1` | warning, 0 or last value | cache cleared or kept | design B |
| Iterative calculation | `calcPr iterate="1"` | iterates (100, 0.001) | not read | design B |
| Newer error values | cached `#FIELD!`, `#BLOCKED!`, `#CONNECT!`, `#BUSY!`, `#UNKNOWN!`, `#GETTING_DATA` | propagate | `Unsupported` | |

Correct by reading: unary minus before `^`, left-associative `^`, `%`, `&` and comparison levels, left-first error propagation, blank in arithmetic and comparisons, number < text < logical, text and booleans in references ignored by aggregates, both date systems with the 1900 leap day, whole rows and columns, cross-sheet and 3D references, `OFFSET`/`INDIRECT` treated as never cache-stable.

The six suspicions in `calculation-review-2026-12-22.md` are unchanged (no source obtained).

### Gaps the localized-entry work (stage `data-safety`) would need

The public parser interface is unchanged. `parse_formula` returns `Option<Expr>` with no error position or reason; there are no token spans (needed to translate names in place) and no `Expr` to text writer; `;` argument and row separators and decimal commas are not accepted; unknown function names parse and are only `Unsupported` at evaluation (Excel: `#NAME?`).

## 3. Designs for what is left

**A. Volatile functions.** A `XlsxCalculationEnvironment { now_serial: f64, seed: u64 }` given to the cursor by the command that recalculates, so the values are event data and replay is deterministic; random values derive from (seed, sheet, row, col, call index). Registry gets no `stableCache` for them. Without an environment they stay `Unsupported`. Touches the cursor constructor and the editor mutation callers.

**B. Cycles and iteration.** The chain already detects cycles (`visiting`). Surface them as their own `Fail::Circular` with the cell list for a warning; read `calcPr` into the calculation workbook; with `iterate`, evaluate the strongly connected cells repeatedly from their caches until the largest change is ≤ `iterateDelta` or `iterateCount` is reached.

**C. Remaining recursion (lookups, `LAMBDA`, array formulas).** Demand-driven restart: `formula_value` on an unclaimed formula cell returns `Fail::Pending(position)`; the chain driver pushes that cell as a frame and re-evaluates the parent afterwards. It must not be swallowed by `IFERROR`/`ISERROR`, not be memoized, and the loops that currently `continue` over errors (lookups, `COUNT`) must pass it through. That replaces the depth cap and most of the preparation rules. `LAMBDA` recursion is already bounded by `lambda_depth`; array formulas read other groups from caches.

## 4. Files, merge, verification

Under `B/🧬️schema/🧮️calculation`:

- Based on the `stage-full` copy (**merge with stage-full**): `🦀️.rs`, `dependency-chain.rs`.
- From the live tree: `text-format.rs`, `🔤️text/value-number.rs`, `🕰️date-time/🦀️.rs`, `🕰️date-time/parse-text.rs`, `🎛️functions/🔣️.json`, `🎛️functions/signatures.json`, `📦️packages/🦀️rust/Cargo.toml`.
- New: `🧪️tests/🔬️unit/formula-semantics.rs` and `formula-semantics.json`.

`stage.json` records the live hashes of `🦀️.rs` and `dependency-chain.rs` (the same bases `stage-full` uses), so land `stage-full` first and then three-way merge (`--rebase`). The vocabulary crate and the calculation unit test file are not touched. No path overlaps `data-safety` at the time of writing (it had no staged tree yet).

| Package | Target |
|---|---|
| `semio-s-artifact-stdio-xlsx-base-calculation` | `--test formula_semantics_laws` (new), `--test calculation_laws`, `--test array_calculation_laws`, `--test text_format_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base` | `--test formula_mutation_laws`, `--test mutation_laws`, `--test editor_laws` |

Also `bun test` of `formula-signature.test.ts` (renderer) and `🎛️functions/🧪️tests/registry.test.ts` after landing; they read the live catalogues and were not run against the stage.

## 5. Designs A and B, implemented in the same stage (2026-12-22, second pass)

Still uncompiled. `rustfmt` parses the staged files; catalogues are consistent (500 functions); clock and iteration fixture values were reproduced in Python. Coverage is now **500 of 522, 22 missing** (`TODAY`, `NOW`, `RAND`, `RANDBETWEEN`, `RANDARRAY` added). This section supersedes designs A, B, C and the depth cap in sections 2 and 3.

### Deep chains: now iterative

The 32-formula limit no longer leaves cells uncalculated. A reference found deeper than 32 is recorded, evaluated from an empty stack by a driver (`environment.rs`, `drive`), and its readers are then evaluated again; nothing computed in between is memoized. This was chosen over a "not calculated" state because it covers `LET`, unprepared branches and lookups without any user-visible gap, costs about two evaluations per affected cell, and needs no change in the function handlers. Laws: 200-link chains through `LET`/`IF`, `INDEX` and names all reach 200. The only remaining cap is 64 nested defined names (names referring to names).

### A. Volatile functions

- **Event data:** the computed values. The environment (`local_time`, from which the random seed is derived) is planner input only; mutations carry the results, so apply, undo, replay and other copies never read a clock. No mutation schema changed.
- **When issued:** only by the explicit command `recalculate` (F9). Not on open (that would write events by looking at a file). Not on edits, because edit commands carry no clock today (gap below).
- **Without a clock:** a volatile formula keeps its stored cache, its readers use that cache, and nothing is written. A formula that has no cache stays without one and the workbook is marked `fullCalcOnLoad`. Array groups behave the same.
- **Source of the time:** the command argument `localTime` (ISO 8601 local date and time, no zone), to be filled by the host that dispatches the command from its own clock and time zone. The plugin reads no clock: `default_now_ms` is monotonic and the guest has no time zone.

**Open wiring, outside this stage:** no host sends `localTime` yet. Until the shell adds it (and `locale`) to the `recalculate` action, F9 recalculates everything else but volatile values do not change, and a newly typed `=TODAY()` has no value. For edits to issue an environment as Excel does, the edit commands need the same argument. Treat this as a release blocker for the volatile functions.

Also: typing `=RANDARRAY(…)` as a new dynamic array is refused by the spill planner without a clock.

### B. Circular references and iteration

- Cycle members are recorded from the evaluation path (also across driver restarts) and spelled `Sheet1!A1`.
- `calcPr` `iterate`, `iterateCount` (default 100), `iterateDelta` (default 0.001) are read from the workbook part on every recalculation; members are swept in sheet, row, column order from their stored caches until the largest change is within the delta. Count is capped at 32767; one iteration run is one blocking step (no progress or cancellation inside it).
- **Message:** `Effect::Notify`, "Circular reference: …" / "Zirkelbezug: …" (first 8 cells and the number of others), from cell entry, array formula edit and F9. The cell-edit path has no session locale, so it shows both languages. No message when iteration is on. Sheet operations and paste do not report. That effects pass the artifact-lane publication was read in the publication code, not run.
- **Saved and loaded:** `calcPr` stays in the workbook XML; nothing rewrites those attributes (by reading; no round-trip law added). There is no UI to change them.

### Merge and verification

Files also changed by other stages: `stage-full` (`C/🦀️.rs`, `dependency-chain.rs`, the three editors; my copies start from it), `performance` (`C/🦀️.rs`, `cursor.rs`, `draft-preview`, recalculation, base editor; it adds its own `Calc.settled` field next to my `state`), `data-safety` (recalculation). Registrations: `Z/formulas/registration.md`.

Targets in addition to section 4: `semio-s-artifact-stdio-xlsx-base-commands`, `semio-s-artifact-stdio-xlsx-base` `--test editor_laws` and `--test mounted_store`, and the strict and transitional editor crates. The command roster may be asserted by editor fixtures (`workbook-commands.json`, `shell-commands` laws); I did not update or run them.
