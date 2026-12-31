# All five videos rebuilt on Ueli's version, 31 December 2026

Base: Ueli's `🐙ueli/⛳wip` 3647b391ae9 (🚩️794). On top: Niloufar's work up to d7b918144da (🚩️005). Built in a temporary copy; nothing was merged, committed or pushed.

`videos-on-ueli-794.patch` holds the complete difference to Ueli's commit for all five videos: 237 text files, 116 of them new. Applied to the unpacked files of that commit, it gives exactly the combined version. It replaces the earlier Ventilation-only patch. Details on Ventilation are in `VENTILATION-ON-UELI.md`.

On 31 December the combined version was committed on top of Ueli's 🚩️795 as one local commit on `🦢niloufar/⛳wip-on-ueli-795`. There the patch file is left out, because the commit itself is the difference. Checked on 🚩️795: all 121 staffage casts are drawn exactly as on 🚩️794, and the same 40 of 51 test files pass; the other 11 fail on both.

## Rule

- Ueli has priority for source labels, cards, frames, headings, wording and shared functions.
- Where Niloufar's drawing shows more detail, the drawing stays and carries Ueli's labels.
- Spoken text, timings, transition ids and numbers are Niloufar's (sources in `ANSWERS-AND-DECISIONS.md`). The voice recordings stay valid.

## Faults found on the way

| Where | Fault | In the combined version |
|---|---|---|
| Ueli, `vacuum-cleaner/🔣️.json` | `penMm` is missing for `grip-sleeve`, so three Physics scenes cannot be drawn | added (0.2) |
| Ueli, `🔀️morph/🖼️preview` | leftover helper copies leave a bar in "Stoß oder Kipp" | removed |
| Ueli, `🔀️morph/🎭️stage` | symbols vanish from formulas in the preview profile | soft recipes are no longer swapped |
| Niloufar, Physics `Beat5_Strahlung` | I_s and g⊥ stay enlarged and greenish after the pulse | fixed |
| Niloufar, Cooling `Beat5_SolarCoolingLoad` | the unit "Q̇_S in W" never appears | fixed |
| Niloufar, Energy Balance recap | the red envelope line stands 0.1 off the house | 0.03, on the outer faces |
| Niloufar, Cooling | pointer lines, a tight frame, stair opening and solar pipe in four scenes | fixed |
| Combination, Physics | kettle cropped, vacuum cleaner flips between two poses, mouse pointer covers "An", pot without side walls | fixed |
| Combination, Ventilation | tangled lines in the commercial kitchen, two "h = 4,4 m" labels on each other, "340 Wh" touches the formula | fixed |
| Combination, Cooling | "Heizregister" and "Abluft" on lines | moved |
| Combination, Energy Balance | bent loss marks, green cloud for the ambient heat, sleeping person without a bed | fixed; the bed is a new cast |
| Shared, `math_text` and subtitles | full stop or comma runs into a symbol; "°C" squeezed or torn apart; gap after a leading minus | fixed, tests in `🐍️caption_spacing.py` |
| Combination, cast list | Ueli's `shared-blind-lowered-mirrored` was lost, a test needs it | restored |

## Details of Ueli's version that are not brought back

- Heating: "gespeichert in der thermischen Masse" (solar summary); "Jahresenergie nutzt H·G, nicht die Auslegungslast" and "Heizperiodenverfahren" (calculation); the one-line calculation 1,43 · 72 m² · 20 K = 2059 W and the title around the spectrum (fundamentals); "≈ 0,7× sitzende Person"; "Modul 2" chip.
- Physics: formula, "kurzwellig", "Vollglas" and "Low-E" stay to the end of the radiation scene.
- Cooling: "≈ 0,8× volle Sonne (1000 W/m²)" and the wave on the sunbeam; "Körperwärme ≈ 1× stehende Person"; "Die umschlossene Umgebung"; "Steckerlasten"; "Reserve: Zu-/Abluft mit WRG".
- Energy Balance: §§ 16 and 71 in the source label of the reference building (both are in the formula bar).
- Left out on purpose: brick hatching, the "Mutation" germ picture, final energy as mandatory item in advertisements (primary energy from 2027), arrows from DIN/TS 18599 to the other standards.
- Ventilation: the five points in `VENTILATION-ON-UELI.md`.

## Checked

- All scenes of both versions are drawn at 480p, without sound. The combined scenes were reviewed on contact sheets; 13 Cooling scenes got a second, dense review.
- The tests of the Heating, Physics, Cooling and Energy Balance clips pass. The Energy Balance chain test needs `SEMIO_TEACHING_LANGUAGE=en`; the check of the transition files asks for a `partMode` entry that is missing in both older versions.
- Shared tests: visuals, reference_chip, section_consumers, window_in_wall, cooling_kit and pacing pass. `scenes` has 3 failures, the same as in Niloufar's project: the expected boiler and tank positions are outdated.
- Full-quality videos with voice: length and voice track agree with the finished videos of 29 December (largest shift 0.02 s).
- A reviewer checked all repaired places in the full-quality files and one frame every 20 s of all five videos: no subtitle with three lines, no text over text. Before that, one frame every 4 s and about 1,200 transition frames of the first render were checked.

## Open

- Nobody has watched the full-quality files from start to end or listened to them.
- `staffage_only`, `course_staffage` and `semio-style` fail on Ueli's version as well. `lexicon` and `system` need `jsonschema`, `integration` exceeds its time limit, and the staffage catalogue tests were not run.
- About 1.5 s nearly empty picture at Energy Balance 24:49 and Ventilation 22:36.
- The mouse pointer in Physics has two colours and two parts. That is Ueli's own drawing (`👆️pointer/🖋️dark-source.svg`), so it stays.
- "Holz" in the list of energy sources is a tree icon; Niloufar decides.
- Source labels with two lines are left-aligned in the second line (Ueli's `reference_chip`).
- Chapter pictures (`🖼️posters/de` and `/en`) have to be rendered again. The English versions are not rendered.
