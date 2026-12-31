# Ventilation rebuilt on Ueli's version, 31 December 2026

Base: Ueli's `🐙ueli/⛳wip` 3647b391ae9 (🚩️794). On top: Niloufar's Ventilation work up to d7b918144da (🚩️005). Built in a temporary copy; nothing was merged, committed or pushed.

The patch for all five videos is `videos-on-ueli-794.patch`, see `VIDEOS-ON-UELI.md`.

## Rule

Ueli has priority. Where Niloufar's drawing shows more detail, the drawing stays and carries Ueli's labels.

## Decisions

| Place | Taken |
|---|---|
| Source label | Ueli's `reference_chip` in all scenes, 0.6 lower in the mechanical clips |
| need | Niloufar's room, people, gauges and odour; Ueli's "Grenzwert nach Pettenkofer (1858)" and translated zone labels |
| heat-flow | Niloufar's second cube for 5 °C; Ueli's order, heights and "ρ ≈" in the right column |
| natural, stack effect | Niloufar's vent, shaft and value chain; Ueli's three case labels and smaller velocity formula |
| natural, limits | Niloufar's vent, shaft, window and dust |
| mechanical | Niloufar's sum of 900 W and usage labels instead of the separate latent note |
| handoff | Niloufar's rows; Ueli's row "Lüftungsterm Q̇_V der Heizlast" is replaced by "Heizlast: nur Q̇_V,sens" |
| roadmap | Ueli's number chips and "Kühltechnik", Niloufar's card height, bracket and pictures |
| voice | Ueli's `TTS_BACKEND` with a third choice `local` for the German offline voice; the recordings stay valid |
| staffage list | both; Ueli's name `shared-heat-pump-heating-modulation` |

After the review: labels in the stack-effect scene, the CO₂ gauge and the "Passivhaus" line were moved, and leftover helper copies in Ueli's `🔀️morph/🖼️preview` are removed (they left a bar in "Stoß oder Kipp").

## Checked

- All 22 scenes of both versions render at 480p without errors. Tests of the Ventilation clips pass.
- Review by looking at pictures: 13 scenes across the scene, 9 at three moments each.

## Open

- The other four videos are still Ueli's version in this copy; the shared `scenes` tests for Heating and Physics fail there, most likely for that reason (they pass on Ueli's version alone).
- `staffage_only`, `course_staffage` and `semio-style` fail on Ueli's version as well. The voice tests `lexicon` and `system` could not run, because `jsonschema` is missing on this Mac. `integration` did not finish within its time limit.
- Chapter pictures (`🖼️posters/de` and `/en`) have to be rendered again.
- Ueli's version is better or clearer in five places: diagram in night ventilation (winter part), bar for η = 0.80, written sums in the summary, "nicht in der Heizlast", "(Gewinn)".
