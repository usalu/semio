# Smaller faults from the acceptance run on 6177: causes by reading `l2n` (2026-12-24)

No patch is included: none of these has a fix that is both small and certain without compiling and testing.

## 1. Artifact tree empty after grouping
- Observed: after ⌘G the panel shows only the "ARTIFACT" header; undo brings the three rows back.
- Read: `✏️editor/📌️panels/🗿️artifact/🦀️.rs` `layer_tree_item`: a group row is a nested window (`tree_window_item`) over its children; any failed admission (`ui.fixed-capacity`: row id, description, icon, drag data) fails the whole panel body, not one row.
- **Cause not found.** No console line appeared. Next step: a law that renders the panel right after `groupLayers` (the existing tests of this panel are under `🧪️tests/`) and prints the assembly error. Owner: whoever owns the raster panels.

## 2. PNG export "Document restore failed: “Editor” could not be loaded" right after an import
- Read: the message is the shell's `load-failed` text (`🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts:260`) under the bootstrap notice "Document restore failed" (`🏛️ShellHost/🪪️host-bootstrap/🟦️.tsx:78`): a **document load**, not the export, failed.
- Inference: the same folder read-back that fails after a reload (archive hydration stalls 30 s in `RetireHistory`), here triggered by the autosave folder reporting a change. Same owner as the failed reload (content). On a document without imported pixels, PNG export works.

## 3. Export panel shows Scale 1, Width 1, Height 1
- Cause: `🛂️manifest/🧮️arg-schema/🌱️shape-seeds/🦀️.rs` seeds every number argument without a default from its minimum (`ArgSchema::Number` → `soft_min.or(min)`); `export_size_args` (`✏️editor/🔌️app-assembly/🦀️.rs:44–51`) declares all three as optional with minimum 1.
- Effect checked: **display only.** Executing with the fields untouched gives a 512×512 PNG. Not checked: what is sent after one of the three is edited.
- Proposed fix (framework): an optional argument without a default stays empty in the form; a seed is only needed for required arguments. Changes a shared contract and its stored seeds, so not patched here.

## 4. "stays on this device and will not sync" on a site without sync
- Cause: `…/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:58–66` returns the notice whenever the raw image exceeds `SYNCABLE_IMAGE_BYTES`; its own comment says the editor is not told whether the document is shared.
- Proposed fix: the host tells the editor that the document has no sync lane (static site, or local-only document) and `admit_exchange` returns no notice then. Needs that host fact in the view state; not a small patch.

## 5. Layer name "Background" in the German UI
- Cause: the example document stores the name (`🚪️io/📝️text/📸️snapshot/🦀️.rs:160`, `create_pixel_layer("Background", …)`). It is document content with a fixed identity, so switching the language does not rename it.
- Judgement: not a display fault. To start in German with "Hintergrund", the name would have to be chosen by locale when the example is applied, which breaks "every resolution of the empty example is the same document". Product decision.
