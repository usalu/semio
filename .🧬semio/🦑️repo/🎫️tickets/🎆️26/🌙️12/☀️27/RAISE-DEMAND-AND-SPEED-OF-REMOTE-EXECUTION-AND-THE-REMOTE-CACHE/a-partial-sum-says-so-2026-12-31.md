# A sum over a part of the origins says that it is partial (31 December 2026)

Two stages in `~/.local/share/semio/`. Nothing was run except syntax checks and the new `🐍️.py` alone.

| Stage | Files | Sum |
|---|---|---|
| `a-partial-sum-says-so-stage` | 10 | `2b0bc4e4fa4383ad5799550204af62498150562327f5b53a55cea07a4b463622` |
| `a-partial-sum-says-so-NATIVE-HOLD-stage` (after the first) | 6 | `fdfdc77981ebeca06135f897c26b3aab8c2523fabee72e72d86d16ac4ca0db8b` |

## Landing
- **With only the first stage live, the installed native `repo fleet status` shows the old text with the wrong sum.** No error and no refused table: the binary has its schema, texts and renderer compiled in, reads none of the changed files for this, and writes no `rates.partial`. The fix reaches the user only with both stages and a rebuilt `repo`.
- **The first stage is not free of native inputs.** `🧬️schema/🔣️.json` (compiled in by `📝️worker-report/📤️contract` and `📥️readers/🌍️fleet/📜️contract`) and `🧬️schema/🗜️runtime/🔣️.json` (`🗣️text`) must be in it: the TypeScript command validates against the closed schema and would refuse its own partial report without them. If no native input may land, neither stage can.
- The TypeScript reader lists the origins itself, so it marks a partial sum also with the native reader of an older binary.

## Where it happened
- Cut: `collectFleetFactsV1` (TS) and the native `context::collect` give `rates` 0.4 s in the summary and keep what the reader published so far.
- Printed: summary and detail text in `🟦️.ts` and `🖨️render/🦀️.rs`; `--json` from `🧮️aggregate` and `📇️summary`. `repo fleet status` is native, so both twins are changed.

## What changed
Paths under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/`.
- Schema: `RatesPartial {read, of, unreached[], noFigures[]}`, optional `partial` in facts, report and summary rates; message `rates.row.partial` (en, de). The message was added to the runtime subset by hand.
- `partial` is there exactly while an origin has no totals. `unreached`: not read before the reader ended. `noFigures`: read, but without rings or unreadable. With all read, text and JSON are as before.
- Text: each fleet figure line ends `(partial, 7 of 22 machines; 13 not reached, 2 without figures)` / `(Teilsumme, 7 von 22 Maschinen; 13 nicht erreicht, 2 ohne Zahlen)`. In `--detail` this replaces `(N machines)`.
- First stage: `🟦️.ts`, `📥️readers/🟦️.ts`, both schema files, new `📥️readers/🪟️rates/🧪️tests/{🔣️.json,🟦️.ts,🐍️.py}`, updated `🧪️tests/{🟦️.ts,🐍️.py}` and `📥️readers/🦀️native/🧪️tests/🔣️.json`.
- NATIVE HOLD: `📥️readers/🪟️rates`, `⌨️command/🚢️rates`, `🧮️aggregate`, `📇️summary`, `🖨️render` (all `🦀️.rs`) and the native frame `{"type":"origins"}` in the schema.
- Time limit and waiting are unchanged.

## Must be red on live
New `🟦️.ts`, first test, case "the reader is cut off after two of three machines": `expect(rates.partial??null).toEqual(row.partial)`. The second test (`--json` names the unread machines) must be red too.

## Tests to run
First stage, listed in `🗑️generated/partial-tests.txt`: `📥️readers/🪟️rates/🧪️tests/🟦️.ts`, `🧪️tests/🟦️.ts`, `🧪️tests/🗜️runtime/🟦️.ts`.

**`🧪️tests/🗜️runtime/🟦️.ts` is red on live already and stays red:** the checked-in subset lacks two reader limits and eight messages of the full schema (`dashboard.*`, `finding.missing-target*`). Not regenerated here, since that would carry unrelated native changes.

NATIVE HOLD: `🧪️tests/🟦️.ts` with `SEMIO_TEST_FLEET_READER` set to the rebuilt binary, and cargo check and tests of the fleet-status, readers and command crates. No Rust test of the new text was written.

## Not run
All of the above, type check, cargo. Rust is only parsed by rustfmt.

## Overlaps with unlanded stages (their base is live)
- `a-marked-machine-says-its-own-answer`: `🟦️.ts`, render, summary, schema, runtime
- `degraded-held`: `🟦️.ts`, render, schema
- `an-error-in-sending-has-its-own-name-NATIVE-HOLD`: schema, runtime
- `fleet-status-promotion-row`: summary
- `native-readers-yield-r2`: `📥️readers/🟦️.ts`
- `m02-bring-repo-library`: `🧪️tests/🟦️.ts`

Overlapping files are named for the two stages together. The hunks looked at are elsewhere, but whoever lands second must merge again. Older stages with a stale base also hold the test files.

## Order of reading
It always favours the same machines. Both readers take the origins in name order (TS one at a time, native four at a time), so the last names, `g1-server` among them, are the ones usually missing. Not changed.

## Doubts
- A directory in `v1/origins` that never has rings (g1-m09, g1-m19 today) makes every sum partial; it counts as "without figures". So does a ring lacking one of the counted ids.
- If the cut comes before the first machine, no rates are shown at all; only the failed source says why.
- Findings still read an unread machine's counter as 0. They are per machine, not sums.
- `Section::read`/`render` in `⌨️command/🚢️rates/🦀️.rs` seem to have no caller; they print sums and were left alone.
