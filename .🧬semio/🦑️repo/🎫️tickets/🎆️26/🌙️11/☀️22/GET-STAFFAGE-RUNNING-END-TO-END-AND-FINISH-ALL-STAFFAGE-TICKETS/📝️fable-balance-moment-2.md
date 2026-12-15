# 📝️ Lane fable-balance-moment-2: the clips lane fable-balance-moment left open

Scope: the clips of `📝️fable-balance-moment.md` §4 (labrador trot, mallard waddle, pigeon walk, fox pounce, goat browse-rear, red-squirrel bound, roe-deer bound, dancer, skateboarder, e-scooter-rider, cyclist, wheelchair-user, courier-with-hand-truck, worker-with-pallet-jack, the volleyball clips). The rule, its tolerance and every test were left alone. No drawing (representation) and no non-key pose was changed.

## 1. Result

Six assets landed. Three of them pass the gate completely; three are better but still refused at instants named below. Ten assets are unchanged: for each the reason is in §3.

| Asset | Clip | Refused before → after (9 samples) | `--moments gate` | check | `r3-validate --volumes` | silhouette `--poses` (PASS→FAIL) | Live digest (sha256, 16) |
|---|---|---|---|---|---|---|---|
| worker-with-pallet-jack | pull-walk | 226/226 → 0 | ✓ | ✓ | VALID | 0 (9 PASS 3 FAIL before and after) | `88776fceaec043d9` |
| labrador-dog | trot-cycle | 20/137 → 0 | ✓ | ✓ | VALID | 0 (12 PASS) | `afc510e3341243e5` |
| red-fox | mousing-pounce | 8/108 → 0 | ✓ | ✓ | VALID | 0 (9 PASS) | `cf25178b0dafa726` |
| cyclist | pedal-cycle | 24/373 → 0 | ✗ (brake-and-stop) | ✓ | VALID | 0 (16 PASS) | `abf6caeeb7f0956b` |
| cyclist | brake-and-stop | 1/65 → 1 | | | | | |
| courier-with-hand-truck | push-walk | 226/226 → 17 | ✗ | ✓ | VALID | 0 (11 PASS 5 FAIL on my copy from the start, 16 PASS after: another lane redrew it meanwhile) | `c1051e4b9f389a60` |
| goat | browse-rear | 101/135 → 32 | ✗ | ✓ | VALID | 0 (11 PASS 1 FAIL before and after) | `291bb4acfbe3194e` |

Every landed file was compared with its candidate (`🗑️generated/fable-balance-moment-2/landed/<id>.json`) before the proof, after the proof and at the end: equal each time.

## 2. What was changed and why

### worker-with-pallet-jack, courier-with-hand-truck: the wheels are supports
The walking clips named only the feet as contacts. The 419 kg of pallet truck and load (49 kg of hand truck and parcels) then had nothing under them. The wheel contacts cannot be clip contacts: a planted clip holds its earliest contact still, and a wheel rolls. They are now `structure.supports` (`steer-contact`, `roller-contact`; `wheel-contact-l`, `wheel-contact-r`), which is what the assumptions of both assets already said in words.

This needed one thing outside "clips, contacts, phases, joint limits": the volume rule `volumes-structure-coverage` wants exactly one support solid per support anchor and scale, so each asset got two small support pads per authored scale in `volumes.<scale>.structure` (8 solids each, shaped like the pads of `child-on-kick-scooter`, as thick as the smallest feature of the scale). No drawing and no body solid changed. If the owner of the volumes prefers other pads, only `part: "support"` and `anchor` matter to the rule.

Courier, still refused (17 instants, 0.41–0.45 s and 1.01–1.05 s): in the middle of each swing the leg asks for 37 N·m about the vertical. Both hands hold the truck, so no arm swings against it. The rule gives the standing ball and the two wheels only their torsional friction (about 28 N·m). One trial that let the swinging foot run ahead or behind did not reduce it. A fix needs a counter-rotation of the pelvis or a shorter stride, which is pose and gait work.

### labrador-dog: trot on a narrower track
A trot stands on one diagonal. With the paws 68 and 73 mm beside the midline the strip under the centre of mass was 334 mm long for 330 mm of travel, and the body ran up to 54 mm past its end. Every paw now lands 11 mm further in for the whole cycle (no paw slides), and the body stands 48–55 mm further back over its paws. A sway of the body instead was rejected: the root has no sideways motion, so the paws would have slid sideways on the ground. 12 mm inward trips `lateral-ambiguous` on the fore pads at 1:50; 11 mm does not.

### red-fox: rocking back before the pounce
The forepaws lift 0.1 s before the hind paws, with the centre of mass 55 mm ahead of the hind paws. The clip has no root motion, so the body can only move over its paws through the root of a pose: two key poses were added (`mousing-rock-back`, root 50 mm back, keys 1.40–1.45 s; `mousing-haunches`, root 105 mm back, keys 1.50–1.60 s), both `key: true` copies of `mousing-crouch` with their own texts, and the legs were solved back onto the paws. The leap stays the ballistic phase it was.
Known flaw: on the haunches the hind legs miss their paw prints by up to 35 mm (the legs are at their reach as they extend for the leap). It was not checked at which key.

### goat: browsing over the hooves
While browsing (2.4–5.0 s) the centre of mass stood 25–45 mm ahead of the hind hooves. The browsing keys now use a key pose `browsing-balanced` (copy of `browsing-upright`, root 100 mm back), hind legs solved onto the hooves with no miss. All browsing instants pass.
Still refused (32 instants): the rise (1.2–2.4 s) and the descent (5.0–6.2 s). The forehooves leave the ground while the trunk is level, 0.26 m of overhang. A goat clears that with a thrust of its forelegs; an asset without inertial forces cannot state it, and a slow version would need a root that moves key by key (many poses) or the hind hooves stepping under the body (new footfalls).

### cyclist: one key out of line
The legs were solved onto the pedals key by key; at eight keys of `pedal-cycle` the solver left the thigh half a degree out of line, and the jolt put the zero-moment point 25 mm sideways (tyre patch ±20 mm). The leg keys are smoothed with a five-key cubic (largest change 0.33° thigh, 0.44° shank, 0.70° foot).
`brake-and-stop` keeps its one refused instant at 0.1 s, where the linear first tenth of a second meets the smooth rest. Easing the first key smoothly starts the bicycle from rest (far worse); the clean fix is one more solved key inside the first tenth, which needs the pedal solver of the asset.

## 3. Not changed

| Asset, clip | Refused (9 samples) | Why it is open |
|---|---|---|
| mallard-duck waddle | 64/84 | Quasi-static asset, but in single support the centre of mass travels 98 mm over a 58 mm foot and stands 13 mm beside it. No static version exists short of a lurching body. Switching the asset to inertial dynamics breaks force balance in `waddle`, `paddle`, `dabble` (measured in memory). |
| pigeon walk-cycle | 134/177 | Same: 56 mm of travel over a 34 mm foot, 5 mm beside it. Inertial dynamics: `walk-cycle` and one instant of `take-off` fail force balance. |
| red-squirrel bound | 12/15 | A bound has no static phase (centre of mass 0.1 m behind the hands, then ahead of the feet). Inertial dynamics breaks only this clip, so the asset can switch; the bound then needs braking and thrust keyed on denser keys (7 keys today, mixed ground modes). Not attempted. |
| roe-deer bound-cycle | 67/101 | At 0.72 m/s with one pair of hooves at a time the centre of mass is 0.15–0.4 m from the stance pair throughout. Needs a re-authored gait (all four hooves in stance plus flight); inertial dynamics also breaks `walk-cycle` (36 instants). |
| skateboarder ollie | 50/169 | Trial reached 31: hips 0.21 m back over the rear truck for 0.40–0.57 s. Not landed: the feet miss the deck by 26 mm, and the 80 ms on the tail (0.21 m behind the axle) cannot be stood on. In a real ollie the rider is off the deck then. |
| e-scooter-rider kick-start | 43/370 | The kicking leg swings 0.27 m beside a 40 mm tyre line. The only answer is a sideways lean, and a keyed torso lean trips `elevation-lateral` and `lateral-ambiguous` on jacket, head and neck. Needs drawing work. |
| wheelchair-user push-cycle, ramp-roll | 61/385, 120/481 | The stroke throws the trunk at 96°/s. Steering the lumbar lean did not converge (59 and 131). Needs a re-timed stroke. |
| dancer pirouette, plies-and-rises | 33/54, 27/193 | The support foot is on the turn axis but the centre of mass circles it at 56 mm (244 N). The fix is in `passe-releve`, a drawn pose of lane fable-people-poses. |
| volleyball-player, beach-volleyball-player | 21 of 29 clips, 26 of 34 clips | Measured only. Most clips are refused at most instants (runs, jumps and dives on a quasi-static asset). |

## 4. Tools (`🧰️fable-balance-moment-2/`)

- `fix.ts` applies `fixes/<asset>.ts`, keeps every untouched byte, refuses to land when a clip gets worse or `validateAsset` reports something new.
- `steer.ts` steers the zero-moment point into the support by least squares over named controls (`controls.ts`). It worked for the labrador; it did not converge for the inertial wheelchair and e-scooter clips.
- `kit.ts` (`shiftRoot`, `hold`, `rekey`), `smooth.ts`, `supports.ts`, `show.ts`.
- `prove.sh` (gate, check, validate, silhouette, digest), `rows.py`, `silhouette-file.ts` (the silhouette guard on the file before a change).
- `fixes/skateboarder.ts`, `fixes/wheelchair-user.ts`, `fixes/e-scooter-rider.ts` are trials that were not landed.

## 5. Files changed in the catalog

`🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/`:
- `👤️humans/worker-with-pallet-jack/🔣️.json`
- `👤️humans/courier-with-hand-truck/🔣️.json`
- `👤️humans/cyclist/🔣️.json`
- `🐕️animals/labrador-dog/🔣️.json`
- `🐕️animals/red-fox/🔣️.json`
- `🐕️animals/goat/🔣️.json`
