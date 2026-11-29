# Viewer replay preparation and history-bearing archive import (D1, D2)

Date: 2026-11-29. Scope: Process 3D app, defects D1 and D2 of `scenario-historyedit.md`.

## D1 root cause (viewer role switch fails)

`Process3dViewer` (`process3d/standards/1/subsets/any/viewer/rs`) did not override the document store owner catalog. `ArtifactViewer` defaults to
`bounded_artifact_store_owners`, which installs NO `replay_preparation` factory. The editor (`editor/editor-impl/rs:146-155`) overrides
`document_store_owners_source_demands` / `build_document_store_owners` with `cold_replay_document_store_owners`, which installs the shared cold semantic
issuer (`ColdMutationApplyFactory`) as publication and replay authority.

The role switch loads the editor's archive into a viewer instance (`loadDocumentArchive(...#viewer)`). The framework initialization fold
(`store/initialization/replay/native/rs:99`) needs `owners.replay_preparation` for every history operation, so a document with edits refuses with
`initialization requires its original installed native semantic producer`. The pointer in the scenario file names the symptom site, the defect is the
viewer declaration. Pristine documents without history never reach the fold, which is why the plain role-cycle passes.
The same defect also left the viewer without `build_envelope_decode_owner_bundle`, so the editor-authored history could not be decoded either.

## D1 fix

`Process3dViewer` now declares, mirroring the editor (same operation wire, same decode bundle, same cold replay catalog):

- `document_store_owners_source_demands` -> `cold_replay_document_store_owners_source_demands`
- `build_document_store_owners` -> `cold_replay_document_store_owners` plus the editor's operation wire
- `build_envelope_decode_owner_bundle` -> `process3d_envelope_decode_owner_bundle`

No ad hoc registration: the viewer uses the same schema-driven catalog entry points as the editor and the other history-capable viewers
(trinity rewriting viewer, pdf viewer).

## D2

Not reproducible natively: Import Document of an archive exported with commits, a checkpoint and an alternative settles in a fresh editor with
identical document and byte-identical re-exported history (law below, passes on the editor alone). Most likely cause in the browser: the import door
runs the archive through a viewer instance first (the trusted codec probe throwaway viewer, see the `ArtifactViewer` trait doc), and that viewer
hit the same D1 refusal, so the load never settled (and later operations timed out behind it). This is a hypothesis for the browser path, to be
confirmed after the hub rebuild; the native editor path is proven healthy.

## Laws (native)

New test target `process3d_history_archive_door` in the editor package
(`editor/tests/history-archive-door/rs`, registered in `editor/packages/rust/Cargo.toml`, with the viewer crate as dev-dependency so one editor-built
archive drives both roles):

- `the_viewer_role_restores_a_document_carrying_history`: editor adds steps, commits a checkpoint, creates an alternative, adds a step, exports the
  archive, a fresh viewer app loads it and shows exactly the editor's steps.
- `import_document_of_an_archive_with_history_settles_with_identical_history`: same document exported, imported into a fresh editor, settles `Ready`,
  same steps, and the re-exported pack and SPR are byte-identical to the original export.

Runner: `viewer-replay-run.sh` (CARGO_TARGET_DIR under `generated/native-tests`, `-j 2`, `repo capacity run`, retry on SIGTERM and gate refusals).

## Verification status

Native run (attempt 5, `viewer-replay-run.sh`, 5000 MB grant; attempts 1-4 were SIGTERMed by the memory warden mid-compile of the test crate, an
environment effect, not a test failure): `cargo test -p semio-s-artifact-process-process3d-editor --test process3d_history_archive_door`
-> 2 passed, 0 failed (14.9 s). Excerpt in `viewer-replay-import-history-run.txt`.
Not done: a red run of the viewer law without the fix (would need another full compile cycle); the root cause rests on the code path above.
Deviation: `--memory=7000` can never be admitted (gate needs 9048 MB free), so 5000 MB was used.

## Changed files

- `process3d/standards/1/subsets/any/viewer/rs` (viewer owner catalog and decode bundle)
- `process3d/standards/1/subsets/any/editor/tests/history-archive-door/rs` (new laws)
- `process3d/standards/1/subsets/any/editor/packages/rust/Cargo.toml` (test target, viewer dev-dependency)
- ticket: `viewer-replay-run.sh`, `generated/rebuild-request-viewer-replay.txt`

Hub rebuild requested (not performed): see `generated/rebuild-request-viewer-replay.txt`.
