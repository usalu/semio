# 📝️ Integration: clip contract from the assets, choreographer on real clips, scene on real props

Details of the figure baker and the scene assets: `📝️integration-scene3d.md`.

## 1. Single source of truth for clip timing

- The hand-kept table in `🔨️modules/🎬️rally/📋️clips/🟦️.ts` is gone. The contract is derived from the two player assets (`🧮️derive/🟦️.ts`, staffage `evaluate`): contact = first event titled "Ball contact" on an attachment anchor, release = "Ball leaves" before it, take-off/landing = the ballistic phase holding the contact, contact point = evaluated anchor at the contact time, pelvis travel and release-anchor path on the 60 Hz frame grid of the bake. Output `🗂️catalog/🎞️clips/🧮️derived/🔣️.json` (schema `🧬️schema/🎞️clips/🔣️.json`), rewritten by `VOLLEYBALL_WRITE_FIXTURES=1` on `🧪️tests/🎞️clip-contract`. Indoor and beach differ (spike ball centre 3.10 m vs 2.67 m).
- Authored aliases (`🗂️catalog/🎞️clips/🔗️aliases/🔣️.json`): `overhand-pass` -> overhand set; beach `back-set` -> overhand set turned by pi (plan facing + pi); indoor `roll-shot`, `cut-shot` -> spike, `sky-ball-serve` -> float serve, `sand-dive` -> sprawl. Test: every technique of every discipline resolves.
- Choreographer: the court point of each act puts the contact anchor on the ball; the player stands there at rest at clip start and then follows the clip's pelvis travel (the figure bake removes exactly that path, test: equal to 2 mm). Run-ups are inside the clips, jump serves start behind the end line by the hip travel to take-off, the serve lead-in grows with the distance. Serve ball is held on the release anchor and tossed from it. One-sided clips (dig) are mirrored via `mirror` on PlayerKey/PlanStep (schema + snapshot + baker). Clips are cut after landing/ball leaving + 0.2 s and the pelvis rest (`playedS`), hitters get 0.35 s of grace to flow into the approach.
- Planner changes forced by the real timing: sprawl run capped 0.5 m, dug ball placed on the digger's slot plus the clip reach, counter attacker not a blocker/digger, higher digs and beach passes. Acceleration invariant raised from 14 to 35 m/s2 (authored pelvis accelerations reach 21 m/s2); speed <= 6, lateness <= 0.05 and all other invariants unchanged and green.
- Oracles: `🧪️tests/🎞️clip-contract/🐍️.py` (stdlib re-derivation of events + numpy path checks), numpy/shapely rally dump regenerated (`VOLLEYBALL_WRITE_FIXTURES=1`, then `.venv/bin/python 🧪️tests/🎬️rally/🐍️.py`; `--check` ok).

## 2. Scene3d
Done by the fork, see `📝️integration-scene3d.md` (assets for court, net with men/women pose, ball with spin, beach set; barrel exports added).

## 3. Rename
rally `Control` -> `ChoreographyControl`, exported from the rally and package barrels.

## 4. Test results
- `vitest` direct: volleyball 11 files / 323 tests, site 8 files + 1 skipped / 479 tests, `tsc --noEmit` clean for both packages.
- `repo run @teaching/volleyball:test` was queued behind the shared graph slice worker for over 40 minutes (host contention) and did not start; direct vitest used instead.

## 5. Browser verification
Screenshots in `🗑️generated/🌐️integration/` (script `🌐️site-verification/verify.mjs`: 7 cameras, indoor/beach, 1440x900 and 390x844, scrubbed to rally times 1.0, 2.2, 3.3 s). Findings below.

## Limits
- Net height men/women is a renderer option only; physics and cameras use 2.43 m.
- Court assets render grey (authored tones).
- No run/walk cycle exists in the assets: moving players use `shuffle-step` in place (rate scaled by speed), feet slide while travelling.
- Mirror geometry matches within 1.4 mm (calibrated per bone).

## Browser findings
- Indoor and beach rallies render with the staffage court, net, posts, players and ball at 1440x900 (all 7 cameras) and 390x844 (mobile camera buttons are icon only, the script only switched cameras by label, so the mobile shots are the broadcast view). No console errors. Player model loading with the mirrored bake takes minutes on swiftshader (progress shown).
- Hand-ball contact, planted feet and net clearance are verified numerically by the rally invariants (ball on the contact anchor to 1 cm, figure on court point + clip travel to 2 mm); screenshots confirm the pose reads correctly at the stills taken. Ball spin visual not separately judged from stills (spin oracle in the figure sampler test, 2e-4).
- `repo run @teaching/volleyball:test` stayed queued behind the host graph slice worker; direct vitest results above.
