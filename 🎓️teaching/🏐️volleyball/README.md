# 🏐️ Volleyball

Teaching subject of `volleyball.semio-tech.com`: indoor 5-1 and beach volleyball explained from the player's perspective with a deterministic 2D and 3D simulation. Staffage assets are consumed read-only from `🏛️architecture/🧍️staffage`. The plan is in the ticket `🏛️architecture.md`.

## Website

- `repo run @teaching/volleyball-site:dev` serves the site locally on port 6074.
- `repo run @teaching/volleyball-site:build:release` builds the static site into the repository's products store. The package's `.🧾️store/build.json` receipt records its path.
- `repo run @teaching/volleyball-site:stage-release:release` builds and verifies the release, then exports the public files to `🌐️site/📦️packages/🟦️typescript/dist/release/site` for static hosting at `volleyball.semio-tech.com`.
- `repo run @teaching/volleyball-site:test` runs the site suite. `repo run @teaching/volleyball-site:typecheck` checks its TypeScript.
- `repo tools setup toolchains playwright` provisions Chromium. `repo run @teaching/volleyball-site:test-browser:release` builds and verifies the release artifact on desktop, tablet and phones.

## Layout

| Path | Content |
|---|---|
| `🧬️schema/<domain>/🔣️.json` + `🟦️.ts` | Normative JSON Schema (draft 2020-12, `$id semio.volleyball.<domain>/v1`) and its typed twin; schema first |
| `🗂️catalog/<domain>/🔣️.json` | Handcrafted data validated by the schema; every number carries unit, kind (`rule`, `literature`, `calibrated`) and source |
| `🔨️modules/📐️units` | `Vec3`, vector algebra, constants (g 9.80665, ρ 1.204, ν 1.516e-5), seeded random, linear solve; no dependencies |
| `🔨️modules/🏐️ball` | Ball flight: drag crisis, Magnus, knuckle (float), spin decay, RK4, floor and sand impact, net crossing, `solveLaunch`, cancellable batch |
| `🔨️modules/🔄️rotation`, `🎬️rally`, `🎥️camera` | Rotation systems, event-sourced rally choreography, cameras (other owners) |
| `📦️packages/🟦️typescript` | `@teaching/volleyball`: the barrel `🟦️.ts` re-exports every module explicitly; `📋️project.json` has `test` and `typecheck` |
| `🧪️tests/<case>/{🟦️.ts,🐍️.py,🥒️.feature}` | Vitest suite, Python oracle that writes the fixture, language-agnostic Gherkin |
| `🧫️fixtures/<case>/🔣️.json` | Vectors written by the oracle, read by every implementation |
| `🔮️oracles/🔣️.json` | Test-only third-party oracle registry (numpy, scipy) |

## Conventions

- **The frame of the subject** (every module, renderer, camera, content and rally agent): metres, right-handed, origin at the court centre on the floor, `x` along the long axis toward the OPPONENT side (net plane `x = 0`, our court at negative `x`), `y` up (floor `y = 0`), `z` to the right of a player on our side facing the net; vectors are `{ x, y, z }`; angular velocity in rad/s with the right-hand rule.
- Deterministic: no clock, no `Math.random`; randomness comes from a seed carried in the state (`createWake(seed)`).
- No runtime dependency outside this repository; scipy and numpy are oracles under `🧪️tests` only.
- Texts are `{ en, de }` with no default language.
- Run: `repo run @teaching/volleyball:test`, `repo run @teaching/volleyball:typecheck`; oracle: `.venv/bin/python 🧪️tests/🏐️ball-flight/🐍️.py [--write|--check]`.

## Court frame and rotation

Normative for `🧬️schema/🏟️court`, `🧬️schema/🔄️rotation`, `🗂️catalog/🏟️courts`, `🗂️catalog/🔄️systems` and `🔨️modules/🔄️rotation`; it replaces the generic axes bullet above wherever a court is involved.

- Metres; origin at the court centre on the floor; `x` along the long axis toward the OPPONENT side, so the net is the plane `x = 0`, our half is `x` in `[-9, 0]` indoor and `[-8, 0]` beach and the opponent half is its mirror; `y` up; `z` to the right of a player on our side who faces the net. Right-handed: `x × y = z`. Catalog points are floor positions `{ x, z }`.
- Zones as the FIVB numbering seen facing the net: front row 4 (left, `z < 0`), 3, 2 (right, `z > 0`); back row 5, 6, 1. Zone centres: front `x = -1.5`, back `x = -6`, lanes `z = -3, 0, 3`.
- Rotation `Sk` is named by the setter zone. A side-out moves every player one zone clockwise (2 to 1, 1 to 6, 6 to 5, 5 to 4, 4 to 3, 3 to 2), so `S1` is followed by `S6`. Order around the court in rotation `S1`, zone 1 to 6: S, OH1, MB1, OPP, OH2, MB2; the libero replaces the back-row middle blocker.
- FIVB 2025-2028 rule 7.4 is checked at the moment of the service hit with the feet and only for the RECEIVING team: the front-row player of a lane is strictly closer to the net than the back-row player of the same lane (2 vs 1, 3 vs 6, 4 vs 5) and each row is ordered 4 < 3 < 2 and 5 < 6 < 1 from left to right. The serving team is free (only the half court boundary, the server stands behind the end line), so the catalog serves from base defence with the setter already releasing. Receive formations hold with a margin of 0.1 m.
- Oracle: `python 🧪️tests/🔄️rotation/🐍️.py [--check]` (shapely half-plane containment plus an independent ring simulation).
