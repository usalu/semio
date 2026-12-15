# 📝️ Lane fable-balance-c: Balance of Four Clips (2026-12-13)

Paths: `T` this ticket, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `L` = `T/🧰️fable-balance-c`.

## State

**Landed on the live catalog** (replica fixed 18:13; each live file equalled its HEAD version in `L/before/` when it was replaced, and equals `L/landing/` now). The final proofs ran on the live tree.

| Asset | Clip | Before (fine grid) | After (fine grid, live) | Check CLI (live) |
| --- | --- | --- | --- | --- |
| city-bicycle | brake-and-park | 217.6 N at 3.48 s, -49.6 N at 4.2 s | 1087 instants, 0 red | ✓ |
| motor-scooter | stop-and-shut-down | 2085.8 N at 4.59 s, -66.0 N at 5.2 s; 90 N·m unbalanced when parked | 1490 instants, 0 red | ✓ |
| used-classical-guitar | carry | -48.7 N at 10.05 s, -3.5 N at 10.0583 s | 2209 instants, 0 red | ✓ |
| used-fridge-freezer | carry | 0.006 to 0.017 N from 5.88 s, 6.15 N at 5.91 s (16 red instants) | 3581 instants, 0 red | ✓ |
| used-fridge-freezer | set-down | not probed before | 3070 instants, 0 red | ✓ |

Moment probe on the live tree (`L/moments.ts`: every pose and 25 times of every clip, the solver's own note "Unbalanced"): motor-scooter 68 states, city-bicycle 67, cargo-bike 56, used-fridge-freezer 83, used-classical-guitar 63: 0 unbalanced each.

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

### motor-scooter: parked on the stand with the front tyre loaded

Cause: the stand pivot sat at the rear end of the floor (frame x -0.14 m), which put the feet at x -0.111 m, 10 cm *ahead* of the centre of mass (x -0.211 m). With the rear wheel lifted the front tyre carried nothing and 90 N·m stayed unbalanced in `parked-on-stand`, `idling-seat-open`, `parked-stopped` and the last third of the stand manoeuvre (the scooter would fall back onto its rear wheel).

Authored (`L/author-stand.ts … --stand-x -0.33`): the stand bone pivots 0.19 m further back, under the crankcase, where the centre stand of a scooter of this class is mounted. Every drawing (elevation, front, plan at 1:50 to 1:500) and every 3D volume of the stand is local to that bone and moved with it; nothing else of the rig changed. Re-solved from the constraint path: `parked-stopped` (root x 7.869912, angle -1.353251°, wheels by pure rolling), the root angle of `parked-on-stand` and `idling-seat-open` (-1.353251°, was -1.675°), and the five manoeuvre keys. Result: feet at x -0.3005 m, 8 cm behind the centre of mass; parked the front tyre carries 107.4 N (8.4 %), each stand foot 583.7 N, moments balanced; the front tyre stays loaded through the whole manoeuvre (303 N at touchdown falling to 107 N). The rear wheel is lifted 32.5 mm (was 39 mm). Renders before/after (1:50 elevation, parked and cruising) were compared: the leg now comes down from under the engine, the stowed stand is hidden behind engine and silencer as before.

### Other vehicles with a stand

`moments.ts` on city-bicycle, cargo-bike, electric-kick-scooter: 0 unbalanced states (all poses, both stand poses of the cargo bike included). Not stand-related and not touched (other lanes' assets): person-pushing-bicycle `push-walk` (15 of 94 states, single-support instants of the gait), e-scooter-rider `kick-start` (3 of 83, lateral moment during the kick). No motorcycle or other kick scooter is in the catalog.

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

- Fine grid, live: `zsh L/live.sh 800 "balance.ts @<id> <clip> --step 0.005"`; moments: `zsh L/live.sh 800 "moments.ts @<id>…"` (`--all` prints the reactions of every state).
- Check CLI, live: `zsh L/live.sh 1500 "check <id>"` (= the brief's command): `✓` for all four.
- `L/staged.sh` and `L/render.sh` do the same on a staged clone `T/🗑️generated/fable-balance-c/catalog` (used while the replica set files back; deleted).

## Left open

- The catalog silhouette suite (`🧪️tests/🧊️catalog-silhouette`) was not run for the scooter: drawings and volumes of the stand share the moved bone, so their agreement is unchanged by construction, but the suite is the proof.
- person-pushing-bicycle `push-walk` and e-scooter-rider `kick-start` show unbalanced moments (see above); they belong to the gait lanes.
- The landed check still samples 9 times per clip; a finer grid in the check would have caught all of these.
