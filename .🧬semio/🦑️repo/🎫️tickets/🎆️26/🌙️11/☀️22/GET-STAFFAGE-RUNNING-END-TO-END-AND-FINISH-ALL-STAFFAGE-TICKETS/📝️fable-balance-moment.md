# ⚖️ Lane fable-balance-moment: moment balance of the quadrupeds, small animals, objects and special humans

2026-12-14. Rule: `📝️sonnet-moment.md` (never changed). List: `🧰️sonnet-moment/failing-clips.tsv` (129 rows; the 32 human walkers belong to lane sonnet-keyer). `C` = `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog`, `L` = `🧰️fable-balance-moment` in this ticket.

## 1. Result in five lines

- 23 catalog files changed, 26 failing clips brought to 0 failing instants: all nine four-footed walks (cow, horse, goat, pig, sheep, roe deer, labrador, cat, hedgehog), all fourteen object clips of the list (twelve assets), the squirrel's climb and the pigeon's take-off.
- 19 of the 23 assets pass `--moments gate` as a whole; goat, roe-deer, labrador-dog, red-squirrel and pigeon still fail it because of **another** clip of the same asset (§4), their fixed clip passes.
- Every changed asset: plain check ✓, `r3-validate.ts --volumes` VALID (schema 0, validateAsset 0, checkVolumes 0), shape members byte-identical to `HEAD` (silhouette cannot have moved).
- Not fixed: labrador trot, mallard waddle, pigeon walk, fox pounce, goat rearing, squirrel bound, roe-deer bound, and all special humans (dancer, skateboarder, e-scooter, cyclist, wheelchair and the rest of the human rows). Diagnosis per clip in §4; the generic steering tool does not converge on them.
- The shared worktree took back two landed files and two of my tools once (12:02, a stale replica write); `L/relanding.sh` + `L/landed.tsv` detect and repair that. All 23 digests were verified at the end.

## 2. What was wrong and how it was fixed

### 2.1 Four-footed walks (re-keyed)

The walks were keyed with a duty factor of 0.62 to 0.68. Below 0.75 a lateral-sequence walk has phases with only two feet down (a diagonal or a lateral pair), and the quasi-static centre of mass is not over that line: no ballistic phase is missing, the gait itself was too fast-footed for a walk that is drawn as statically carried. `L/retime.ts` re-times each limb to a duty factor of **0.78** (three or four feet always carry, the centre of mass stays inside the support triangle): every limb keeps its own stance and swing motion and its place in the cycle, the stance lasts as long in seconds as before, the swing is quicker, so the **speed is kept** (the thermal model is written for it) and cycle and stride shorten by 0.68/0.78 etc. Planted feet are solved per key (limb miss 0.00 mm, hedgehog 0.55 mm); descriptions (en, de), `durationS`, `advanceM`, keys, contacts, phases, events and tracks are rewritten consistently.

| Asset | Clip | Failing before → after | Cycle s | Stride m | Keys | Planted-foot travel |
|---|---|---|---|---|---|---|
| dairy-cow | walk-cycle | 16/108 (5048 N·m) → 0 | 1.4 → 1.2205 | 1.026 → 0.894 | 36 → 60 | 2.13 mm |
| horse | walk-cycle | 36/156 (3814 N·m) → 0 | 0.95 → 0.7795 | | 52 → 103 | 3.74 mm |
| goat | walk-cycle | 22/132 → 0 | 1.1 → 0.9406 | | | |
| pig | walk-cycle | 28/132 → 0 | 1 → 0.8551 | | | |
| sheep | walk-cycle | 22/132 → 0 | 1.15 → 0.9834 | | | |
| roe-deer | walk-cycle | 27/120 → 0 | 1 → 0.8333 | | | |
| labrador-dog | walk-cycle | 22/108 → 0 | 0.7 → 0.5833 | | | |
| domestic-cat | walk-cycle | 8/32 → 0 | 0.8 → 0.641 | | | |
| hedgehog | forage-walk | 10/48 → 0 | 0.8 → 0.6769 | | | |

Trade-off: the walk is the same speed with a shorter, quicker stride. Keeping the stride instead would slow the animal by 13 to 20 % and contradict the thermal texts.

### 2.2 Objects (declarations; one load corrected)

No object needed a ballistic phase. Five defect patterns:

| Asset | Clip | Before → after | Defect | Fix |
|---|---|---|---|---|
| used-dry-rotor-inline-pump | run-up | 12/12 → 0 | parts set aside on the pallet belong to the one rigid body but had no contact | pallet-ground-0..3 in the poses reinstalled / reinstalled-off and in the clip; assumption text |
| used-trench-convector | heat-up | 12/12 → 0 | same, bearers | bearer-ground-0..3; assumption text |
| cafe-chair | tip-back | 8/15 → 0 | nobody tips the chair | pin anchor `tip-hand` on the top rail 0–3 s; front feet 0–0.08 and 2.95–3 s; events, description |
| charcoal-grill | tilt-on-wheels | 15/15 → 0 | nobody holds the tilted grill | pin anchor `handle-hand` 0–6 s; front leg 0–0.05 and 5.95–6 s |
| vacuum-cleaner | run-and-park | 4/24 → 0 | the pulling hand | pin anchor `grip-hand`, 0.9–609.1 s |
| used-park-armchair | drag-and-recline | 5/33 → 0 | the dragging hand | pin anchor `drag-hold`, 0.8–5.6 s |
| stepladder | fold-up | 4/33 → 0 | closed, the centre of mass lies 0.09 m behind the rear soles | pin anchor `fold-hand` on the head, 0–5 s; description |
| used-viola | carry | 2/10 → 0 | the hand on the case lid | pin anchor `lid-hand`, 0–1.4 s |
| used-beer-garden-set | unfold | 3/15 → 0 | hand spans did not cover the transitions | bench-front 1.2–6, bench-rear 4.8–10.8, table 9.6–14.4 s; maintenance table hands 1.5–6 s |
| used-concert-harp | carry, tilt-to-shoulder | 9/9, 3/3 (798 N·m) → 0 | string tension on neck and soundboard was not collinear: an internal pair with a net couple | `strings-on-neck` in all five poses made collinear with the soundboard load (turned 18° in the played poses) |
| used-electric-bass-and-cabinet | carry, groove | 2/5, 14/24 → 0 | strap ends were loads, not holds; push on one side handle only (yaw) | strap-tail / strap-horn as pins in the played pose and groove, strap loads removed; second handle `push-handle-left`, push 2 × 10 N; four texts |
| used-drum-kit | carry | 5/14 (198 N·m) → 0 | the 40 N push on the trolley was answered by friction under the kit 1.25 m aside | load `rolling-resistance` (−40 N at castor level, anchor `trolley-castors`) with the same track as the push |

A hand is declared as a pin support: the rule does not judge an instant held by a pin, which is exactly the statement "a person holds this". These clips are therefore no longer evidence of free balance, by design.

### 2.3 Small animals

| Asset | Clip | Before → after | Fix |
|---|---|---|---|
| red-squirrel | climb | 20/20 → 0 | the four bark grips are claws that hook (pull as well as press): `bark-*` anchors are pin supports |
| pigeon | take-off | 3/10 → 0 | from 0.30 s the downstroke carries the bird and the body is past the toes: contacts end at 0.30 s, flight phase from 0.30 s, events and description; nothing re-keyed |

## 3. Proof per asset

Commands (inside one worker grant of 500 MB, `repo capacity run --memory=500 --language=en`): `bun S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --asset <id> --moments gate --no-progress`, the same without `--moments`, `bun r3-validate.ts --file <file> --volumes`, silhouette `measure.ts --poses <id>`, and `L/untouched.py <id>` (live file against `git show HEAD:`). Driver: `L/prove.sh`.

| Asset | Digest (sha256, 16) | Gate | Check | Validate | Silhouette exit | Shape vs HEAD |
|---|---|---|---|---|---|---|
| dairy-cow | f908f09a7d870bc1 | ✓ | ✓ | VALID | 0 | untouched |
| horse | 8404575c4e6606e0 | ✓ | ✓ | VALID | 1 | untouched |
| goat | f78d8a9351a02183 | ✗ browse-rear | ✓ | VALID | 1 | untouched |
| pig | 2992959a4d2ad98a | ✓ | ✓ | VALID | 1 | untouched |
| sheep | c36d1a1bc4b1a147 | ✓ | ✓ | VALID | 0 | untouched |
| roe-deer | 4c692b9e4cd62369 | ✗ bound-cycle | ✓ | VALID | 1 | untouched |
| labrador-dog | 151e163f0b5fe56d | ✗ trot-cycle | ✓ | VALID | 0 | untouched |
| domestic-cat | dcfa0b641f2e915a | ✓ | ✓ | VALID | 0 | untouched |
| hedgehog | d71efa75e3c57a42 | ✓ | ✓ | VALID | 1 | untouched |
| red-squirrel | 5d42bd8ea56eb8a8 | ✗ bound | ✓ | VALID | 1 | untouched |
| pigeon | eaf58aa33e448c8f | ✗ walk-cycle | ✓ | VALID | 1 | untouched |
| used-dry-rotor-inline-pump | 0651abeb4505166b | ✓ | ✓ | VALID | 0 | untouched |
| used-trench-convector | 2bb5cb23cb0015ea | ✓ | ✓ | VALID | 0 | untouched |
| cafe-chair | 471b8683e85b4048 | ✓ | ✓ | VALID | 1 | untouched |
| charcoal-grill | 9248764773f7bac9 | ✓ | ✓ | VALID | 1 | untouched |
| vacuum-cleaner | 348804c205a84af1 | ✓ | ✓ | VALID | 0 | volumes differ from HEAD by another lane's edit, not mine |
| used-park-armchair | eb509ea8c59f6518 | ✓ | ✓ | VALID | 1 | untouched |
| used-concert-harp | 7759d2510ac8b332 | ✓ | ✓ | VALID | 0 | untouched |
| used-beer-garden-set | 99b7269ca26c2c26 | ✓ | ✓ | VALID | 0 | untouched |
| used-viola | ebe08e687059b32b | ✓ | ✓ | VALID | 1 | untouched |
| used-electric-bass-and-cabinet | 0a0f475bdb258a38 | ✓ | ✓ | VALID | 0 | untouched |
| stepladder | 0fbc1c54b7447233 | ✓ | ✓ | VALID | 1 | untouched |
| used-drum-kit | 157dfd6cb5c9f5f7 | ✓ | ✓ | VALID | 1 | untouched |

Silhouette note: exit 1 means at least one pose of the asset misses the guard's own threshold (for example stepladder `folded` plan, horse `grazing-head-down`). The guard measures rig, volumes, representations and pose bones; `untouched.py` shows these members byte-identical to `HEAD` for every asset of this lane, so each exit code is the one the asset had before: nothing regressed, and nothing was improved either. I did not run the guard on the `HEAD` version separately.

## 4. Left open

The rule still refuses these clips of my share. None was changed (except where §2 says so), nothing was weakened.

| Asset | Clip | Measured (9 samples) | Diagnosis | What a fix needs |
|---|---|---|---|---|
| labrador-dog | trot-cycle | 10 instants, 2.97 N·m | a trot stands on one diagonal: the support is a line. Trials `retime --duty 0.6 --forward 0…0.03 --track 0.02/0.04`: 23 → 13 failing, and the narrow track turns flat paw shapes (`lateral-ambiguous`) | either an asset-level change to inertial dynamics with a keyed bounce, or paws that may be abducted (shape work) |
| mallard-duck | waddle | 30/40 | centre of mass 32–100 mm ahead of the feet, ±23 mm sideways | `retime --duty 0.78 --track 0.02 --forward 0.065` passes the rule but misses the limbs by 30 mm and trips `lateral-ambiguous` on thighs and feet: the standing posture itself must be re-keyed more upright (pose work) |
| pigeon | walk-cycle | 100/132, 0.01 N·m | feet at z ±20 mm, patch 30 mm wide, centre of mass on the midline: 1–5 mm outside in single support | track ≤ 12 mm; the leg misses by 2.5–6 mm without hip abduction: joint limit or shape change |
| red-fox, red-squirrel, roe-deer | mousing-pounce (1.5–1.6 s), bound, bound-cycle | 6/79, 7/10, 50/75 (list) | launch and bound phases on one pair of feet: the thrust passes through the centre of mass, which a quasi-static asset cannot state; the roe-deer text itself says the flight is omitted | asset-level `dynamics: inertial` with re-keyed thrust, or re-keying onto the haunches (fox). `body.ts` diverges here (limb miss grows 86 → 756 mm) |
| goat | browse-rear | 75/99, 138 N·m | reared up, the centre of mass is 0.23 m ahead of the hind hooves | re-key the upright posture over the hooves, or a browsed branch that carries the forehooves (a new support and a changed story) |
| dancer | pirouette, plies-and-rises | 33/54 (249 N·m), 27/193 | the turn axis passes 56 mm beside the centre of mass (centripetal 244 N on one ball); the rise accelerates forward | pose `passe-releve` with the centre of mass over the ball: pose work (lane fable-people-poses) |
| skateboarder | ollie | 50/169 (137 N·m), 0.40–0.57 s | front wheels are off from 0.40 s, the tail lands at 0.57 s; the rider stays over the middle, 0.2 m ahead of the rear axle | key the weight shift onto the rear foot from 0.2 s; `body.ts` cannot hold both feet (miss > 1 m) |
| e-scooter-rider | kick-start | 43/370 (69 N·m) | the kick accelerates the body faster than tyres and the kicking foot can pass on | re-key the kick (lower acceleration or foot further back) |
| cyclist | pedal-cycle, brake-and-stop | 24/373 (9.8 N·m), 1/65 | the sway of pedalling puts the zero-moment point 31 mm aside, the tyre patch is ±20 mm | halve the keyed sway; `body.ts --axes z` leaves 8 instants at the key joints |
| wheelchair-user | push-cycle, ramp-roll | 61/385 (113 N·m), 120/481 | the push stroke accelerates the trunk by up to 5 m/s² | smoother stroke keys |
| standing-adult, kneeling-gardener, elderly-person-knitting, courier-with-hand-truck, worker-with-pallet-jack | shiver, reach-to-trug, stand-up, push-walk, pull-walk | 10/33, 12/31, 4/74, 226/226 (1057), 226/226 (12340) | measured only | not started |
| volleyball-player, beach-volleyball-player and the remaining human rows of the list | 47 + about 20 clips | from the list | not measured by this lane | not started |

`child-on-kick-scooter` passes the rule at 9 samples; nothing to do.

## 5. Files

Changed catalog files (23, all `🔣️.json`): `C/🐕️animals/{dairy-cow,horse,goat,pig,sheep,roe-deer,labrador-dog,domestic-cat,hedgehog,red-squirrel,pigeon}`, `C/🧱️components/{used-dry-rotor-inline-pump,used-trench-convector}`, `C/🛋️furniture/{cafe-chair,used-park-armchair,used-beer-garden-set}`, `C/🪑️objects/{charcoal-grill,stepladder,used-concert-harp,used-viola,used-drum-kit}`, `C/🔌️appliances/{vacuum-cleaner,used-electric-bass-and-cabinet}`.

Kept tools in `L`: `env.sh`, `worker.sh`, `job.sh`, `run.sh` (one grant, queued jobs); `measure.ts`, `gate.ts`, `slide.ts`, `show.py`, `untouched.py`, `prove.sh` (measuring and proof); `retime.ts`, `body.ts`, `splice.ts`, `describe.py`, `walks.sh` (walks); `declare.ts`, `objects.sh`, `fixes/*.ts` (one fix per asset, `fixes/hold.ts` shared); `relanding.sh`, `restore.sh`, `landed.tsv` (landed digests and repair after a stale replica write).

Scratch `🗑️generated/fable-balance-moment/` is deleted except `landed/<asset>.json`: the 23 landed candidates, kept on the coordinator's instruction because the replica reverted landed files at 11:03Z without a lost copy. `L/restore.sh [--write]` compares each live file with its landed digest and copies the candidate back when the live file is a plain revert to `HEAD`; a file changed otherwise is reported for a rebase (`L/relanding.sh`).

## 6. Final live digests

Compared at 2026-12-14 11:31Z, after the last proof: all 23 live files equal their landed digest, which is the digest column of the table in §3 (the same values as `L/landed.tsv`). The proofs of §3 were each taken on exactly these digests (`prove.sh` records the digest it proves). The two files the revert had taken (dairy-cow, vacuum-cleaner) were re-landed to the identical digests and proven again.
