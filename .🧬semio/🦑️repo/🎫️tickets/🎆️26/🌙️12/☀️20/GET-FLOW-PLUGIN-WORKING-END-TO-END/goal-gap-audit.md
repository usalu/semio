# 🔎️ Flow goal-gap audit (23 Dec 2026)

Read from code. Nothing built, run or looked at. **(t)** = taken from ticket notes, not re-checked. **(i)** = inferred.
`FL` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`, `ED` = `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `R` = `…/📺️renderer/🧑‍🎨engine/🧱️elements`.

## Gaps, most hindering first

| # | Capability | Status | Evidence | What is missing | Size |
|---|---|---|---|---|---|
| 1 | Run Flow at all | partly | `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` is `[]`; `catalog-stale-channel.md` (t); `core-functions-and-loops.md`, `core-canvas-commands.md`, `core-list-mapping.md` say never compiled (t) | Green Rust, redescribe flow and 9 extensions, regenerate catalogue, live acceptance in en and de | large |
| 2 | Reusable functions and recursion | partly | engine knows kind `call` (`…/🧠️neural/⚙️engine/⏱️evaluation/🧩️function/🦀️.rs:8`); the only UI code reading it changes mode of an existing node (`ED/🎮️commands/🩹️patch-flow-widgets/🦀️.rs:56`, `ED/🙈️internal-actions-and-context-menu/🦀️.rs:138`). No `"call"` in catalogue, registry, edit rules or NodeGraph | Insert a call node, pick `params.function`, refresh its ports, rename safety, go to definition. Branches and loops exist; recursion cannot be authored | large |
| 3 | Handle errors in the program | missing | `flow-core-design.md` §3: a node fed by a failed node is not called; extension translations have `logic.assert/coalesce/isEmpty`, no catch or is-error operator | An error value or catch node that receives the upstream failure | medium |
| 4 | Export nodes | broken | palette offers only `svg png obj glb` (`FL/🗂️catalogue/🦀️.rs:221-254`); `export()` accepts only `json csv txt`, else `UnsupportedFormat` (`FL/🔗️artifact-nodes/🚪️outputs/🦀️.rs:85-88`) | Real SVG/PNG/OBJ/GLB encoders (or offer what exists) and a format choice. All four palette export nodes always fail | medium |
| 5 | Action node | broken (i) | palette default `action: "log"` (`FL/🗂️catalogue/🦀️.rs:219`); run dispatches it (`ED/🎮️commands/🗿️artifact-access/🦀️.rs:458`); no `log` action in `ED/🚀️app-assembly/🦀️.rs` | Action picker with arguments; refuse unknown actions at the node | medium |
| 6 | Edit widget properties (slider min/max/step/label, variable name/schema, action, format) | command without UI | `set_param` accepts them (`ED/📐️edit-rules/🦀️.rs:244-245`); inspector handles only Neuron, OutputExport/Action run buttons, function and port rows (`ED/📌️panels/🔍️inspection/🦀️.rs:95-112`); in-node editors are for operator channels only | Inspector fields per widget kind | medium |
| 7 | Speed: render at 2,000 nodes | quadratic | `ED/🎭️modes/✏️edit/🪟️windows/🌊️main/🦀️.rs:134` label lookup O(n²); `FL/🖥️host/🌳️host-evaluation-history/📝️dag-sync…/🦀️.rs:81` `runs_over_list` per node (linear scans), `:90` cycle check over all kept edges per edge (O(E²)), `:94-95` port resolution scans widgets and synapses per edge; `FL/🖥️host/🧾️node-facts/🦀️.rs:237` inputs per node scan all synapses, `:131-132` `wired` likewise | One id/adjacency index per render, or incremental projection. No frame or keystroke benchmark has run (t) | medium |
| 8 | Speed: dragging a slider | cubic worst case | `…/🌊️main/🦀️.rs:108-120` `provisional_nodes`: for each reached node, all synapses, `Vec::contains` | BFS over an adjacency map with a set | small |
| 9 | Speed: screen-reader outline | quadratic | `R/🕸️NodeGraph/♿️outline/🟦️.tsx:122-123` `edges.filter` per port per node; every node and port is DOM (`:215-236`) | Edge index by endpoint, windowed list | small |
| 10 | German palette | partly | built-in entries print the Rust `name` (`ED/📌️panels/🛍️catalogue/🦀️.rs:85-87`, `FL/🗂️catalogue/🦀️.rs:200-270`, section titles `:204,215,264`); `catalogue_slider` etc. (`ED/🗣️terminology/🦀️.rs:19`) are unused | Localise Slider, Note, Image, Variable, Preview, Action, Export, Input, Output and titles | small |
| 11 | German artifact nodes | partly | operators registered with English name and summary only (`FL/🔗️artifact-nodes/🧮️operators/🦀️.rs:160-165`); node facts take names and channel names only from extension surfaces (`node-facts/🦀️.rs:111-129`); port ids `@kind`, `@name`, `field:x` therefore likely show raw (i) | Translations for the three operators and their ports on canvas and outline | small |
| 12 | Artifact node inputs | partly (i) | mutation args become ports (`FL/🔗️artifact-nodes/🔌️ports/🦀️.rs:84-100`); in-node editors come from extension `controls` only, artifact nodes declare none; rows offer kind, artifact, mutation, apply, name, run (`…/🎛️controls/🦀️.rs:39-95`) | Literal editors for mutation arguments; today they must be wired | medium |
| 13 | Read/create/update any artifact | partly | browser port installed (`…/🧑‍💻dev/🪝️host-ports/🟦️.ts:58`); native host has no port (`core-artifact-nodes.md`, t); closed hub-space artifacts answer `closed`; kinds come from a catalogue that is empty (#1); `s.flow.flow` has no per-mutation schemas (t) | Native port, hub documents, Flow mutation schemas | large |
| 14 | Comments, frames, visual groups | missing | searched comment, annotation, sticky, frame, group in flow artifact, NodeGraph, DAG engine: only clusters and the `Note` input widget | Comment and frame elements with events, rendering, outline entry | medium |
| 15 | Extension templates and displays | declared, never consumed | composed into the surface (`FL/📔️registry/🧮️composition/🦀️.rs:102-115`); no reader of `.templates` / `.displays` in Rust or TS | Template insertion in palette/search; table, chart, image, tree displays on nodes | medium |
| 16 | Native (wgpu) canvas | partly (t) | `native-canvas-gaps.md`, `core-preview-window.md`, `core-canvas-ui.md`: unbuilt; no `pickSelect`, no provisional mark, presentation only | Build and view it | medium |
| 17 | Zoom levels without overlap, all readable | unproven | design in `flow-canvas-design.md`; layout check, contrast, axe, pictures and 2,000/10,000 benchmark never ran against the app (t) | Run `canvas-layout-check.ts`, look at every widget kind per level | medium |
| 18 | Add nodes from the command palette | partly | `addWidget` argument offers only Slider and Note (`ED/🚀️app-assembly/🦀️.rs:76-81`) | All kinds, or point to search | small |
| 19 | `setGraphParameter` | dead | `ED/🎮️commands/🎚️set-graph-parameter/🦀️.rs` re-exports a payload; not a `FlowCommand` row, no user found | Wire it or delete it | small |
| 20 | Placeholder "extensions" in palette | misleading | `FLOW_AUTOMATIONS` "Auto Layout", "Auto Evaluate" with title "Evaluate Fixture" (`ED/🎮️commands/▶️run-extension-action/🦀️.rs`) duplicate built-ins | Remove | small |

## Wired by code (still subject to #1)

| Capability | Status | Evidence |
|---|---|---|
| Branches (`when`/`otherwise`, logic select/switch), loops once/each/filter/fold/repeat, round limit | complete | `core-functions-and-loops.md`; context menu and inspector rows `ED/📌️panels/🔍️inspection/🦀️.rs:116-135` |
| Lists over single inputs, cluster ports, open/edit inside a cluster | complete | `core-list-mapping.md`, `core-canvas-commands.md` (t) |
| Undo/redo, copy/cut/paste, duplicate, group/dissolve, search/insert, wire drop | complete | `ED/🚀️app-assembly/🦀️.rs:152-153`; `nodeGraphEdit` rows (t) |
| Progress and cancel of evaluation and artifact writes; errors on their node | complete | `ED/📌️panels/🔍️inspection/🦀️.rs:138-145`; `flowEvalCancel`; `…/🎛️controls/🦀️.rs:92-93` |
| Preview window 2D/3D with selection sync | complete | `ED/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs`; in default layout |
| Extension operator translations en/de (9 extensions) | complete | every `🌐️translations` name has both; only id prefixes lack a key |
| Multi-user: replica-unique ids, held values and provisional mark | complete (t) | `core-canvas-commands.md`, `core-preview-window.md` |

## Not checked
Any runtime behaviour; wgpu shell code; generate mode and DSL window; keyboard-only walkthrough and focus order; other users' selections and cursors; offline/reconnect; extension operator correctness; the zoom-level painter; extension load/unload and the `extension-create` scaffold run.
