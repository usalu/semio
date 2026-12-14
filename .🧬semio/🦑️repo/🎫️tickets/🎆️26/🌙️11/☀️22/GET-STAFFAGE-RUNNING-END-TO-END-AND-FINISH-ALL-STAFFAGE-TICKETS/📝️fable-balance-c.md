# 📝️ Lane fable-balance-c: Balance of Four Clips (2026-12-13)

Paths: `T` this ticket, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `L` = `T/🧰️fable-balance-c`.

## State

All four assets are authored and proven **on a staged catalog copy**, not on the live tree: the replica daemon sets live catalog files back to HEAD (brief, "Replica set-back"). The final files wait in `L/landing/<category>/<id>/🔣️.json`, the HEAD versions in `L/before/…`. Nothing of this lane is in the live catalog. The coordinator lands `L/landing/`.

| Asset | Clip | Before (fine grid) | After (fine grid, staged) | Check CLI (staged) |
| --- | --- | --- | --- | --- |
| city-bicycle | brake-and-park | 217.6 N at 3.48 s, -49.6 N at 4.2 s | 1087 instants, 0 red | ✓ |
| motor-scooter | stop-and-shut-down | 2085.8 N at 4.59 s, -66.0 N at 5.2 s | 1490 instants, 0 force residuals (see "Left open") | ✓ |
| used-classical-guitar | carry | -48.7 N at 10.05 s, -3.5 N at 10.0583 s | 2209 instants, 0 red | ✓ |
| used-fridge-freezer | carry | 0.006 to 0.017 N from 5.88 s, 6.15 N at 5.91 s (16 red instants) | 3581 instants, 0 red | ✓ |
| used-fridge-freezer | set-down, door-cycle | not probed before | 3070 and 865 instants, 0 red | ✓ |

Fine grid (`L/balance.ts`): 9 even times, every key, contact, phase, event and track time, their midpoints, each ± 1/240 s and ± 2/240 s, plus an even grid (5 ms; fridge 2 ms). Red = force residual above the check's tolerance, or the solver's own note "Unbalanced" (forces or moments).

Note on the check: the landed check CLI samples 9 even times per clip only (no `balanceInstants` in `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts` today), so all four assets were already `✓` in the CLI before this lane; the residuals of the table in `W/📝️open-modelling-nature.md` were reproduced with the fine grid. Check and tolerance were not touched.

## Causes and what was authored

### city-bicycle `brake-and-park`, motor-scooter `stop-and-shut-down`

Cause: steps of velocity. The stand swung down with ease `in` (full speed at touchdown), then the whole vehicle started backwards at constant speed (`linear`, 0.17 m/s from rest within one sample) and stopped dead at the parked key. With `dynamics: inertial` the step is an acceleration of about 40 m/s² for one sample, more than friction holds.

Authored (`L/author-stand.ts`, numbers solved with the product's own `evaluate`):
- Stand down at rest: `rolled-to-stop` `in` → new key pose `stand-swinging-down` (exact half-way pose) `out` → `stand-touchdown`. Starts and ends at rest.
- Touchdown to parked: six equal intervals on the constraint path (stand feet planted where they touched, front tyre on the ground and rolling, rear wheel keeping its world orientation) at the path fractions 0, 1/18, 4/18, 9/18, 14/18, 17/18, 1: constant acceleration to the middle, constant deceleration after. Keys `stand-touchdown` (`in`), `rear-tyre-leaving`, `rear-tyre-rising`, `rock-onto-stand`, `stand-nearing-upright` (`smooth`), `stand-settling` (`out`), `parked-stopped`. The second and second-last pose lie a quarter along the chord of their neighbours, which is what makes `in`/`out` meet `smooth` without a velocity step in any channel (they float the front tyre by 0.26 to 0.40 mm).
- `stand-touchdown` and `parked-stopped` are unchanged; `stand-upright` is removed, `rear-tyre-rising` and `rock-onto-stand` re-authored. The solver reproduces the authored parked pose (x and angle to 1e-14).
- Bicycle times unchanged (touchdown 3.48 s, parked 4.2 s; keys every 0.12 s). Scooter touchdown moved from 4.59 s to 4.6 s (keys every 0.1 s): contact spans and the three events at 4.59 s follow.
- Rear-wheel lift-off stays at touchdown, where the rise now starts from rest.

### used-classical-guitar `carry`

Cause (not the meeting of eases): a clip key that overrides `bones` keeps the loads of its pose. The string tension (360 N along the strings, 105° plus the guitar angle) therefore stayed at the old direction while the guitar had turned: 18.5° off at 10.05 s (37.5° at 3.75 s, 22.5° at 8.25 s), a false couple of up to about 140 N·m. At 10.05 s the supports could not carry it within friction.

Authored (`L/author-guitar.ts`): the three half-way keys in which the guitar turns became key poses with the same bones and the tension along their own strings: `guitar-turning` (3.75 s, 142.5°), `bag-tipping` (8.25 s, 157.5°), `bag-rising` (10.05 s, 116.5°). Times, eases and contact spans are unchanged. Every pose of the asset now has its tension at 105° plus its guitar angle.

### used-fridge-freezer `carry` (and `set-down`)

Cause: the carton corners stayed contacts until 7 s, so the one-rigid-body solver kept about 350 N on a carton the fridge had left at 2.4 s; around 5.9 s those phantom contacts unloaded one after another at their friction cap. Ending the spans alone is not enough: while the load is tilted over the axle (2.4 to about 3.56 s) the centre of mass is ahead of the wheels and the mover must pull the grip back, which a contact that only pushes up cannot do.

Authored (`L/author-fridge.py`, exact text replacement, the file keeps its layout):
- `grip-r`, `grip-l`: `kind: support`, `support: pin` (the catalog's usual hand grip; 84 of the 148 grip and hand anchors are pins), without normal, footprint and friction. The "Carried" assumption text (en, de) says so.
- `carry`: the four carton corners end at 2.4 s, the start of the tilt; the event "Feet leave the carton" moves from 2.6 s (`motion`) to 2.4 s (`contact-off`, target `carton-corner-fr`).
- `set-down`: the four carton-corner spans are removed (the fridge is set down 1.9 m away and never touches the carton; `in-use` lists none).

## Evidence commands

- Fine grid: `zsh L/staged.sh 800 "balance.ts @<id> <clip> --step 0.005"` (staged catalog `T/🗑️generated/fable-balance-c/catalog`, a clone of `S/🗂️catalog` with the four landing files; deleted after the proof, recreate it with `cp -c -R S/🗂️catalog T/🗑️generated/fable-balance-c/catalog` and copy `L/landing/` over it).
- Check CLI: `zsh L/staged.sh 1500 "check <id>"` (= check CLI with `--catalog <staged root> --asset <id>`): `✓` for all four.
- After landing, on the live tree: `repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id>` and `balance.ts` with the live path.

## Left open

- **motor-scooter tips backwards on its stand in the solver** (not a force residual, the check does not see it): from 4.94 s to the end, and in the resting `parked-stopped` pose, the front wheel carries nothing and a moment of 90 N·m stays unbalanced: the centre of mass lies about 7 cm behind the stand feet while the pose lifts the rear wheel. Before this lane the front contact was already off at 5.2 s. It needs a decision on the parked pose (rear wheel down, front lifted, or masses), which also touches the public pose `parked-on-stand` and its drawings. The bicycle is balanced in forces and moments throughout.
- Landing: not done (daemon). The live `used-fridge-freezer` was written twice by this lane before the brief changed and is back at HEAD.
- The daemon also restored files this lane deleted in `L`: `probe.ts`, `probe.sh`, `probes.sh`, `run.sh` are superseded by `balance.ts` and `staged.sh` and should be deleted once the daemon is fixed.
- Claims on the four live files are released unfixed.
