# 🪢️ Reader chain: checkout snapshot and tree walk for g1-m02, m08, m11 and m20 (31 December, 18:25)

## Result (20:04)

Five stages in `~/.local/share/semio/`, to land in this order. After the 19:05 run steps 2, 4 and 5 changed. The joint check stage is `b795c0b2a0fb9bce` (33 files).

| # | Stage | Sum (first 16) | Files | `ownTextsAllowed` (12 characters, per Mac) |
|---|---|---|---|---|
| 1 | `a-changing-tree-is-read-again-over-readers-stage` | `bf7e3eeb0c38b7e6` | 7 | m02 `624bf84603fb` |
| 2 | `checkout-readers-of-m11-and-m20-stage` | `2de90db59e2878ae` | 14 | m02 `172dd5849309` `e59e1010d287` `0507f81e591e`; m08 `2730001681e3` `ff900fed6a14`; m11 `80bcacfb63ef`; m17 `d962bb78b028` |
| 3 | `a-step-reuses-only-the-same-files-over-readers-stage` | `c0578f5c25e98316` | 3 | m02 `0507f81e591e`; m08 `2730001681e3` `ff900fed6a14` `8188fd1b89d9`; m11 `d9b4de17f301`; m20 `b5d45361d7fd` |
| 4 | `m03-tool-private-key-capture-over-readers-stage` | `0e385b458e4de89b` | 8 | m02 `0507f81e591e`; m03 `6b27fd100209` `6eb6821dd8e1` `376746859502` `b5e330c0fcf2` `547cf1562b29`; m08 `2730001681e3`; m11 `d9b4de17f301` |
| 5 | `pairs-tree-visit-over-readers-stage` | `b5bec66e3ba171d8` | 5 | m02 `0507f81e591e`; m08 `2730001681e3`; m11 `d9b4de17f301` |

Fallback for step 1, not needed after the 19:05 run: `a-changing-tree-is-read-again-with-visit-over-readers-stage` `38291aab0a4ba41e`.

**What step 2 took in (19:40 to 19:50):** m02's `Settlement` definition; m17's `validateSnapshotCargoTopologyV1` with m17's own `topology.test.ts` and `topology.json` (found on g1-m17 while looking for importers); m11's proof brand and interface, **not** the member `stageProof` (differences, point 7). My cancellation cases are beside m17's test as `topology-cancel.test.ts`.

- `Settlement`: read in every copy at hand, no program reads it. It describes the `SnapshotLockSettlementV1` report that m02's driver stages (and the drivers on m05, m08, m20, m22) name as a type.
- Importers of the topology function on g1-m17: in `🏃️process` only the lock file and m17's test. The walks of `🔌️plugin` and the repo library did not finish (my ten-minute limit).
- Step 3 and m08's fixtures `8188fd1b`: all of it is in step 3 (equal as JSON, no row of its own); only m08 wrote the whole file in another layout.
- Step 4: line by line in `readers-chain-differences.md`, point 8. By decision the key is checked before the copy again, and once more on the copy (`copyCapturableFileV1`, `copy.test.ts`). Step 5 stands on the new step 4 (merged without a clash).

**Queued once:** step 2's `topology.test.ts` and `topology-cancel.test.ts` (`…c60c2bea-1798743117871`, on step 2) and step 4's `copy.test.ts` and private-key `🟦️.ts` (`readers-chain-CHECK-ONLY-stage-563361a0-1798743833553`, on the joint stage). No results yet.

g1-m17's `topology.test.ts` **needs cargo**. If the fence refuses it, `topology-cancel.test.ts` is the stand-in beside it: it gives `run` as an argument and covers a sound topology, a refused one and both cancellations.

`stageProof` stays out (differences, point 7). The walk for imported names over five Macs waits for the coordinator's word.

Differences between authors: `readers-chain-differences.md`.

Before landing: `python3 -I readers-chain-recheck.py --texts-only`. It now asks all 15 Macs for every file of the chain and reports a text of its own that is not listed. Run 19:52: 31 files, 15 of 15 answered, exit 0. Without `--texts-only` it also walks g1-m02, m08, m11, m17 and m20 for the imported names (not run).

## Own lines and where they are

| Mac, text | Where | Lines not word for word, and why |
|---|---|---|
| m02 checkout `0507f81e` | 5 | none |
| m02 checkout `29ac7a62` (older) | 5 | 2: import list and settler call, m02's `0507f81e` and live have newer forms |
| m02 lock settlement `172dd584` | 2 | none |
| m02 walk `624bf846` | 1 | 9: rewritten to take the drop and retry rules of the changing tree |
| m08 checkout `27300016` | 3 | none |
| m08 checkout `1761fd97` (older) | 3 | 2: the same two as m02's older text |
| m08 test `ff900fed` | 3 | none |
| m11 checkout `d9b4de17` | 2 | none |
| m11 checkout `542796e6` (older) | superseded | 26: the typed stage proof; m11's newer `d9b4de17` carries the form live has |
| m20 test `b5d45361` | 2 | none |
| the changing tree (stage, not a Mac) | 1 | 6: rewritten into m02's walk |

## Names the neighbours import

Read over each Mac's unsent files of 30 December with today's secured texts over them (m02 1177 files, m08 1085, m11 276, m20 625), relative imports of the changed modules: **no name is missing from the end state** (chain over live).

| Mac | Walk | Lock settlement | Checkout snapshot |
|---|---|---|---|
| m02 | 5, among them `visitObservedTreeV1` | 5, among them `SnapshotLockSettlementV1` | 18 |
| m08 | 5 | 4 | 26 |
| m11 | 5 | 5, among them `runSnapshotCargoCommandV1` | 14, among them `withExistingCheckoutFilesV1`, `RetainedCheckoutFileReaderV1`, `requireCheckoutStageV1` |
| m20 | 5 | 6, among them `scopedSnapshotLockSettlerV1` | 28, among them `readCheckoutSnapshotFileClaimsV1` |

## Doubts

1. **Reader.** Step 2 takes m11's present `withExistingCheckoutFilesV1`. The one in the LATER stage also checked the executable bit and waited for reads nobody awaited; m11's does neither.
2. **Walk.** Step 1's `visitChurningTree` was written by neither author. It stands only if the queued tests pass.
3. **Lock settlement.** m02's behaviour, by decision; the error now names the lockfiles not started.
4. **Stage proof type.** Live's `CheckoutSettlerV1` still has no `stageProof`; no step adds it.
5. **Hash bound.** Decided: 8 MiB stays, step 6 is out.
6. **Not in the chain:** `component-source/🟦️.ts` of m11 and m20 (a dev command; the name it needs is provided), m11's `renderer-source` test, and the private-key Python test is not queued.
7. **Not looked at:** imports by package alias, and files changed on a Mac after the secured copies (newest 18:14).
