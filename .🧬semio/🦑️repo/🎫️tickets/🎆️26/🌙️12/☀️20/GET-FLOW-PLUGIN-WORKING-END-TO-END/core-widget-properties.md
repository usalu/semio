# Widget properties, outputs, German, palette (audit rows 4, 5, 6, 10, 11, 12, 18, 19, 20)

Paths: FL = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`, ED = `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## Design
- One list `FL/🔗️artifact-nodes/🚪️outputs/🔣️.json` drives export formats (json, csv, txt, svg, png, obj, glb), actions with their arguments, and refusals. Palette, inspector, command arguments, patch validation and run all read it.
- Encoders reuse existing crates: base64, mesh engine (`mesh_to_obj`, `GlbExporter`), pack-json.
- Action arguments are wired inputs only: the content node regenerates params from `Widget`, so literals on an action node would be lost.
- An action runs only from the run button. An unknown or missing action and an unlisted format are named beside the node on the canvas, in the inspector row and at the run.
- Built-in words are one extension-shaped surface (`FL/🗂️catalogue/🌐️translations/🔣️.json`, `flow_text_surfaces()`), read by canvas, outline, catalogue panel, spotlight and node names.
- Artifact nodes' declared ports (`field:x`, mutation arguments) are labelled from the described target (`name_declared_ports`, main window).
- Removed: `runExtensionAction`, `toggleExtension`, the placeholder automations, `automationEnabledJson`, `set-graph-parameter`, unused `catalogue_*` labels.

## Rows
| Row | State | Proof |
|---|---|---|
| 4 | done | TS oracle run (gltf-transform, pngjs, three OBJLoader); Rust laws written, not run |
| 5 | done | TS oracle run for the action table; canvas marking unproven |
| 6 | done; live preview only for the slider value, other fields commit on blur | TS controls oracle run; Rust not run |
| 10, 11 | done | TS missing-translation and extension-text tests run; canvas port labels unproven |
| 12 | done (literal rows in the inspector, `param:<type>:<name>`) | TS controls oracle run |
| 18 | done | unproven |
| 19 | done (deleted) | TS source contract run |
| 20 | done | TS source contract and window config tests run |

## To regenerate
`Cargo.lock` (artifact-nodes dependencies), plugin descriptor / manifest (actions and `addWidget`/`patchFlowWidgets` arguments changed), and any pinned source snapshot that quotes the flow crate's `🦀️.rs` (`package-source-classification` fixtures).
