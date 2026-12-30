# Tests of the shared norm crates (state 21:10, 2026-12-23)

The norm runs build only the artifact workspaces, so these tests were not compiled since the build pause.

Run: queue line `shared shared-tests` (`norm-shared-tests.sh`, frozen tree, 2,700 MB, one crate after another), in the window before or after the large runs, when lane p871e8 has room. Only its printing was tested (`NORM_PRINT=1`).

## Passed (17 of 47): compile, but hold no tests (34 targets, 0 tests)

- semio-s-plugin-norm-ndp
- semio-s-plugin-norm-ndp-din16798
- semio-s-plugin-norm-ndp-din18599
- semio-s-plugin-norm-ndp-din4108
- semio-s-plugin-norm-ndp-en1990
- semio-s-plugin-norm-ndp-en1991
- semio-s-plugin-norm-ndp-en1992
- semio-s-plugin-norm-ndp-en1993
- semio-s-plugin-norm-ndp-en1994
- semio-s-plugin-norm-ndp-en1995
- semio-s-plugin-norm-ndp-en1996
- semio-s-plugin-norm-ndp-en1997
- semio-s-plugin-norm-ndp-en1998
- semio-s-plugin-norm-ndp-en1999
- semio-s-plugin-norm-ndp-iso16757
- semio-s-plugin-norm-ndp-vdi3805
- semio-s-plugin-norm-ndp-model

Built in a scratch clone with the four first patches of shared-install-2.

## Not judged (30), in run order

compliance-core, compliance, compliance-tests, mechanics, structural-scene, structural-scene-foundation, structural-scene-case-kit, app-surface-viewport3d, app-surface-panels, app-surface-live-editor, app-surface-live-editor-tests, app-surface-visual-chrome, structural-scene-meshing, design-case, artifact-norm-contract, app-surface-edit-rules, app-surface-outliner, app-surface, app-surface-shell-hooks, app-surface-entity-editing, app-surface-interaction-topology, app-surface-foundation, app-surface-live-core, app-surface-panels-inspection, i18n-census, app-surface-themes, inspector-forms, mechanics-applied, results-config, viewport-config (prefix `semio-s-plugin-norm-`, the contract `semio-s-`)

## Known before the run

- `🖐️handcrafted-signature/📜️sections/🧪️tests/🦀️.rs` (app-surface-panels): 6 type errors, fixed in live, not compiled since.
- The two rest-parameter tests (visual-chrome, shell-hooks) compiled once, never ran.
