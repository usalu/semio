# 🛣️ Feature lanes, 24 December 2026

Shared rules: `AGENT-BRIEF.md` (its owner table is replaced by this one). Paths as there.

| Lane | Area |
|---|---|
| text | `ENG/🎬️scene/{📄️paragraph,🧵️flow,🧵️text-engine,🔠️style-spans-and-preview-marks,🔤️text-fonts}`, `ENG/🔤️text-edit`, `E/🎮️commands/🔤️text-edit` |
| pages and frames | `E/🎮️commands/{🧵️patch-page,🖼️add-frame,➕️add-page}`, new `E/🎮️commands/🔎️find-text`, `E/🖼️canvas`, `E/🎭️modes/✏️edit/🛠️tools`, page rows of `E/📌️panels/🔍️inspection` |
| export | `E/📤️export-tool-job`, `ENG/📤️export`, `E/🎮️commands/*export*`, `IO/📤️export` |
| coordinator | compile errors anywhere, `🧬️schema`, examples, site build |

Shared by all, small edits, re-read right before each: `E/🧱️create-layout-app/🦀️.rs`, `E/🦀️.rs`, `E/🎮️commands/🦀️.rs`, `E/🔀️args-bridge`, `E/🧵️retained-command-factories`, `E/🗣️terminology`, `E/🧪️tests/🔬️unit/🧪️cases.rs`.

Building: only the coordinator builds. Write the tests with the code. Leave the tree compilable after every edit: add the item before its use, change all call sites in one go, no placeholder bodies.
Command rows are append-only (row order is the binary variant ordinal).
No schema change without asking the coordinator.
