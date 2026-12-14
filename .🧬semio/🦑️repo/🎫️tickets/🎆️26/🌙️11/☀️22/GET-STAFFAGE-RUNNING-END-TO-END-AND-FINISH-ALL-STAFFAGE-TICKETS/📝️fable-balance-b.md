# Lane `fable-balance-b`: structural balance of eight clips

State 2026-12-13 21:35. All eight clips are landed on the live catalog and the check CLI prints `✓` for all eight people.

## Result

| Person | Clip | Check CLI (live) | Own grids 9 / fine / near / 481 | Keys | Largest horizontal inertia over normal force |
| --- | --- | --- | --- | --- | --- |
| dancer | plies-and-rises | ✓ | clean | 51 → 49 | 0.053 |
| jogger | stretch | ✓ | clean | 155 → 145 | 0.226 |
| leaning-person | push-off | ✓ | clean | 3 dropped | not recorded |
| person-hanging-laundry | hang-shirt | ✓ | clean | 90 → 90 | 0.205 |
| person-stretching | stretch-routine | ✓ | clean | 20 → 32 | 0.343 |
| traveller-with-rolling-suitcase | pull-walk | ✓ | clean | 49 → 49 | 0.510 |
| worker-with-pallet-jack | pull-walk | ✓ | clean | 37 → 97 | 0.105 |
| courier-with-hand-truck | push-walk | ✓ | clean | 37 → 97 | 0.151 |

Only the named clip of each person changed; for the traveller also the speed in the clip text (en and de). Tolerance, check and rules are untouched.

## Finding about the check itself

The check CLI on disk samples nine evenly spaced times per clip. It no longer has the stricter sampling at contact changes, so it printed `✓` for these people **before** any fix (run on dancer: `✓ dancer (1/1)`). The defects of the table in `📝️open-modelling-nature.md` were therefore reproduced and proven gone on my own grids, which solve the structure exactly as the check does (`solveStructure(evaluate(...))`, same tolerance):

- `9`: the nine times of the CLI
- `fine`: every key time, contact change, phase change and event
- `near`: 1 ms and 5 ms before and after each of those
- `481` / `dense`: evenly spaced, 1/480 s in the bench

Someone should decide whether the stricter sampling comes back into the check; with it, these eight stay green.

## Cause and fix per clip

**dancer, plies-and-rises** (residual up to 520 N at 2.2 and 3.8 s). The root was fixed in space, so the knees were keyed bent and snapped straight around the heel lift. Now the root is planted on the feet (`rootMotion: plant`), legs blend from first position into the plié and into the relevé on sin² curves, a key every 1/12 s, the foot angle solved so heel and ball are level while both are in contact. Contacts: balls 0–4 s, heels 0–2 s. The first key is the plain pose so it equals the closing key (the CLI's loop-closing rule rejected a 0.00004° difference).

**jogger, stretch** (up to 1220 N at 1.69–1.80 s, about 100 N at 7.6 and 7.84 s). Three overlaid key sets reversed the right thigh at toe-off and before landing. Inside 1.5–2.25 s and 7.25–8 s the right leg now runs on one cubic from rest to the old speed, with a toes-up bump of 10° and 12° so the ball clears the ground (deepest point under ground 0.27 mm, was 7.25 mm).

**leaning-person, push-off** (up to 584 N at 1.40–1.455 s, 455 N at 2.395–2.4 s). The lean into the wall and the push away met at full speed at 1.4 s, the moment the wall contact ends, with companion keys 5–10 ms apart. Key, contact and event times are moved (values kept) so the body stops at 1.4 s and leaves from rest; the left foot lifts at 1.508 s instead of 1.45 s; the keys at 1.405, 1.46 and 2.395 s are dropped.

**person-hanging-laundry, hang-shirt** (175 N at 5.595–5.6 s). The return to the basket left a held pose at full speed. The keys in 5.6–7 s are re-timed on a clock that starts at rest.

**person-stretching, stretch-routine** (127 N at 0.15 and 6.85 s, 2062 N at 13.15 and 18.85 s). Smooth segments ran straight through linear holds. Each hold pose is repeated 0.25 s outside the hold so the curve arrives and leaves with zero speed, and the heel-peel keys are moved out to 0.42 and 0.56 s from the hold.

**traveller-with-rolling-suitcase, pull-walk** (up to 256 N at 0.357–0.4425 s and half a cycle later). This is the commuter family's walk defect: the pelvis keyed highest at heel-off, where the stance leg cannot reach. Legs are keyed anew on that family's numbers at this person's size (stride 1.224 m in 1.2 s, foot flat 0.125–0.4 s, toe-off 0.75 s); contact, phase and event times move 0.144→0.15, 0.372→0.375, 0.744→0.75, 0.972→0.975. The case is put back under the hand at every key (wheels on the ground, handle in the hand). The text said 1.2 m/s; it is 1.0 m/s (3.7 km/h), corrected in en and de.

**worker-with-pallet-jack, pull-walk** and **courier-with-hand-truck, push-walk** (20–27 N at 0.12 and 0.72 s; courier also up to 441 N around 0.16, 0.47 and 0.505 s). Heel and ball of a foot were in contact together while the foot was not flat, so the pelvis stepped at each contact change and took the truck with it. Legs are keyed anew (stride 1.14 m in 1.2 s, a key every 0.0125 s, same foot timing as above; contact times 0.12/0.168→0.15, 0.408→0.375, 0.72/0.768→0.75, 1.008→0.975). The truck's two sliding joints take the pelvis path out, so the wheels stay on the ground (±0.01 mm) and roll at 0.944–0.953 m/s; the holding arm(s) reach to the handle.

## What to know before relying on it

- **Traveller is the tightest.** Its largest inertia-to-normal ratio is 0.51, at the heel strike at 0 s. The case still runs ahead and behind the walk (wheel speed 0.69–1.35 m/s around 1.02) as it did before, because the pulling arm is almost straight and in line with the case. Keying the wheels at steady speed is out of the arm's reach unless the elbow is posed more bent; I did not re-pose the arm.
- **Hand to handle, measured on the evaluated clip:** up to 9.6 mm (traveller), 8.6 mm (courier), 7.1 mm (worker). At the keys the recipe closes it to zero; the old traveller clip showed the same 9 mm growing steadily over the cycle. I believe this is the breathing offset the evaluation adds to the chest, but did not confirm it.
- **Silhouette guard and proof chain** were run only for the four people that needed the refit-D ops. Dancer, laundry, pallet jack and courier had clip-only edits and got the check CLI and my grids, not guard, gate or matrix.
- **Recipes are not re-runnable on the landed files.** They were written against the `before/` versions; `lab.ts` reads the live file, which now already holds the new clip.

## Refit-D silhouette ops

Applied on top of the landed clips with that lane's `refit.ts` and `ops/<person>.json` for jogger, leaning-person, person-stretching and traveller: 0 ops refused, clips identical before and after. Proofs on the live files afterwards:

| Person | sha-256 (16) | Gate | Scan | Guard / validate / sweep | Largest distance share | Check | Matrix (252 cells) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| jogger | 536b4d76971f9cd1 | 0 hard | clean | OK / 0 / 0 | 75 % | ✓ | 252 ok, 0 fail |
| leaning-person | e1b36b5e21162c66 | 0 hard | clean | OK / 0 / 0 | 73 % | ✓ | 231 ok, 21 range-end, 0 fail |
| person-stretching | 4d78f1d763c7c0d6 | 0 hard | clean | OK / 0 / 0 | 75 % | ✓ | 238 ok, 14 group-drift, 0 fail |
| traveller-with-rolling-suitcase | b32d61abd12f13ce | 0 hard | clean | OK / 0 / 0 | 75 % | ✓ | 105 ok, 42 range-end, 105 group-drift, 0 fail |

In the first `prove.sh` run the guard step of the first three stopped on an import error in a module another lane was editing at that moment (`colourChannel` missing in `🧊️volume/🎞️clips`); rerun with `guard.sh` it passed, which is what the table shows. No distance check is above the 75 % line, but three people sit on it.

## Landing and the replica

While the replica daemon was setting catalog edits back, final files were kept in `🧰️fable-balance-b/landing/` with the originals in `before/`. After the fix I copied each onto the live file, only after confirming the live file still equalled its `before/` version (all eight did). Live and `landing/` are byte-identical for all eight. Claims are released; `repo claim who` shows nobody on these files.

## Commands

- Bench a recipe: `zsh 🧰️fable-balance-b/batch.sh "<id> <clip> [--write] [--profile <from> <to> <count>]" …`
- Scan the eight live clips: `zsh 🧰️fable-balance-b/scan-all.sh 9 fine near 481`
- Wheels, limits, hand-to-handle: `zsh 🧰️fable-balance-b/audits.sh`
- Check CLI per person: `zsh 🧰️fable-balance-b/check.sh <catalog root> <id>…`
- Staged catalog root from `landing/` (not needed once live): `sh 🧰️fable-balance-b/stage.sh <landing> <root>`
- Refit-D ops on top: `repo capacity run --memory=1500 --language=en -- zsh 🧰️fable-balance-b/refit.sh <id>…`

## Files

Catalog (`🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/<id>/🔣️.json`): dancer, jogger, leaning-person, person-hanging-laundry, person-stretching, traveller-with-rolling-suitcase, worker-with-pallet-jack, courier-with-hand-truck.

Ticket, `🧰️fable-balance-b/`: `lab.ts`, `lab.sh`, `batch.sh`, `stride.ts`, `scan.ts`, `scan.sh`, `scan-all.sh`, `probe.ts`, `audit.ts`, `audits.sh`, `check.sh`, `stage.sh`, `refit.sh`, `keys.py`, `recipes/<id>.ts` (eight), `landing/👤️humans/<id>/🔣️.json` (eight), `before/👤️humans/<id>/🔣️.json` (eight).

Other ticket (written by that lane's own scripts): `…/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🗑️generated/D/proof/` for the four people, and `log/runs.txt`.
