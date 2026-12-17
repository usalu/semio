# PDF unit peaks: the crates are not heavy, their learned peaks are poisoned (2026-12-15)

## Result in one paragraph
Splitting the generated PDF crates is the wrong fix and was not done. `semio_s_artifact_stdio_pdf_{schema_3,inferences,lifter,mut_base_4,mut_base_6,mut_base_7}` need 0.13 to 0.6 GB of rustc memory, not 3.2 to 4.0 GB. The 3.2 to 4.0 GB figures are rows of the local learned-peak ledger that were recorded on 2026-12-14 (03:26 to 05:26) while the host was swapping. Every `stdio-pdf` unit of those passes carries the same 3.0 to 3.9 GB value, including crates of 4 to 30 source lines. The broker then predicts 1.15 x that value, never gets room to run the unit, and so never records a corrected row.

## How these crates are produced
- They are the output of the path-preserving carve planner `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree` (`🗺️plan/🧮️pack`, `🏗️crate-drafts`). `schema-N`, `mut-base-N` and `lifter` are numbered or named groups of mounted declarations. Each crate is a mirror root (`🦀️.rs`) with `#[path]` mounts of files that stay in place.
- The size policy is `CRATE_TARGET_BUDGET` 28 files / 230000 bytes / 3500 lines and `CRATE_HARD_BUDGET` 32 / 262144 / 4000 in `🗺️plan/💰️budget/🟦️.ts`. It bounds source size, not compile memory. There is no JSON shard-count policy.
- The memory ceilings live in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json` (16g class: library unit 1536 MB, `carving` list, `families`). None of the six units is listed there, and none exceeds the library budget when measured.

## Evidence
1. Direct measurement of the lifter check (`rustc --emit=dep-info,metadata`, the exact command line of the refused unit, nightly-2026-07-20, deps already built): max resident 219 MB with `-Z threads=1`, 299 MB with `-Z threads=0`; `phys_footprint` sampled every 5 ms (the broker's charged measure): 75 MB and 154 MB. Files: `🗑️generated/r0115/split/measure.py`, `footprint.py`, `measure-direct.txt`.
2. Ledger `.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl`, rows per unit in MB (oldest first; the 2.6 to 3.5 GB values are the poisoned ones):

| unit | rows (MB) |
|---|---|
| pdf-schema-3 | 165 464 464 **2701 2651 2809** 463 463 464 **2807** 464 **2695** 464 **2810** 164 464 **2664** 464 **2626** 164 164 |
| pdf-inferences | 242 600 **3366** 600 600 599 **3364** 600 **3360** 241 600 **3192** 241 241 |
| pdf-lifter | 220 583 **3392** 585 585 **3267** 585 **3478** |
| pdf-mut-base-4 | 251 561 **3344** 603 604 **3463** 604 **3464** 250 250 |
| pdf-mut-base-6 | 134 439 **3174** 446 478 **3371** 478 **3368** 133 133 |
| pdf-mut-base-7 | 137 483 **3375** 483 483 **3371** 483 **3374** 136 136 |

3. 130 rows above 3 GB exist in that ledger, all from 2026-12-14 03:26 to 05:25, almost all `stdio-pdf` units, independent of size (`pdf-editor-document` 5 lines: 3348 MB; `pdf-page-tree` 29 lines: 3173 MB). The value rises with the pass time from about 3.0 to 3.9 GB. That is host-level charge (compressed and swapped pages, `ri_phys_footprint`; see `☀️17/MIT-BESTAND-DEMONSTRATOR-CDN-REDEPLOY-READINESS/🔬️darwin-compiler-physical-charge.md`: 395 MB resident charged as 5.2 GB), not unit memory.
4. Why it sticks: `predictPeakBytesV1` = 1.15 x p95 of the last 8 rows after dropping rows more than 1.5 x the newest row. A unit whose newest row is poisoned (lifter 3478, mut-base-8/9 3770, mut-family-6/7/8, mut-vt) predicts 3.9 to 4.1 GB. The host offers 2 to 5 GB above its floor, so the unit waits 120 s, tempfails and is never re-measured.

## What I changed
- No source, generator, policy or schema file. No crate was split.
- Learned data, not source: `.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl` (machine-local cache). Script `🗑️generated/r0115/split/purge-poisoned-peaks.py` removed the 209 rows with `stdio-pdf` in the key, peak above 2000 MB and wall time under 20 s (the genuinely heavy `viewer` 45 s and `pdf17-editor-test-harness` 43 s rows stay). Backup of the full file before: `🗑️generated/r0115/split/units-darwin-arm64.before.jsonl`. Without those rows the units fall back to their remaining rows (0.13 to 0.6 GB) or the cold estimate, so they are admitted and re-measured.

## Measured unit peaks (MB)
| unit | before (predicted need, ledger) | after |
|---|---|---|
| schema_3 | 3186 (ledger p95 x 1.15) | newest rows 164, history max 464 |
| inferences | 3868 | newest 241, max 600 |
| lifter | 3966 | direct 219 to 299 (rss), 75 to 154 (footprint) |
| mut_base_4 | about 3.9 GB | newest 250, max 604 |
| mut_base_6 | about 3.9 GB | newest 133, max 478 |
| mut_base_7 | about 3.9 GB | newest 136, max 483 |

## Not fixed at the source (needs a decision in the admission code)
The recorded peak is `max(peakRss, largest charged sample)` (`unitPeakBytesV1`). That is right for a real compressed compiler (cad final: 2198 MB resident, 8036 MB charged) but lets a swapping host stamp 3 GB onto a 40-line crate, and the stamp can never be corrected by a run. Suggested law, with a test and a Python oracle like `🧪️tests/🗜️charged-peak`: store the resident peak next to the charged one in `ObservationV1`, and let a charged value above N x the resident peak (N about 4) count at most as the resident peak times N when the pass was frozen by the warden or swap, or expire a row after it caused a tempfail of a unit that fits its class budget. I did not change the broker here: it is shared by the whole fleet and the edit needs its own ticket and tests.

## Check result
See the end of this file.

### Check after the ledger repair (`🗑️generated/r0115/check5.log`, `check6.log`)
Both runs ended with exit 2 before any unit was compiled: the capacity gate refused cargo itself ("needs at least 1664 MB of free memory, but ... only 884 MB above its 3276 MB floor"; holders: Claude 2819 MB, fleet replica 2436 MB). No `error[E...]` and no unit refusal for the six units appeared, so whether the check passes them is not yet proven. Re-run when about 5 GB are free:
`timeout 7200 repo cargo --configuration=prototype --store=shared -- check -p semio-hub-stdio-pdf-component --lib --message-format short`
