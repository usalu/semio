# 📝️ Rules and Content Verification (FIVB 2025-2028)

Sources read in full text: FIVB Official Volleyball Rules 2025-2028 (EN v05, 89 pp.), FIVB Official Beach Volleyball Rules 2025-2028 (EN v01, 72 pp.), both `fivb.com/wp-content/uploads/2025/..`; the FIVB rule-change tables 2021-2024 to 2025-2028 (dated 2025-02-06); the FIVB Coaches Manual Levels I and II. Emitters edited and re-run: `🛠️content/rules.py` (via `fix-rules.py`), `techniques.py`, `lessons.py`, `fix-sources.py`, `build-courts.py`, `build-systems.py`. The schema allows one number per rule, so the primary article is stored; sibling articles are named in the text.

## Rule changes 2025-2028 now reflected

| Change | Article | Where |
|---|---|---|
| Only the receiving team must stand in rotational order at the service hit; the serving team is free (7.4); after the service hit both teams move freely (7.4.4) | indoor 7.4, p. 25 | `overlap`, `positional-fault`, new `serving-team-free`, glossary, concept lesson |
| Only a ball from the first team hit that crossed through the external space may be played back; second or third hit crossing outside the antennae is out at once (10.1.2.1-10.1.2.3; 8.4.4 beach) | indoor p. 29, beach p. 24 | new `external-space` (indoor), `antennae` (beach) |
| Simultaneous contact over the net that becomes extended may be completed above the opponent court, play continues (9.1.2.3) | indoor p. 28, beach p. 23 | new `extended-contact` (both) |
| Serving team: no hands above the head during service until the ball passed the net (12.5.3) | indoor p. 35, beach p. 29 | `service-screen` |
| Reaching beyond the net: indoor 11.1.2 "After an attack hit ..."; beach 11.1.2 "During an attack hit ..." and 11.4.1 "touches the ball or an opponent before or during the attack hit" | indoor p. 30, beach p. 25, 26 | `reach-over-net`, beach `net-touch` |
| Libero re-designation wording (19.4.2) and line-judge duties: no effect on teaching content | indoor p. 46 | none |

## Corrections of wrong numbers and statements

Indoor (`rules/indoor`):

| Rule id | Was | Now | Source |
|---|---|---|---|
| `lines-and-zones` | 1.3, "3 m from the net" | 1.3.4, rear edge of the attack line 3 m from the centre line axis | p. 13 |
| `team-composition` | 4.1, "up to 14 incl. two liberos" | 4.1.1, up to 12 (14 in FIVB senior competitions), incl. up to two liberos (19.1.1) | p. 17, 42 |
| `side-out` | 7.6 | 7.6.2 | p. 26 |
| `positions` | 7.4 | 7.4.1 | p. 25 |
| `overlap` | 7.5, both teams | 7.4.2 (feet per 7.4.3), receiving team only (2025) | p. 25 |
| `positional-fault` | 7.5 incl. "rotation fault" as 7.5 | 7.5 positional (receiving team), rotational fault is 7.7 | p. 25-26 |
| `service-toss` | 12.4 | 12.4.1, 12.4.2 (moving the ball in the hands allowed) | p. 32 |
| `service-zone` | 12.4 | 12.4.3: no touch of court or floor outside zone at hit or take-off; zone 1.4.2 | p. 13, 32 |
| `service-net` | 12.6 | 10.2 and 12.6.2: net serve is in play if it crosses completely through the crossing space | p. 30, 35 |
| `service-screen` | 12.5 | adds 12.5.3 | p. 35 |
| `no-two-in-a-row` | 9.2 | 9.1.1 with exceptions 9.2.3, 14.2, 14.4.2 | p. 28 |
| `catch-throw` | 9.3, "held, lifted" | 9.3.3, text is "caught and/or thrown" | p. 29 |
| `double-contact` | 9.2 | 9.3.4 | p. 29 |
| `block-not-counted` | 14.4 | 14.4.1 | p. 35 |
| `ball-in-out` | 8.3, "net outside the crossing space" | 8.4 (8.3 for in); out also: antennae, ropes, posts, net outside side bands, plane crossed outside crossing space, lower space | p. 27 |
| `net-touch` | 11.3, "or top band" | 11.3.1, 11.4.4: net between antennae or antenna during playing action; top band not mentioned | p. 31 |
| `centre-line` | 11.2 | 11.2.2 | p. 30 |
| `reach-over-net` | 11.1, "after attack he may touch it anywhere" | 11.1.1 and 11.1.2 as above | p. 30 |
| `antenna-fault` | 10.1 | 10.1.1 | p. 29 |
| `back-row-attack` | 13.2 | 13.2.2 (13.2.3) | p. 33 |
| `setter-dump` | 13.3 | 13.3.3 | p. 34 |
| `attack-on-serve` | 13.3, "attack or block" | 13.2.4, attack hit only (block of the serve is 14.5) | p. 34 |
| libero rules | 19.3 | 19.3.1 (role, no attack above net 19.3.1.2, no serve 19.3.1.3, overhand set 19.3.1.4), 19.3.2 (replacements) | p. 42-43 |
| `time-outs` | 15.4, "two 60 s technical time-outs at 8/16" | 15.1, 15.4.1: two 30 s time-outs; technical time-outs are not in the playing rules (competition regulations) | p. 36-37 |
| `substitutions` | 15.6 | 15.6.1 (15.1 six per set) | p. 36-37 |
| `deciding-set-court-change` | 18.2 | 18.2.2 | p. 41 |
| `ball-spec` | "about 0.30 to 0.325" | exact, plus 4.26 to 4.61 psi | p. 18 |

Beach (`rules/beach`):

| Rule id | Was | Now | Source |
|---|---|---|---|
| `no-antennae` | **wrong**: "a beach net has no antennae, play outside the posts" | renamed `antennae`: beach net has antennae (2.4), crossing space, external-space return rule (10.1.2) | bv p. 14, 24-25 |
| `court-size` | 1.1 | 1.1.1 | p. 12 |
| `sand` | 1.2, "at least 40 cm" generally | 1.2.1; 40 cm only for FIVB, World and Official competitions (1.2.2) | p. 12 |
| `ball-spec` | "lower pressure" | 0.175 to 0.225 kg/cm2 (3.1) | p. 15 |
| `no-rotation` | 7.2 | 7.4.1, 7.5.1 (no positions, no positional faults), service order 7.6 | p. 21 |
| `set-21` | 6.3 | 6.2 | p. 20 |
| `side-switch` | 18.2 | 18.2.1 | p. 33 |
| `service-order` | 12.1 | 12.2 | p. 26 |
| `service-zone` | 12.4 | 12.4.3, zone 8 m wide (1.4.1) | p. 15, 27 |
| `service-net` | 12.6, "no antennae to touch" | 12.6.2.1, 10.2; antennae exist | p. 27 |
| `three-hits` / `block-contact` | 14.4 | 9.1 / 14.4.1 (block counts as a hit) | p. 23, 29 |
| `finger-play` | 9.3, "forward or backward along the line of the shoulders" | 13.2.5: trajectory perpendicular to the line of the shoulders (except setting to the partner); 9.2.2.2 no consecutive finger contacts at the first hit | p. 24, 28 |
| `no-open-hand-tip` | 13.1 | 13.2.3 open-handed finger action or fingertips not rigid and together | p. 28 |
| `catch-throw` / `double-contact` | 9.3 / 9.2 | 9.3.3 / 9.3.4 with exceptions 9.2.2.2, 9.2.2.3, 14.4.2 | p. 24 |
| `net-touch` | 11.3 | 11.3.1, 11.4.1, 11.4.3 | p. 25-26 |
| `under-net` | 11.2 | 11.2.1 | p. 25 |
| `time-out` | 15.4 | 15.4.1-15.4.3 (technical time-out 30 s at sum 21 in sets 1 and 2, none in set 3) | p. 30 |
| `signals` | 5.2 | 4.1.4 (no outside coaching); hand signals behind the back are convention, not an article | p. 16 |
| edition string | "FIVB Beach Volleyball Rules 2025-2028" | "FIVB Official Beach Volleyball Rules 2025-2028" | cover |

Confirmed unchanged: 18 x 9 / 16 x 8 courts, free zone 3 m, net 2.43 / 2.24 m (net 1 m wide, indoor 9.50-10 m, beach 8.5 m), antennae 1.80 m, indoor ball 65-67 cm, 260-280 g, 0.30-0.325 kg/cm2, beach ball 66-68 cm, 260-280 g, 0.175-0.225 kg/cm2, 25/15 and 21/15 sets with two-point lead, two 30 s time-outs and six substitutions indoor, one 30 s time-out beach, 8 s and 5 s service limit, side switch 7/5, deciding set court change at 8, 12.4.2 single toss.

## Catalogs

- `🗂️catalog/🏐️balls`: mass, circumference and pressure values were right; sources now "FIVB Official Volleyball Rules 2025-2028, Rule 3.1 Standards" and the beach equivalent (pinned, no "current edition").
- `🗂️catalog/🏟️courts`, `🔄️systems/5-1`, `🔄️systems/beach-2`: removed the 2021-2024 sources (greenfield, no legacy), set edition strings with real articles and the official PDF urls.
- `🗂️catalog/🎯️techniques` sources: FIVB Coaches Manual Level I is 2012 (PDF created 2012-02) and Level II 2016, not 2011; the DVV entry is the Czimek and DVV book "Volleyball Training & Coaching" (Meyer & Meyer, 2017), not a "2020 Lehrmaterial"; the unused and unverifiable FIVB Beach Coaches Manual 2013 was removed. **Unverified:** the USA Volleyball CAP manual year 2019 (program discontinued, no public edition year found); labelled so in the title.

## Lessons versus module

- Module rotation id k is `Sk` (setter in zone k); `lineup` puts `zoneOrder[(z-k) mod 6]` in zone z. The lesson emitter stored the narrative of the n-th rotation in side-out order (n = 2 is S6) under state `rotation: n`. Every state therefore pointed at the wrong rotation (only 1 matched). Fixed: steps are now emitted by module id 1 to 6, titled `Rotation S{k}` and `Rotation Z{k}`, with the narrative of the matching formation. All 42 narratives were re-checked against `lineup` and the receive coordinates.
- Libero assignment in the lessons was right by side-out order and matches `courtLineup`: MB2 in S1 (zone 6), S2 (zone 1, serves), S6 (zone 5); MB1 in S3 (zone 5), S4 (zone 6), S5 (zone 1, serves). The old prose in `📝️content.md` mixed zone numbers and rotations and is corrected.
- Text fixes: OH1 "right corner with the libero" (libero is left back in S6), OH2 "block next to MB2" in S6 (MB2 is the libero there; the neighbour is OPP), "left-handed dump".
- Serve responsibilities now point at the rotation where the role serves (S1, OPP S4, OH1 S6, OH2 S3, MB1 S5, MB2 S2).
- Concept lesson: back-row attack rotations are S4, S3, S2 (not "4, 5, 6"); libero cannot serve so the middle in zone 1 serves; overlap text uses the 2025 rule; rotation naming explained.
- Beach: P1 serves in rotation 1, P2 in rotation 2, and the module makes the non-server the blocker. Blocker, defender, signal and wind states were pointing at the wrong role; fixed. The signals lesson claimed "fist = read"; module (and convention) says closed fist = no block, open hand = read block; both now present. Counter-attack text corrected (digger hits, partner sets).
- Schema `📚️lesson` description now states the real rotation naming.

## Module findings (not changed)

1. `overlapViolations(..., {server})` and the catalog `serve` formations (margin 0.1 m, formation tests, oracle) model the pre-2025 rule where the serving team also has to be in order. Since 2025-2028 (Rule 7.4) only the receiving team must be; serve-phase formations remain legal but are unnecessarily restrictive and the rule `serve` check should not report violations for the serving team. Recommend dropping overlap checks for `phase: serve` in a follow-up (module, oracle, README, feature).
2. The README convention bullet in `📐️units` (x across, y along, z up) differs from the court frame; already noted in `📝️rotation-module.md`.
3. Test run: `vitest run` of content, rotation, ball: 99 passed. The `🧊️scene3d` suite fails (7 tests) in the shared tree; not touched by this work.
