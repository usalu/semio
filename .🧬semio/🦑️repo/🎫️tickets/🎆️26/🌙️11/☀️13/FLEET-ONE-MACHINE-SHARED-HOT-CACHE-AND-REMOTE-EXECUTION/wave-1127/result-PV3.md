ready: 8 stages HOLD-PV3 (LR2a, H448a11, FS2c, FX18g, WM1, H445A0p, H445Bd, CS1), 4 restaged (TC1m->TC1n, HR2a->HR2ab, FO1d->FO1e, H445A0o->H445A0p; the last one is also held), 26 others pass or are restaged-pass; precheck OK for all 37.

# PV3 (12/05 19:40): chain proof of the first 37 queue lines

## Method
- Boot overlay `boot-PV3` holds ST1's stage (`repo stage chain` is not live yet). Chain overlay `st-SW1-0e6601`, built by `stage chain SW1 --with <37 ids in dependency order> --queue --flight --keep-going`: 49 stages (12 in flight or ahead, then the 37), 970 files differ from live, 150 merged three-way, **19 conflicting (stage, file) pairs forced** (stage wins the hunk).
- Strict (no `--keep-going`) the chain is refused at the first stage: TC1m. `SW1`'s own chain (no `--with`) is only the 13 in-flight/own stages; the other 36 are not in SW1's `after`, so `--with` was needed.
- tsc: `landTypecheckV1` over the 319 `.ts` files of the 37 stages, on that overlay (and 1 listed file does not exist on the overlay: `🔌️providers/🧪️tests/port-declaration.test.ts`, a deletion).
- Tests: direct bun, `--timeout 120000`, pinned python 3.14.4, nice 15 through `proof-slot.sh`.
- The line merge of `repo stage chain` refuses some files that the refined (token) merge accepts. I replayed every forced pair with `precheck/refined_merge.py`: 4 files merge clean (image, checkout-test schema, texts, batch) and were patched into the overlay; the offload and selection-configuration refined merges produce **syntax errors** (real conflicts); the rest conflict under both merges.

## Real chain conflicts (at 17:25, with B160034 in flight)
| stage | file | against | hunk (staged/live lines) |
|---|---|---|---|
| TC1m | observation `🟨️.d.mts` | L2e (in flight: moves/duplicates `requirePinnedImplementationFactsV1`) | 179 (2/1) |
| SR2j | `🧾️closures/🟦️.ts` | GR2s2 (in flight: adds the `seal-retention` import line) | 22 (0/2) |
| H445Bd | `🐞️probes/🟦️.ts` | H440i (in flight) | 7 (2/2) |
| H448a11 | `🔬️gates/🟦️.ts` | TG4/H445A0o | 27 (2/1) |
| FX18g | `📒️baseline/🟦️.ts` | TG4 (both rewrite the verdict docstring and the unverified placement types) | 245 (1/1) |
| FS2c | `🧹️collector/🟦️.ts` | CS1 | 200 (6/9) |
| FS2c | `🚀️offload/🟦️.ts` | N5f (refined merge gives a syntax error) | |
| LR2a (`suites`) | `🎯️selection/📥️configuration/🟦️.ts` | SR2j (refined merge gives a syntax error; held through SR2j) | |
| WM1 | land `🟦️.ts` (import header), `🧬️schema/🔣️.json`, `🧭️flow/🟦️.ts` | H445A0o, TG2b | 1 (0/2), 249 (1/2), 19 (1/1) |

## Verdict per stage (queue ids at 17:25; tsc = stage-restricted over the 319 `.ts` files; tests = every touched test file, direct bun, `--timeout 120000`, pinned python)
Reds below were each compared with plain live. "live-red" means the same file is red on live too. Test reds on forced files are artifacts of the forced conflicts (the stage wins hunks of its predecessors), so I re-proved the front of the queue on small chains with 0 forced files.

| stage | tsc | tests | verdict |
|---|---|---|---|
| FX20 | ok | none | green; it landed first |
| TG1b, TG2b, TG4 | passed on their own chain (9 stages, 0 forced, 48 files); 55 errors in the big overlay are the forced FX18g hunks | 5/6 green on their chain; red: process suites (live-red) | green |
| OV1b | ok | 1/1 green | green |
| TC1m | 3 errors earlier fixed by PV2; now ok | 25 files, 4 live-red | **restaged as TC1n**: its observation `.d.mts` change conflicted with in-flight L2e and live already declares `requirePinnedImplementationFactsV1`; the file is dropped. TC1n started on the train at 19:33 |
| FO1d | ok after merge | 4 files, 2 live-red | **restaged as FO1e**: WC1b landed and changed the checkout-test schema (refined merge, base = live) |
| SR2j | ok (errors came from the L2e/GR2s2 conflicts, which no longer land) | 28 files, 20 live-red; format-stamps `implementation-edit` and `refusals` expect "Waiting N ms" and the old message site, which H445A0 later rewords | pass; note for H445A0p's lane: SR2j's two tests vs H445A0's new wait text |
| N5f | offload conflict with FS2c only | green | pass (held successors wait for GVF1b) |
| LR2a | selection-configuration refined merge against SR2j gives a **syntax error** | 3 cargo configuration tests would fail with it | **HOLD-PV3**: real chain conflict with SR2j in `selection/configuration/🟦️.ts` |
| H444d | ok | 1/1 green | pass |
| H445A0o | ok on its own chain (10 stages, 0 forced): 0 errors | **wait-notice test red** on its own chain with nothing else forced: it expects "bound by memory" and "next admission" in the typed wait line and no code in the chain writes them (RS59's word merge dropped it); live green (older test) | **restaged as H445A0p** (disk-watermark refined-merged onto live after batch B160034) and **HOLD-PV3** for the wait-notice red; attest, bench, upgrade, gate reds flaked or are live-red |
| H445A1e | ok | green | pass, waits for H445A0p |
| H445Bd | probes: ok once H440i is not in front | new law test `prose-waits`: 3 tests red on its own chain (prose waits remain in `resident/schema` 8, `import-gate/schema` 1, `test-file/texts` 2); no such test on live | **HOLD-PV3**: stage-caused, cleaning the three schemas is not a small change |
| H448a11 | forced `gates/🟦️.ts` hunk 27 | 1 live-red | **HOLD-PV3**: real conflict with TG4/H445A0 (line 27, 2 staged against 1 live line) |
| HR1c, JH1d | ok | green | pass |
| HR2a | **1 error**: `toEqual(ask(...))` with `ask` returning `unknown` (publication test line 67) | 5/5 green | **restaged as HR2ab**: cast to `readonly string[]` |
| SI1g | ok | 7 files; disk-recovery red is CS1's | pass |
| ST1, LT2b, FX7, FX9b, FS1, FX15, FS2a, SP1a, FX18, GVF1b, CB1b, CB2b, SL1, SW1 | ok in their own files | live-red only | pass; GVF1b waits for FX18g |
| FS2c | `offload/🟦️.ts` refined merge with N5f is a **syntax error**; collector hunk 200 (6/9) against CS1 | 1 live-red | **HOLD-PV3**: two real chain conflicts |
| CS1 | ok | `disk-recovery/tests`: "host disk recovery reclaims quiet same-volume snapshots": expected freedBytes 1, received 0 on **CS1's own chain**; live green. The snapshot orphan prune in `🔌️real` runs first and frees nothing that the existing test counts | **HOLD-PV3**: stage-caused; the test is also edited by H445A0 and SI1g |
| FX18g | `baseline/🟦️.ts` hunk 245 (1/1) against TG4 (both rewrite the verdict docstring and the unverified types) | the 12+4+3+1 baseline test failures in the big overlay all vanish on the TG chain | **HOLD-PV3**: real conflict with TG4 |
| WM1 | 3 forced files (land `🟦️.ts` import header, `schema`, `flow`) against H445A0 and TG2b | 1 live-red | **HOLD-PV3**: real chain conflict (WM1 itself brings the refined merge, so line merge decides until it lands) |

## Hand-off for the restage lanes (hold reasons with the exact hunk)
- FX18g: rebase `📒️baseline/🟦️.ts` on TG4's tree (queue it `after TG4`); expected to be a 1-line docstring conflict plus crash-handling lines.
- H448a11: rebase `🔬️gates/🟦️.ts` on TG4 and H445A0p's tree (hunk 27).
- WM1: import header of land `🟦️.ts` (H445A0 adds `WaitV1` imports), `🧬️schema/🔣️.json` line 249, `🧭️flow/🟦️.ts` line 19.
- FS2c: `🧹️collector/🟦️.ts` on CS1; `🚀️offload/🟦️.ts` on N5f (token merge is syntactically broken, resolve by hand).
- LR2a: `selection/📥️configuration/🟦️.ts` on SR2j's tree (queue `after SR2j`, already).
- H445A0p: add the "bound by <resource>" and "next admission" words to the typed wait line (see `🪧️wait-notice` test lines 66-71), or fix the test.
- H445Bd: clean the prose waits of `resident/schema`, `import-gate/schema`, `test-file/texts` or raise nothing: the law forbids ceilings that rise.
- CS1: make the existing disk-recovery case pass with the orphan prune (or update that test with the same change).

## Notes
- Strict `stage chain` refuses at TC1m because the line merge cannot take adjacent-line edits; precheck uses a refined merge. After B160034 (WC1b, H481g landed; L2e stale; GR2s2, TY1f, RR1 red) the L2e, GR2s2 and H440i conflicts disappeared, so SR2j and H445Bd are not held for them.
- `repo stage chain` quirks seen: (1) `after` columns that name a queue id differing from `stage.json` `id` (LR2a is `suites`, H444d is `stage-H444c`) are taken as landed; (2) a second `stage chain` of the same target while a first is still building says "already in use".
- Flaky or host-dependent, not counted: bench, attest, `gate`, `streaming`; `playground-engines` fails in any overlay (no git).
- No live file was touched. Plain-live test runs were read-only. Scratch: `/Users/ueli/semio-wave-sp/1205/PV3`. Overlays deleted.
