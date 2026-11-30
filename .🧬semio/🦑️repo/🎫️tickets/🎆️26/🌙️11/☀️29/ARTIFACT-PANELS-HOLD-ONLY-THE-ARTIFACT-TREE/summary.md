# Artifact panels hold only the artifact tree

## Result

- The Artifact panel of every app is the artifact's own tree: no rows for commands, actions, utilities, catalogue or settings. Apps without one got a tree (terrain, equation, playground, wfc, playbook, curation, space). Space Home has no artifact and intentionally no panel.
- **Action** = affects the current window (camera, selection mode, or an edit made with the help of that window). **Command** = affects the whole artifact. Whole-artifact verbs are declared commands and live in the footer Command panel; actions live in the window's Actions pane. Details: `command-migration-recipe.md`, `migration-group1..4.md`, `verb-scope-decisions.md`.
- Nine verb scopes remain different on purpose, each with a written reason (`verb-scope-decisions.md`).

## Laws that keep it so

- Static: `policyArtifactPanelTreeBreaches` (0 breaches over all plugins) and `policyArgSetterBreaches` (0 breaches; 48 unresolvable setters counted, not judged).
- Runtime: `assert_artifact_panel_tree`, run by every fixture that renders a registered app. Details: `artifact-panel-law.md`.

## Seen live (Draw, http://127.0.0.1:60231/, served module = staged module by sha256)

- Artifact panel: Semio Emblem → Orange Wedge, Red Frame, Teal Bars. Catalogue: ten draggable kinds, no boolean commands.
- Command panel → Document: Set Active Example, Delete Selection, Edit Fill, Edit Path, Arrange Selection, Combine Boolean, Add Layer; Transfer: Export/Import. Actions pane: Copy, Cut, Paste, Clear Selection, Select All, Set Selection Mode, Set Granularity.

## Found and fixed on the way

- Command panel: the form body and the highlighted tab came from two sources; both now follow the active path, opening a branch lands on its remembered or first leaf.
- Two commands were both "Open with…"; now "Edit with…" and "View with…" (German too).
- Unit cache on two disks (`unit-cache-exdev.md`), SDKROOT from macOS python missing the cache, a per-unit scan of 87k keys that made the build wrapper exceed the memory guard, abort-signal retention (`cargo-wrapper-memory.md`), and a compiler-wrapper change by someone else that broke every build at 19:11.
- Block, DAG, Writer, VCS and Raster did not compile for old, unrelated reasons (`block-model-fix.md`, `writer-vcs-port.md`).

## Evidence

See the closing section below for which plugins are compiled and tested.
