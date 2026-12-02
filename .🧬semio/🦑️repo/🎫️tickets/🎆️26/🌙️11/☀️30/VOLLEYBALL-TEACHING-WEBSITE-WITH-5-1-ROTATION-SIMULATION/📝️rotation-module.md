# 📝️ Rotation module

Files (under `🎓️teaching/🏐️volleyball/`): `🧬️schema/🏟️court/🔣️.json`, `🧬️schema/🔄️rotation/🔣️.json`, `🗂️catalog/🏟️courts/🔣️.json`, `🗂️catalog/🔄️systems/{5-1,beach-2}/🔣️.json`, `🔨️modules/🔄️rotation/🟦️.ts`, `🧪️tests/🔄️rotation/{🟦️.ts,🐍️.py,🥒️.feature}`, `🧫️fixtures/🔄️rotation/🔣️.json`, entry `volleyball-shapely-overlap` in `🔮️oracles/🔣️.json`, export line in the package barrel, README section "Court frame and rotation". Catalog data is produced by `build-courts.py` and `build-systems.py` in this ticket (inputs, kept).

## Coordinate frame

Metres, origin at the court centre on the floor, `x` toward the opponent (net at `x = 0`, our half `[-9, 0]` indoor, `[-8, 0]` beach), `y` up, `z` right of a player on our side facing the net; right-handed. Points are `{x, z}` floor positions (module output `Vec3` with `y = 0`). Zones: front 4 (`z < 0`), 3, 2 (`z > 0`); back 5, 6, 1. Rotation `Sk` named by setter zone; side-out 2→1→6→5→4→3→2, so S1→S6→S5→S4→S3→S2→S1. Zone order in S1: S, OH1, MB1, OPP, OH2, MB2 (zone `z` of `Sk` holds `zoneOrder[(z-k) mod 6]`).

NOTE: `🔨️modules/📐️units/🟦️.ts` and the README convention bullet describe `x` across, `y` along, `z` up. That differs from this frame; the README section states which frame applies to courts and rotations. Rotation outputs are `Vec3` with the court frame (`y` up = 0 on the floor).

## Public API (`🔨️modules/🔄️rotation/🟦️.ts`, re-exported by the package)

- Data: `FIVE_ONE`, `BEACH_PAIR`, `SYSTEMS`, `systemById`, `ZONES`, `FRONT_ZONES`, `BACK_ZONES`, `ROTATION_CYCLE`, `INDOOR_HALF`, `BEACH_HALF`.
- Rotation: `rotate(r)`, `nextRotation(system, r)`, `rotationName`, `rowOf(zone)`, `lineup(system, r)`, `courtLineup(system, r, phase)` (libero replaces the back-row MB; MB in zone 1 serves in phase `serve`), `zoneOf(system, r, role, phase)`.
- Legality (FIVB 2025-2028 rule 7.4: only the RECEIVING team must be in rotational order at the service hit): `overlapViolations(positions, r, {margin=0, system, half})` returns `{rule: 'front-back'|'left-right'|'out-of-court', roles}[]` sorted by `violationKey`; strict inequalities on feet; libero in the line-up iff `L` has a position; no server exemption. The serving team is free: `serveViolations(system, positions, r)` / `courtViolations(positions, half, exempt)` check only the half-court boundary (the server, `serverOf`, stands behind the end line). No overlap rule on sand.
- Formations: `formation(system, r, phase, {serving?, passer?})` for `receive|serve|base-defense|attack|transition`. `receive` is the explicit legal catalog formation (margin 0.1 m); `serve` is the free serving formation: base-defence slots pre-positioned, the back-row setter already releasing to (-3.4, 2.6), the server at (-9.6, 3.4); the other phases are role-based switch targets keyed `<kind>-<row>`.
- `playerView(system, role, {rotation, phase, serving?, passer?})` returns `{onCourt, zone, start, target, next, path[], explanation{en,de}, nextExplanation, substitute, afterSideOut{rotation,start,explanation}}`. Phase flow: receive → (transition) → attack; serve → base-defense → transition → attack → base-defense.
- Beach: `sideSwitchDue(system, totalPoints, set)` (every 7 in sets 1 and 2, every 5 in set 3); signals in `BEACH_PAIR.signals` (line, angle, no-block, read).

## Sources

FIVB Official Volleyball Rules 2021-2024 (Rule 1 court, Rule 2 net and posts, Rule 7.4 positions, Rule 7.6 rotation, Rule 19 libero) and 2025-2028; FIVB Beach Volleyball Official Rules 2021-2024 and 2025-2028 (court 16 x 8, net 8.5 m, side switch 7/5). Article numbers are from the 2021-2024 edition and are to be verified against the edition in force; the substitution and libero replacement zone depths outside the sideline and the beach hand-signal meanings are indicative or convention (marked in the catalog notes and sources).

## Verification

- Vitest `rotation`: 33 tests green (`vitest run --config ../../🧪️tests/🎚️config/🟦️.ts rotation` in the package dir; the repo MCP was not used). Oracle: `python3 🧪️tests/🔄️rotation/🐍️.py [--check]` (shapely 2.0.7 locally; the repo venv lacks shapely, root pyproject pins >=2.1.2), 600 seeded vectors, 26 percent legal.
- Typecheck: the rotation files are clean; the package currently fails on `🎥️camera` (not owned here).

## 2025-2028 update

Per `📝️rules-verification.md`, the serving team is no longer subject to the overlap rule. `overlapViolations` lost its `server` option, `serveViolations`/`serverOf` were added, the 5-1 serve formations are derived from base defence (builder `build-systems.py`), the oracle checks the receiving team for order and the serving team for the boundary only (600 vectors, 35 percent legal), and tests and feature were updated.
