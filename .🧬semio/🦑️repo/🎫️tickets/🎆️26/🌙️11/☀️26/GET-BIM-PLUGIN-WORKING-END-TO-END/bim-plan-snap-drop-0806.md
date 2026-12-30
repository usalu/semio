# BIM Plan interaction and desktop IFC drop

## Product source

[The Plan selection layer](bim-plan-selection-evidence.md) carries each selected element's ID on its highlight records. Canvas navigation can fit the combined bounds of an element drawn with multiple paths, including transformed records. The projection preserves print pens, hatch rendering, and the static layer's reuse. Five tests with 18 assertions passed. Three.js independently matched the bounds. A separate menu refresh is in progress for a context click whose selection highlight reaches the host after the menu opens.

[The snap visibility layer](bim-snap-visible-0802.md) filters nearby grid-index candidates by visible workset and selected design option. An intersection with a hidden element is rejected regardless of which carrier is hidden. Grid-only candidates, below-storey underlays that pass the existing visibility rules, and explicit extra points retain their behavior. The [focused Rust check](bim-snap-visible-rust.py) compiled and ran the exact owner predicate over five shared vectors plus additional explicit-exclusion and grid checks in 20261230T080613564Z-26443-h7gn44. The SQLite model independently agrees. Full native gesture fixtures, including the 5,000-wall candidate-count case, still need their managed run.

## Desktop drop acceptance

The opt-in `ifc-file-drop` acceptance case drops a real on-disk IFC through Chromium's native drag input. It checks the receiving Plan highlight and the dropped filename in Open With, cancels and compares the complete exported payload of the receiving document, then repeats the drop and chooses BIM with the keyboard. It waits for the matching successful open notice and checks the reopened wall and opening counts. The check is offered in English and German. The intended release fixture includes BIM and another eligible IFC editor so the chooser is available. The [separate Chromium shell check](bim-native-file-drop-chromium.ts) is queued in terminal **98256** and will first verify file delivery and cancellation using the exact frozen shell listener. The complete BIM drop case awaits the packaged candidate.

The final focused suite passed 154 tests and 433 assertions in 20261230T080613569Z-26445-rak7tn. The browser acceptance code, proof readers and standalone Chromium check passed strict TypeScript in 20261230T080613567Z-26444-ow1k5x. The speed proof preserves its explicitly ordered canonical fields and rejects other input fields as before.

## Release state

The exact draft `🗑️generated/sheet-draft-0803.json` contains 72 paths, 24 guest and 48 host, with SHA-256 `8c14d8508f6a9509c57de1b44117670410d67ba9b90704e417d4a871e23736ec`. The project schema, object digests and TypeScript/JSON syntax passed in 20261230T080354496Z-96567-vl5u8o. The two new Plan and five snap Rust sources parsed successfully in 20261230T080354493Z-96566-wcs3vh.

The native lock resolver is still live at WFC grid2d bridge, item 11/254, terminal **35779**. Native readback **16674**, viewport **53583**, mounted ShellHost **61578** and Chromium shell smoke **98256** remain live. Governed headroom was negative at the final sample with around 17.1 GB free at the hard disk watermark. The completed lock group is still absent. The native release, full browser acceptance and speed runs remain pending. The Pages descriptor is still `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. No new build was installed.
