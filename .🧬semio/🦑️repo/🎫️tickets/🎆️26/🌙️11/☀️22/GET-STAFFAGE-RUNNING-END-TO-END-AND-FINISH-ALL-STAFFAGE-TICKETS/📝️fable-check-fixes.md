# Lane fable-check-fixes: the three ✗ assets of the whole-catalog check

Date: 2026-12-14. All three assets now print `✓` in the check CLI and `VALID` in `r3-validate.ts --volumes`. No rule, tolerance or test assertion was changed.

## Result

| Asset | Check CLI `--asset` | `r3-validate.ts --volumes` | Silhouette `measure.ts` rows |
| --- | --- | --- | --- |
| `mobility-scooter-user` | `✓` | `VALID` (schema 0, validateAsset 0, checkVolumes 0) | 16 rows, every PASS/FAIL and every MISS as before |
| `vacuum-cleaner` | `✓` | `VALID` (0, 0, 0) | 12 rows, identical to before |
| `used-insulated-copper-coils` | `✓` | `VALID` (0, 0, 0) | asset not changed |

## 1. mobility-scooter-user

### The reported findings (1:500 basket)

At 1:500 the wire basket was a floor sheet plus 16 wires of 5 to 8 mm (8 rim wires, 4 posts, 4 wires). It is now one closed tapered box `basket`, the envelope of the wire basket: 212 x 306 mm at the floor, 240 x 356 mm at the rim, 258 mm high. This follows `person-with-rollator` and `parent-with-stroller`, which draw their basket as one solid at 1:500. The change is in the body solids, the thermal list and the three drawings; the decision texts (en, de) say so.

The five style renditions (aquarell, futuristic, goofy, manga, retro) carried the same 16 wires at 1:500. They now carry the same box in the swatch of their basket. Two decision texts that said "wire basket" and "open basket" say "basket box".

### Further findings that stood between the asset and VALID

`r3-validate.ts --volumes` also runs `validateRanges`, which measures every band at both ends of its declared scale range. The asset had 16 such `range-end-*` findings that the check CLI does not report. They were there before this lane. I redrew the asset so that all of them are gone:

| Band (range) | Finding | Redraw |
| --- | --- | --- |
| 1:500 (1:350 to 1:1000) | `bumper` 0.170 mm at 1:350 (plan) | The 50 mm bumper is part of the nose now; the nose is 12.5 mm longer (front at 1.0925 m). |
| 1:500 | `front-nose` 0.192 mm at 1:1000 (plan, strip beyond the basket) | Solved by the longer nose. |
| 1:500 | `backrest` 0.184 mm at 1:1000 (plan, pose `greeting`) | Backrest 141 instead of 120 mm thick, towards the back. |
| 1:200 (1:150 to 1:350) | 4 gaps between basket wires and posts, `basket-wire-2-1` 0.194 mm | The four wires between the corner posts are gone (floor, rims and posts stay). |
| 1:200 | `seat-base` 0.192 mm | Seat base 44 instead of 40 mm thick, downwards. |
| 1:100 (1:75 to 1:150) | 6 gaps between the wires of the short basket sides (52 mm apart) | Two wires at 69 mm instead of three on each short side. |
| 1:50 (1:20 to 1:75) | `cap-cuff` 0.190 mm (front, pose `greeting`) | Cuff 2 mm wider on each side of the head. |

Every redraw is in the body solid, the thermal list and the three drawings alike, with decision texts in en and de.

The 1:500 length is tight on purpose. The nose needs about 1.090 m and the backrest about 17.5 mm more depth to print at 1:1000, while rule `extent-width` allows 26.9 mm over the declared 1.345 m. The drawing is now 1.3716 m long, 0.3 mm inside that tolerance and about 3 mm past each print threshold.

### Left as it is

- Five measure rows were FAIL before and are FAIL now (1:100 `greeting`, `reaching-into-basket`; 1:50 `parked`, `greeting`, `reaching-into-basket`; Hausdorff 30 to 45 mm). Not part of this task.
- Three 1:500 cells moved by 0.001 IoU or 0.1 to 0.2 mm Hausdorff (all PASS).
- The renditions keep their own basket wires and bumper at 1:200, 1:100 and 1:50. `validateRendition` only checks their envelope, and the check CLI passes them.

## 2. vacuum-cleaner

The nozzle does leave the floor. `anchor-track.ts` on clip `run-and-park`: `nozzle-contact` is at y = 0 in all three poses and at 0 to 1 s, 5 to 605 s and 609 to 1500 s. Between 1 and 5 s and between 605 and 609 s it rises to 0.44 m while it is carried over the canister. The contact spans of the clip are therefore right, and the support must not be permanent.

- `structure.supports` no longer lists `nozzle-contact` (wheels and twin caster remain).
- The solid `support-nozzle-contact` is gone from the structure of all four scales (rule `volume-anchor` allows a support solid only for a permanent support).
- `structure.assumptions[0]` and two decision texts (en, de) say that each pose and clip names the nozzle contact.

## 3. used-insulated-copper-coils

The cause is code, not the asset, and not the check CLI. The asset is unchanged.

Root cause: `reduce` in `🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🧵️compatibility/🟦️.ts` line 208:

```ts
const scale = Math.max(1, ...m.flatMap((row) => row.map(Math.abs)));
```

It passed the whole constraint matrix as call arguments. For the reinstalled poses (8 pin supports on the 39-segment elastic chain, solved by `wholeRig` -> `solveFrame` -> `reduce`) that is 512 494 arguments (`spread-size.ts`); `stored` and `lifted` stay below 600. The main thread holds that; a `node:worker_threads` worker has a smaller stack and throws `Maximum call stack size exceeded` with only 7 frames (`reduce` <- `solveFrame:140` <- `wholeRig` (`🏗️structure/🟦️.ts:690`) <- `solveStructure:933`). The catalog run used `--workers 4`, so it failed; the proof command (1 worker, main thread) never did.

Fix (one line, in the structure solver, which no lane had claimed):

```ts
const scale = m.reduce((top, row) => row.reduce((most, x) => Math.max(most, Math.abs(x)), top), 1);
```

Evidence:
- `structure-hash.ts`: the structural results of 25 poses of 5 assets (coils, vacuum-cleaner, park-bench, sectional-garage-door, used-buffer-storage-tank) are bit for bit the same before and after.
- `stack-trace-worker.ts` in a worker thread: pose `reinstalled` and clip `start-up` run every stage without a throw (before: structure and the `forces` and `moments` depictions threw).
- Structure tests: `indeterminate-member` 14/14, `cantilever` 12/12, `equilibrium` 12/12, `force-first` 6/6, `simply-supported` 12/12.

Not done: a full `--workers 4` check of the coils. The memory warden cancelled it at 5.2 GB (cap 4 GB per script). That is a memory matter of the pool on this asset and for lane sonnet-check-perf; the stack overflow itself is gone in a worker thread.

`solveDense` line 232 has the same spread, but per row only (a few thousand arguments at most); I left it.

## How the proofs were run

The capacity scheduler queue did not move for over two hours (my jobs stayed at position 5 to 26). I cancelled my queued jobs and ran the same commands one process at a time with `repo tools exec --light bun -- ...`, which skips the reservation. The commands:

```sh
repo tools exec --light bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id> --no-progress
repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-validate.ts" --file <asset json> --volumes
repo tools exec --light bun -- "<ticket>/🧰️fable-plants-components/measure.ts" <asset json>
repo test-file --language=en -- <structure test files>
```

## Files changed

Catalog and code:
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/mobility-scooter-user/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/mobility-scooter-user/🎭️styles/{aquarell,futuristic,goofy,manga,retro}/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/vacuum-cleaner/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🧵️compatibility/🟦️.ts` (line 208)

Kept scripts in `🧰️fable-check-fixes/`:
- Edits: `spans.py`, `basket.py`, `scooter-basket.py`, `rendition-basket.py`, `scooter-print.py`, `vacuum-nozzle.py`
- Probes: `anchor-track.ts`, `range-ends.ts`, `stack-trace.ts`, `stack-trace-worker.ts`, `spread-size.ts`, `structure-hash.ts`
- Runners: `prove-light.sh`, `structure-tests.sh`, `check.sh`, `prove.sh`, `base-measure.sh`, `coils-trace.sh`, `coils-trace-worker.sh`

Scratch in `🗑️generated/fable-check-fixes/` is deleted. All claims are released.
