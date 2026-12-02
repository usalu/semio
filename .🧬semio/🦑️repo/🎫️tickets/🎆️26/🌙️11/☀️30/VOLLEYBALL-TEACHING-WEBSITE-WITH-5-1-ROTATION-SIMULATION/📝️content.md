# 📝️ Volleyball Content: Techniques, Rules, Lessons

Package root `🎓️teaching/🏐️volleyball/`. All texts are `{en, de}`, no default language. Emitter scripts (one-shot, kept as inputs): `🛠️content/{techniques,rules,lessons}.py`.

## Files

| Path | What |
|---|---|
| `🧬️schema/🎯️technique/🔣️.json`, `🗂️catalog/🎯️techniques/🔣️.json` | 26 techniques, 4 sources |
| `🧬️schema/📜️rules/🔣️.json`, `🗂️catalog/📜️rules/{indoor,beach}/🔣️.json` | 42 indoor and 24 beach rules in sections |
| `🧬️schema/📚️lesson/🔣️.json`, `🗂️catalog/📚️lessons/🔣️.json` | 12 lessons (7 role, 4 beach, 1 concept) and 40 glossary terms |
| `🧪️tests/📚️content/{🟦️.ts,🐍️.py,🥒️.feature}` | ajv (test only) and jsonschema oracle, cross-document laws |
| `🔮️oracles/🔣️.json` | added `volleyball-jsonschema-content` (jsonschema from the staffage `schema` uv group) |

## Contracts the site and simulator can rely on

- Technique: `launch.{speed m/s, angle deg above horizontal, spin {kind, rate rad/s, axis}}` for a ball travelling toward +x (topspin axis `(0,0,-1)`, backspin `(0,0,1)`, sidespin `(0,1,0)`; mirror for the other side), `contactHeight` as a fraction of standing body height, `timing {event, anchor, offsetMs}`. Every range has `basis` literature (with source ids) or authored-estimate. Serve and spike speeds are tagged literature; spin rates, timing and most angles are authored estimates.
- Clip mapping: underhand serve and pokey use `float-serve` and `tip` (no dedicated clip), quick/high-outside sets use `overhand-set`, all blocks `block-jump`, sprawl and pancake `sprawl`, sky ball `sky-ball-serve`.
- Lesson state `{system, rotation, phase, role}` uses the ids of `semio.volleyball.rotation/v1`: rotation k is `Sk`, named by the setter zone (the setter stands in zone k; side-outs visit 1, 6, 5, 4, 3, 2), phases `receive|serve|base-defense|attack|transition`, roles `S OPP OH1 OH2 MB1 MB2 L` and beach `P1 P2` (rotations 1 and 2). Role lessons list rotations 1 to 6 by id (titles `Rotation S1`..`S6`, German `Z1`..`Z6`).
- 5-1 line-up used in the narratives (zoneOrder of the rotation schema): in rotation k the zones from the setter clockwise are S, OH1, MB1, OPP, OH2, MB2. The libero plays for MB2 in rotations 1, 2 and 6 (zones 6, 1, 5) and for MB1 in rotations 3, 4 and 5 (zones 5, 6, 1); in rotations 2 (MB2) and 5 (MB1) the middle in zone 1 serves, the libero is only on for receive.
- Rule scenes: `{kind, system?, rotation?, phase?, role?}` hint for the simulator.

## Verify before release

- Rule numbers were verified against the FIVB 2025-2028 PDFs; see `📝️rules-verification.md`.
- Technique sources: three remain (FIVB coaches manual 2012/2016, USAV CAP edition year unverified, Czimek and DVV 2017). No page numbers are cited.
- German terms follow DVV usage (Zuspieler, Diagonalspieler, Außenangreifer, Mittelblocker, Libero, Aufschlag, Annahme, Pritschen, Baggern, Block, Abwehr).

## Test run

`vitest run --config 🏐️volleyball/🧪️tests/🎚️config/🟦️.ts 📚️content` from `🎓️teaching`: 13 passed, jsonschema oracle agrees (techniques 26, rules 42/24, lessons 12, glossary 40, states 98).
