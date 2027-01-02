# BIM IFC preview isolated browser validation

January 1, 2027, 13:42 UTC

The [isolated browser fixture](bim-ifc-preview-browser.ts) now bundles the reviewed preview inputs instead of reading their live worktree versions. Two live shell files differ from the selected objects, so the prior fixture would reject the current checkout. The fixture verifies the selected combined review, the shared IFC preview layer and the frozen Part 21 dependency and loads six exact inputs into Vite. Remaining UI and styling dependencies come from the repository. This fixture checks the preview itself and does not stand in for the mounted BIM candidate.

The 390 × 844 scenarios now check the new model-view metadata in English and German using a long model filename and a declared ReferenceView. They continue to require visible preview focus before scripted scrolling, keyboard access to Cancel and to the chosen editor, width containment, wrapping, and the original authored Attic IFC preview.

Preflight `20270101T134035863Z-30797-x6qki0` verified the exact six input hashes, including the selected model-view provider `555c64298b97b9cdf5340ca2a8f9b4b1f81bf34039e0bb2f32cfa03964d87330` and Part 21 parser `247ad3ea1c23566c9f5b9c540b6687d7593e3770e601d0f6997f08980c64fd1c`. Focused run `20270101T134121973Z-32013-p3tvso` passed 21 tests and 94 assertions across the preview provider, narrow interaction fixture and real dialog in JSDOM.

The new managed browser run `20270101T134040780Z-30868-2tc4o8` was verified live while awaiting host recovery in `20270101T134121973Z-32014-67mqq1`. Its browser and Vite bundle have yet to run. The same check verified the native predecessor is still active at FEM 2D workspace 3 of 9 and the combined follower is waiting with selected review `dc628bfecb2efcae2f23c7b9cdc159187096c179f3390d9781782c924abcfa4b`. Neither canonical native lease changed, and no new candidate package was issued.
