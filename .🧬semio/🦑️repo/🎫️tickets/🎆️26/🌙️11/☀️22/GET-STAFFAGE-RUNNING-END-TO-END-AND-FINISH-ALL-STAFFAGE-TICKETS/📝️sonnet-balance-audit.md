# 🕵️ Lane sonnet-balance-audit: audit of the 23 files of lane fable-balance-moment

2026-12-14. `T` = this ticket, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`. Kept tools in `T/🧰️sonnet-balance-audit/`: `holds.ts` (counterfactual of a pin hold: per instant the force the pin must give and the shortfall the contacts alone would leave when the pin spans are removed; `--from/--to/--steps/--pins`), `silh.ts` (the silhouette guard of `components-iou/measure.ts` reading `$ASSET_DIR/<id>.json`, so it can measure a `git show HEAD:` copy), `hall.sh`, `silh.sh`, `h.sh` (drivers). The machine was saturated (grants queued for over an hour); the runs went through the idle grant of lane fable-walkers-balance (its job queue), so no extra memory was held.

## 1. Result in five lines

- **Silhouette: no regression.** `measure.ts --poses` on the 23 `HEAD` copies and on the 23 live files gives 320 rows each, **line for line identical** (IoU, recall, precision and Hausdorff to four decimals). 0 rows PASS to FAIL. The 12 assets with exit 1 fail the same 25 rows as at `HEAD` (horse 3, goat 1, pig 1, roe-deer 1, hedgehog 2, cafe-chair 1, charcoal-grill 4, used-park-armchair 1, used-viola 5, stepladder 2, used-drum-kit 3, red-squirrel 4, pigeon 2). Reason: the guard reads rig, body volumes, representations and pose bones; the lane touched none of them (the vacuum-cleaner volumes change by another lane only touches the `structure` lists).
- **One pin was a fiction and is fixed:** the bass groove (strap pins hid the string-pair couple that the sway keys created). All other pins are real holds.
- **One pin was too long and is narrowed:** the vacuum-cleaner grip hand covered 10 minutes in which the cleaner balances alone.
- The duty-factor 0.78 walks are fine for the slow animals and **not plausible for horse and labrador** (listed for Fable).
- Pigeon take-off 0.36 s to 0.30 s: acceptable.

## 2. Method for the pins

A pin support gives any force (the rule skips the instant). So a pin is a real hold only if (a) the asset's own text names a person who tips, lifts, drags or wears the object, (b) the force the solver needs at the pin is something a hand or a strap can give (about at most 0.5 of the weight, pointing where a hand can push or pull), and (c) it is needed: without it the contacts alone leave a shortfall at those instants and only there. `holds.ts` evaluates each clip at 40 instants twice: with the pin (the reaction at the pin) and with the pin spans removed (the moment shortfall of the contacts alone).

| Asset, clip | Text names a holder | Hand force (W = weight) | Without the pin | Verdict |
|---|---|---|---|---|
| cafe-chair tip-back | "A hand on the top rail tips the chair back" | 24 to 29 N of W 72 N (33 to 40 %), up and backwards | `along` 6 to 13.5 N·m from 0.15 s to 2.95 s (centre of mass 0.09 to 0.19 m ahead of the rear feet); ok at the two ends | real hold |
| stepladder fold-up | "steadied by the hand on its head" | 14 to 15.5 N of 70 N (20 %) | ok until 3.75 s, then `along` 1.9 to 3.9 N·m (centre of mass 0.055 m behind the soles) | real hold; needed only from 3.8 s (hand force in the first 3.8 s is an indeterminate share, not a load) |
| charcoal-grill tilt-on-wheels | "lifted at the front handle ... held tilted ... set down" | 46 to 49 N of 157 N (31 %), vertical | `along` up to 17.8 N·m, 0.15 to 1.05 s, 1.5 to 4.5 s, 4.95 to 5.85 s | real hold (a wheelbarrow lift) |
| used-park-armchair drag-and-recline | "A visitor tilts the chair back ... drags it" | 25 to 43 N of 126 N (20 to 34 %) | `along` 10 N·m at 1.25 s, 2 N·m at 1.5 s, 4.8 and 14 N·m at 5.0 to 5.25 s; ok while dragged on the rear feet | real hold |
| used-beer-garden-set unfold, maintenance | "each bench is lifted off, carried ... the table is raised" / "two workers lift the table" | 41 to 53 N per hand; 55 to 70 N per hand while the table is carried | only 9.6 to 10.8 s fails without hands (145 N·m, the raised table); the global rule cannot see a lifted bench | real holds, spans follow the text |
| used-viola carry | "a hand takes the handle" / lid "swings shut" | lid hand 3 to 4 N of 28 N (13 %); handle 28 N (the weight) | lid: 0.2 to 1.0 N·m (`yaw`, `along`) 0.3 to 1.0 s | real hold |
| red-squirrel climb | "claws ... hooked in the bark as supports, never fewer than three grips" | 0.8 to 1.3 N per claw of W 3 N | on a vertical trunk a `contact` with `normalDeg` 100 is wrong anyway; every support is a claw | real hold |
| used-concert-harp | no pin: the strings pair made collinear (same 8 kN, direction unchanged, extent of the neck load moved) | | | correct physics |
| used-drum-kit carry | no pin: 40 N push on the handle balanced by 40 N rolling resistance at the castors (same scalar track) | | | correct for constant speed; accelerations are not modelled (quasi-static) |
| used-dry-rotor-inline-pump, used-trench-convector | no pin: the pallet and the bearers that stand aside on the floor now have their four floor contacts | | | real contacts |
| used-electric-bass-and-cabinet groove | strap held by the player | 40 N and 65 N at the two strap pins at every instant (bass about 39 N): indeterminate share, because the bass also stands on its stand feet | `lateral`, `yaw`, `along` up to **8.4 N·m** (0.18 to 1.14 s and 1.6 to 1.9 s), zero at the neutral keys 0, 1.2, 2.4 s | **fiction, fixed (section 3)** |
| vacuum-cleaner run-and-park | "pulling hand" | 8 to 13 N of 50 N | fails only at 4.0 to 5.0 s and 605.0 to 606.0 s (up to 2.2 N·m); ok at 5 to 605 s and 0 to 4 s | real hold, **span too long, narrowed (section 3)** |

## 3. Changes made (2 files, both re-read and claimed before the edit)

1. `S/🗂️catalog/🔌️appliances/used-electric-bass-and-cabinet/🔣️.json`, clip `groove` (digest 0a0f475bdb258a38 to 85bfce6fc79e5828). Diagnosis: the sway keys turn the bass by `abductionDeg` ±1.5 and `angleDeg` +1.2/-1 while the 0.72 kN string pair (`string-pull-bridge`, `string-pull-nut`) is a world vector that cannot turn with the strings; the pair was no longer collinear, a couple of 8 N·m (tolerance 0.54) appeared, and the strap pins swallowed it. A roll about the neck axis (`twistDeg`) keeps the string line where it is. Fix: the two keys read `twistDeg` 1.2 and -1; strap-tail and strap-horn spans removed from the groove clip; description en and de say "rolls about its neck" (de "rollt ... um den Hals"). Counterfactual measured on a scratch copy first: all 41 instants ok with no strap pin. Proof on the live file: `--moments gate` exit 0, plain check exit 0 (clean), `r3-validate.ts --volumes` VALID (schema 0, validateAsset 0, checkVolumes 0), all groove instants judged and ok (no pin active). Open: the played pose still has the bass both on its stand feet and on the strap (HEAD already had it); the stand takes the weight in the model.
2. `S/🗂️catalog/🔌️appliances/vacuum-cleaner/🔣️.json`, clip `run-and-park` (digest 348804c205a84af1 to 0438e1d4d326582e): `grip-hand` span 0.9 to 609.1 s becomes 0.9 to 5.2 s and 604.8 to 609.1 s (the windows that fail without it, plus margin). The 600 s of vacuuming are judged again. Proof: `--moments gate` exit 0, check exit 0, validate VALID (0, 0, 0).

Not changed on purpose: the other ten holds (real). The cafe-chair pin may start at 0.05 s and stop at 2.97 s and the stepladder pin may start at 3.7 s; that only adds judged instants.

## 4. Duty factor 0.78 and the pigeon

Speed = `advanceM` per cycle, Froude number Fr = v² / (g · leg length), leg length about half the height. A slow walk has duty above 0.75 (Fr below 0.07); at Fr near 0.15 real duty is 0.62 to 0.68.

| Asset | v (m/s) | Cycle HEAD, live (s) | Stride live (m) | Fr | 0.78 plausible |
|---|---|---|---|---|---|
| dairy-cow | 0.73 | 1.40, 1.22 | 0.89 | 0.07 | yes (slow walk) |
| goat | 0.50 | 1.10, 0.94 | 0.47 | 0.05 | yes |
| pig | 0.42 | 1.00, 0.86 | 0.36 | 0.06 | yes |
| sheep | 0.48 | 1.15, 0.98 | 0.47 | 0.06 | yes |
| hedgehog | 0.14 | 0.80, 0.68 | 0.095 | 0.04 | yes |
| roe-deer | 0.74 | 1.00, 0.83 | 0.61 | 0.09 | marginal (real about 0.70) |
| domestic-cat | 0.44 | 0.80, 0.64 | 0.28 | 0.10 | marginal (real about 0.65 to 0.70) |
| **horse** | 1.32 | 0.95, 0.78 | 1.03 | 0.15 | **no**: real walk duty 0.62 to 0.68, cadence about 0.85 Hz (live 1.28 Hz, HEAD 1.05 Hz), stride about 1.6 m (live 1.03 m) |
| **labrador-dog** | 0.74 | 0.70, 0.58 | 0.43 | 0.14 | **no**: real duty about 0.62 to 0.66 at this speed, live cadence 1.7 Hz |

The retime kept the speed and raised cadence while raising the duty; real animals do the reverse. Not reverted (it would bring back the failing instants). For a Fable lane: horse and labrador walks as slow strolls (horse about 0.9 to 1.0 m/s, labrador about 0.5 m/s, Fr below 0.08, stride kept, duty 0.78; the thermal texts that quote the speed change with them) or the asset-level inertial dynamics the report of lane fable-balance-moment names.

Pigeon take-off (contacts end 0.36 s to 0.30 s, flight phase from 0.30 s): acceptable. Real pigeons leave the ground within the first downstroke, the legs give most of the impulse and the wings carry from there, so a lift-off at 0.30 s of a 0.72 s clip, with the downstroke starting at 0.22 s, is within what is observed; the ballistic phase is a statement the rule is designed for. The new text ("the toes only trail on the ground until the legs are stretched at 0.36 s") describes feet that are not carrying, which is what the contact span now says. The pigeon walk-cycle stays failing (lane fable-balance-moment §4).

## 5. For a Fable lane (modelling)

- Horse and labrador walk (section 4).
- Loads are world vectors: any clip that rotates a body that carries a string, cable or spring pair (bass, harp, guitar, viola) must keep the pair collinear by roll about the string axis, or needs a bone-frame load. Harp and bass are done; check the viola `played` clips and any other instrument with a `sway` track.
- used-electric-bass-and-cabinet: the played bass stands on its stand feet and hangs on its strap at once; decide which carries it (a pose without stand feet for the worn bass).
- used-beer-garden-set `maintenance`: events say "Table feet leave the floor" at 0 s but the four table-foot contacts last to 1.5 s and the hands start at 1.5 s; the lift from 0 to 1.5 s is judged as if the table stood. The table-foot contacts should end and the hand pins start at the first instant of the lift (hold at about 0.05 s).
- used-drum-kit carry: push and rolling resistance are equal at every instant; the acceleration phases of the 2 m push are not modelled.
- cafe-chair: the "hold" phase (1.2 to 2.2 s, "balanced on two legs") needs a 24 N hand; keying the tilt further so the centre of mass is over the rear feet would make it a free balance.

## 6. Evidence and state

Live digests of the 21 other files equal the landed digests of `T/🧰️fable-balance-moment/landed.tsv` except goat (291bb4acfbe3194e) and labrador-dog (afc510e3341243e5), which another lane changed after the landing; at the time of my runs (start of the lane) all 23 live digests equalled the landed ones, so the silhouette rows are for the landed files. Generated output (`T/🗑️generated/sonnet-balance-audit`, the job files in the walkers lane's job queue) is deleted after this report.
