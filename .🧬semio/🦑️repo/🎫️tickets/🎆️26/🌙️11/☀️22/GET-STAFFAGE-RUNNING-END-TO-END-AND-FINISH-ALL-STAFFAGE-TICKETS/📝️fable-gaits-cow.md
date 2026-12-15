# Lane fable-gaits-cow: gait clips at any balance sampling, dairy cow silhouette and patches

Date 2026-12-13. Paths: `T` = this ticket folder, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `R` = `…/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT`, `W` = `…/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END`, `L` = `T/🧰️fable-gaits-cow`.

## Result

| Asset | Before (live, = HEAD) | Landed live | Check CLI `--samples 17` | `--samples 33` |
|---|---|---|---|---|
| `walking-commuter` (`walk-cycle`) | `962324145e66ae8e` | `4f09ec2ccee5bdf3` | ✓ | ✓ |
| `pregnant-person` (`waddle-walk`) | `9f23d1a7b077d073` | `dbfdafe06009c3e4` | ✓ | ✓ |
| `parent-with-stroller` (`push-walk`) | `f99ed91425efd603` | `49e4a43c7dbb5d4c` | ✓ | ✓ |
| `dairy-cow` | `b8b9d3c50fc34593` | `7c28f1ff1bd9246f` | – | ✓ |

Dairy cow silhouette guard on the live file, every pose and scale: 16 of 16 PASS (16 rows: 4 scales × 4 poses).

Also landed, because the same sync set-back had removed the fixes of the earlier lane `fable-gaits` (2026-12-12): `nurse-walking`, `office-worker-carrying-laptop`, `person-carrying-shopping-bags`, `person-in-rain-poncho`, `person-with-arm-sling`, `postal-carrier`, `city-bus` (digests below). `person-in-winter-coat` is claimed by `fable-balance-a` and was not touched; its proven version is `R/🗑️generated/gaits/try/person-in-winter-coat.json` (`ea410948b12e2da6` → `9f166814ce24227b`).

## 1. Gait clips

### Reproduced on the live files before the fix

`L/probe.ts <id|file> <clip> 480` solves the structure at 9, 17, 33, 65, 129 evenly spaced clip times and on a 481 grid and counts the times whose force residual is above the check's tolerance (`max(1e-6, weight·1e-6)`).

| Asset | 9 | 17 | 33 | 65 | 129 | 481 | Largest residual |
|---|---|---|---|---|---|---|---|
| `walking-commuter` | 0 | 2 | 2 | 4 | 8 | 33 | −113.7 N at 0.375 s, −128.8 N at 0.975 s |
| `pregnant-person` | 0 | 2 | 4 | 8 | 14 | 51 | −60 N / −40 N along the contact tangent |
| `parent-with-stroller` | 0 | 2 | 4 | 10 | 18 | 69 | 1659 N at 33 samples, −6991 N at 0.0914 s |

Check CLI `--samples 17` on the old `walking-commuter`: `✗`, residuals −1.14e+2 N at 0.375 s and −1.29e+2 N at 0.975 s. The default 9 samples never met a bad instant, which is why the files were green in the catalog run.

### Causes

- `walking-commuter`: the pelvis was keyed out of reach of the stance leg at heel-off, the knee keyed straight; the spline through the 48 keys rippled, the vertical acceleration of the centre of mass exceeded gravity for a few milliseconds around both toe-offs, so the unilateral contact could not hold the body (a pulling ground force would be needed).
- `pregnant-person`: the motion itself is quasi-static and fine. The four foot contact anchors carried `normalDeg` 124.0931, written in the foot frame; the schema reads `normalDeg` as a world direction, so the ground pushed at 34° off vertical and the friction cap could not close the horizontal balance.
- `parent-with-stroller`: ten posed keys 0.09 s apart whose feet disagreed in double support; the contact spans of both feet started at the same `fromS`, so the planted root had no crossfade and jumped at 0.09 s (thousands of newtons of inertial force for one instant).

### Fix (handcrafted, proven by the earlier lane, landed again)

- `walking-commuter`: `walk-cycle` re-keyed on the same 48 key times from one pelvis path with the stance foot fixed by inverse kinematics, knee flexed through stance; events at 0.15 / 0.375 / 0.75 / 0.975 s. Landed file (`L/feet.ts`): planted feet travel ≤ 0.14 mm and lift ≤ 0.05 mm, root travel per cycle 1.200000 m = `advanceM`, centre of mass 0.80 to 1.13 m/s.
- `pregnant-person`: `normalDeg` 90 on the four foot contact anchors. No key changed. Planted feet travel ≤ 5.7 mm (unchanged motion), root travel 1.120656 m = `advanceM`.
- `parent-with-stroller`: `push-walk` as 80 keys from one pelvis path, both legs by inverse kinematics on planted feet, contact spans staggered so the planted root crossfades; the ten `push-*` key poses follow. Planted feet travel ≤ 0.02 mm, root travel 1.000283 m = `advanceM`, centre of mass 1.03 to 1.19 m/s. The file also holds the 1:500 silhouette op of REFIT-D (`R/🧰️refit-D/ops/parent-with-stroller.json`): applying it once more with `R/🧰️refit-D/refit.ts --in landing --out …` reports every view "same" and writes the identical bytes (`49e4a43c7dbb5d4c`).
- The seven other files: same kinds of fix as in `R/🧾️gaits-and-motion-sampling.md`.

The landed bytes are the trial copies of `R/🗑️generated/gaits/try/<id>.json`, now kept as `L/landing/<category>/<id>/🔣️.json` (before-versions in `L/before/`).

### Evidence

Staged catalog (`zsh L/staged/stage.sh <root>`, then `zsh L/staged/verify.sh <root> <log dir> <id>:<clip>…`), before the daemon was fixed:

| Asset | Digest | probe 9 / 17 / 33 / 65 / 129 / 481 | check 9 | 17 | 33 |
|---|---|---|---|---|---|
| `walking-commuter` | `4f09ec2ccee5bdf3` | 0 / 0 / 0 / 0 / 0 / 0 | ✓ | ✓ | ✓ |
| `pregnant-person` | `dbfdafe06009c3e4` | 0 / 0 / 0 / 0 / 0 / 0 | ✓ | ✓ | ✓ (live) |
| `parent-with-stroller` | `49e4a43c7dbb5d4c` | 0 / 0 / 0 / 0 / 0 / 0 | | ✓ (live) | ✓ (live) |
| `nurse-walking` (`brisk-walk`) | `f5fafaa8accefe43` | 0 / 0 / 0 / 0 / 0 / 0 | | | |
| `office-worker-carrying-laptop` (`walk-cycle`) | `6c0a090b8271718d` | 0 / 0 / 0 / 0 / 0 / 0 | | | |
| `person-carrying-shopping-bags` (`walk-cycle`) | `87f2a880940ed3a1` | 0 / 0 / 0 / 0 / 0 / 0 | | | |
| `person-in-rain-poncho` (`walk-in-rain`) | `82a3a65f6966083f` | 0 / 0 / 0 / 0 / 0 / 0 | | | |
| `person-with-arm-sling` (`walk-cycle`) | `a808d5baf9b286c7` | 0 / 0 / 0 / 0 / 0 / 0 | | | |
| `postal-carrier` (`delivery-walk`) | `c8e37e66e350bf6c` | 0 / 0 / 0 / 0 / 0 / 0 | | | |
| `city-bus` (`depart`) | `12d8b994d0b4eaf1` | 0 / 0 / 0 / 0 / 0 / 0 | | | |

Live catalog after landing (19:12, files still in place at 19:14 and at the end), one grant: `repo capacity run --memory=1200 --language=en -- zsh L/prove-live.sh <log dir>` (the 1500 MB request was refused twice after 20 min in the queue, 1200 MB was enough):

```
check walking-commuter --samples 17: exit 0 4f09ec2ccee5bdf3 ✓ walking-commuter (1/1)
check walking-commuter --samples 33: exit 0 4f09ec2ccee5bdf3 ✓ walking-commuter (1/1)
check pregnant-person --samples 17: exit 0 dbfdafe06009c3e4 ✓ pregnant-person (1/1)
check pregnant-person --samples 33: exit 0 dbfdafe06009c3e4 ✓ pregnant-person (1/1)
check parent-with-stroller --samples 17: exit 0 49e4a43c7dbb5d4c ✓ parent-with-stroller (1/1)
check parent-with-stroller --samples 33: exit 0 49e4a43c7dbb5d4c ✓ parent-with-stroller (1/1)
check dairy-cow --samples 33: exit 0 7c28f1ff1bd9246f ✓ dairy-cow (1/1)
measure dairy-cow: exit 0 PASS 16 FAIL 0
check nurse-walking --samples 33: exit 0 f5fafaa8accefe43 ✓ nurse-walking (1/1)
check office-worker-carrying-laptop --samples 33: exit 0 6c0a090b8271718d ✓ office-worker-carrying-laptop (1/1)
check person-carrying-shopping-bags --samples 33: exit 0 87f2a880940ed3a1 ✓ person-carrying-shopping-bags (1/1)
check person-in-rain-poncho --samples 33: exit 0 82a3a65f6966083f ✓ person-in-rain-poncho (1/1)
check person-with-arm-sling --samples 33: exit 0 a808d5baf9b286c7 ✓ person-with-arm-sling (1/1)
check postal-carrier --samples 33: exit 0 c8e37e66e350bf6c ✓ postal-carrier (1/1)
check city-bus --samples 33: exit 0 12d8b994d0b4eaf1 ✓ city-bus (1/1)
```

The 17 sample times are a subset of the 33, the 9 a subset of the 17.

## 2. Dairy cow

### Reconciliation

`W/📝️open-modelling-nature.md` §2 measured "pass" on the file that lane `fable-silhouette` had fixed on 2026-12-12 21:27 (`W/🧰️fable-silhouette/cow-fix.py`, 1:50 elevation 10.1 mm). The sync set-back put the file back to HEAD (`b8b9d3c50fc34593`), and the long `catalog-silhouette` run measured that unfixed file: 18.56 mm. Both numbers are right for the file each saw; pose and method are the same. Measured by me on the unfixed file (`measure.ts --poses dairy-cow`): 1:500 and 1:200 pass, seven rows fail:

| Scale | Pose | View | Boundary distance | Limit |
|---|---|---|---|---|
| 1:100 | kneeling-front | front | 30.9 mm | 30 mm |
| 1:50 | standing-chewing | elevation | 18.6 mm | 15 mm |
| 1:50 | grazing-head-down | elevation, front | 18.7 mm, 18.7 mm | 15 mm |
| 1:50 | lying-resting | elevation, plan | 17.3 mm, 31.9 mm | 15 mm |
| 1:50 | kneeling-front | front | 29.1 mm | 15 mm |

The drawing was wrong, not the volume: the far fore dewclaws and far olecranon were missing in the 1:50 elevation, the hooves were drawn as one block where the body has two claws (1:50 and 1:100 plan, far fore hoof in the 1:50 front), and the croup patch of the front view was a fixed poly that did not follow the pelvis.

### Fix, three text-preserving hand edits on the HEAD file

1. `python3 W/🧰️fable-silhouette/cow-fix.py <asset> <backup>`: 13 edits (the drawing fixes above; croup patch of the front view as a loft strap at 1:50 and 1:100).
2. `python3 L/cow/edges.py <asset>`: serrated outlines of `patch-barrel`, `patch-chest`, `patch-rump` and `rumen-flank` at every scale and view. A run of three or more corners that alternate their turn direction (each ≥ 12°) over edges of at most six features is replaced by the centre line through the edge midpoints, then thinned to a quarter feature. 16 outlines changed, no saw run left, the farthest new corner is 4.5 mm from the old outline (1:100 plan `patch-barrel`); `--dry` prints without writing.
3. `python3 L/cow/front.py <asset>`: depth order of the front view at 1:50 and 1:100. The croup patch lies at the rear and the chest patch behind forelimbs and neck, but both were painted at z 3.4, over the trunk (3), the forelimbs (3.25) and the neck (3.3): the croup strap showed as a dark double ring around the head, the chest patch as two dark hooks beside the muzzle. `patch-rump` z 2.99, `patch-chest` z 3.1; no outline changes. Only what rises above the trunk stays visible.

Result `7c28f1ff1bd9246f` (3 760 934 bytes).

### Evidence

Staged file, `L/measure-root.ts <root> --poses dairy-cow` (same loop as `measure.ts`, for any catalog root): 16 of 16 PASS.

| Scale (limit) | standing-chewing e / f / p | grazing-head-down | lying-resting | kneeling-front |
|---|---|---|---|---|
| 1:500 (150 mm) | 19.9 / 12.8 / 14.1 | 29.4 / 13.2 / 13.1 | 19.7 / 8.1 / 9.9 | 20.8 / 11.2 / 13.1 |
| 1:200 (60 mm) | 7.5 / 8.1 / 7.5 | 15.0 / 17.5 / 22.5 | 10.6 / 7.3 / 22.5 | 10.6 / 30.1 / 23.7 |
| 1:100 (30 mm) | 8.4 / 7.5 / 5.3 | 7.5 / 15.0 / 8.4 | 3.7 / 7.2 / 7.5 | 7.5 / 21.2 / 8.4 |
| 1:50 (15 mm) | 10.1 / 7.5 / 8.0 | 10.1 / 9.4 / 8.4 | 11.4 / 3.7 / 7.7 | 10.6 / 3.7 / 11.2 |

Boundary distance in mm, elevation / front / plan; IoU 0.970 to 0.999 in every row. Check CLI on the staged file with `--samples 33`: `✓ dairy-cow`, all four scales suitable under office-laser. The live numbers are in the block above.

Looked at (export CLI `--style realistic`, `L/staged/render-job.sh`, PNG 1800 px): 1:50 elevation dark-line and light-solid, 1:50 front dark-line and light-solid, 1:50 plan, 1:50 lying-resting elevation, 1:50 grazing front, 1:100 elevation and front, 1:200 elevation. The ring over the head and the hooks beside the muzzle are gone, the patch and rumen edges run smooth. What stays: the rear edge of the saddle patch keeps four lobes in the plan and one hook at the back line in the elevation; they are larger than six features and read as Holstein marking, not as saw teeth.

## 3. The set-back and how it was handled

Every write to a catalog file between 17:51 and 18:05 was set back within 10 s to 2 min: the replica daemon applied old `g1-server` events (HLC of 2026-12-11 04:09 to 04:16) over the newer local file and moved my version to `.cache/f/lost/<event id>/…` (for example `1796958996568-000236-g1-server` walking-commuter, `1796958569942-000030-g1-server` dairy-cow); no `put` of this machine for these paths ever reached the journal. Changed files of the ticket folder that had been published once were set back the same way (`cow-edges.py`, `reland.sh`), new files held. This is why the fixes of 2026-12-12 were not on disk. After the coordinator's note I stopped writing, staged the final files in `L/landing/` and proved on a staged root; after the fix of the daemon (18:13) `zsh L/land.sh` landed all eleven files once (each live file was still its before-version).

## Files

Catalog (live, `S/🗂️catalog/`): `👤️humans/{walking-commuter,pregnant-person,parent-with-stroller,nurse-walking,office-worker-carrying-laptop,person-carrying-shopping-bags,person-in-rain-poncho,person-with-arm-sling,postal-carrier}/🔣️.json`, `🐕️animals/dairy-cow/🔣️.json`, `🚜️vehicles/city-bus/🔣️.json`.

Ticket (`L/`): `probe.ts`, `feet.ts`, `measure-root.ts`, `land.sh`, `prove-live.sh`, `cow/edges.py`, `cow/front.py`, `staged/{stage,run,verify,render-job}.sh`, `landing/…` and `before/…` (eleven files each). Removed again: `reland.sh`, `verify.sh`, `render.sh`, `run.sh`, `cow-edges.py` (first versions, superseded).

No source, rule, tolerance or test was changed.

## Left

- `person-in-winter-coat`: same defect class, held by `fable-balance-a`; proven version named above.
- The check CLI still samples only 9 clip times by default. The `balanceInstants` change of 2026-12-12 that would make the check meet key and contact instants is not in the live check file (set back with the rest); it is not this lane's file. Until it is back, a clip can pass at 9 and fail at 17.
- The 1:100 sheet of the cow prints 1.46 m where 1:50 prints 1.47 m (authored height per scale, within one feature); not changed.
