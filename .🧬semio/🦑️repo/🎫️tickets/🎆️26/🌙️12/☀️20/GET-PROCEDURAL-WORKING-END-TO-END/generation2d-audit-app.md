# 🔎 generation2d audit: document, editor, viewer, inference, preview evaluation

Read-only audit by code reading only. No source edits, no builds, no tests, no git writes.

**Path base.** Unless a path is absolute, paths are relative to
`✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/`,
written here as `S/`. The draw extension is `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs`, written as `DRAW/`.

## 1. Summary table

| # | Area | Finding | Severity | Location |
|---|------|---------|----------|----------|
| W1 | Document | `delete-widget` never removes connected synapses; it only attaches an info note. The document keeps dangling synapses. | high (wrong result) | `S/🧬️schema/🧬️mutations/🗑️delete-widget/🔺️diff/🦀️.rs:14-18` |
| W2 | Inference | `evaluate_generation_preview` swallows evaluation errors with `unwrap_or_default`. The `evaluation` inference silently becomes the empty default. | high (silent wrong result) | `S/🚪️io/📝️text/📸️snapshot/🦀️.rs:358`; `S/🧬️schema/💡️inferences/👁️evaluation/🦀️.rs:35-38` |
| W3 | Inference | `topology.edgeCount` counts dangling synapses, while `nodeCount` counts only real widgets. | medium | `S/🧬️schema/💡️inferences/🧭topology/🦀️.rs:46-47`, `:79` |
| W4 | Mutation | Raw `connect-synapse` diff accepts self-loops and cycles. Only the flow-host editor path checks them. | medium | `S/🧬️schema/🧬️mutations/🔗️connect-synapse/🔺️diff/🦀️.rs:9-25`; guard at `DRAW`-side host (`🖥️host/⚠️errors/📤️domain/🦀️.rs:55`), used by `S/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs:65` |
| W5 | Mutation | `connect-synapse` no-op branch returns a warning, but its inverse still emits `disconnect-synapse` of the new id, which the disconnect diff refuses as missing. Undo of a no-op may error. | medium, unverified in the undo runtime | `S/🧬️schema/🧬️mutations/🔗️connect-synapse/🔺️diff/🦀️.rs:21`; `…/🔗️connect-synapse/↩️inverse/🦀️.rs:10`; `…/✂️disconnect-synapse/🔺️diff/🦀️.rs:9-11` |
| P1 | Preview | Draw extension: all 19 registered operators are reachable through one generic `evaluate` route. No per-operator switch exists. Unserved kinds park the run and request activation. | pass | `S/🧵️preview-eval/🦀️.rs:144-151`, `:226-236`, `:275`; `DRAW/🦀️.rs:114-` (19 registrations) |
| P2 | Preview | A faulted `evaluate` answer "gives the window up". Whether the fault text reaches the user is not verified. | unverified | `S/🧵️preview-eval/🦀️.rs:293-295`; `S/🧵️preview-eval/🦀️.rs` receiver `🖥️host/📥️evaluation/🦀️.rs:28-30` |
| P3 | Preview | Progress and cancellation exist: `units_done`/`units_total`, a `Cancelled` phase, framework start/pause/step/abort/finalize, and a `🧪️tests/🔬️cancellation` suite. | pass | `S/🧵️preview-eval/🦀️.rs:4-6`; `…/📥️evaluation/🦀️.rs:28-30` |
| E1 | Export | `export-document` accepts only SVG. A PDF serializer exists under `S/🚪️io/📤️export/…/📖️pdf` but no command routes to it. | medium (promised but missing) | `S/✏️editor/📤️svg-file/🦀️.rs:59-60` |
| E2 | Export | SVG selector refuses when several distinct drawings are selected or a nested drawing is present. The user reaches this refusal. | medium (user-reachable refusal) | `S/✏️editor/📤️svg-file/📥️source/🔎️selector/🦀️.rs:243`, `:274`; `…/📤️svg-file/🧵️work/🦀️.rs:60` |
| I1 | i18n | 20 mutation diagnostics are English-only (`MutationOutcome::error/fatal/warning/info`). | high for the German requirement | e.g. `S/…/🗑️delete-widget/🔺️diff/🦀️.rs:11`, `:18`; `…/🔗️connect-synapse/🔺️diff/🦀️.rs:12-21` |
| I2 | i18n | Fault and error prose is English-only: draw kernel errors forwarded via `Display`, and several editor fault strings. | medium | `DRAW/🦀️.rs:11-13`; `DRAW/🦀️.rs:428`; `S/✏️editor/🛰️owner-and-io/📝️text-preview/🦀️.rs:27`; `…/🔎️scan/🦀️.rs:23`; `S/✏️editor/🕹️play-app-editor/🦀️.rs:145`, `:150`, `:153` |
| I3 | i18n | `LocalizedLabel::native` pairs: 78 found, none with an empty German string. Four English words are identical in German (Demo, Format, Export, Graph), which is a valid cognate. | pass | `grep native(` across the tree |
| T1 | Tests | The two `.feature` files have no runner in the searched trees (`✏️s`, `🧰️framework`, `🧩️tools`). | medium (specs not run) | `S/🧪️tests/🫧️mutate-procedural-generation2d-1-any-editor-transient/🥒️.feature`; `S/🧪️tests/🌀️mutate-procedural-2d-1/🥒️.feature` |
| T2 | Tests | `📥️provisional/🧪️tests` has 17 wire cases, but no provisional mutation leaf exists. The test checks `Generation2dMutation` wire shape. The name is misleading. | low | `S/🧬️schema/🧬️mutations/📥️provisional/🧪️tests/🦀️.rs:3-16`; `S/🧬️schema/🧬️mutations/🦀️.rs:241` |
| S1 | Schema | Root schema has `🛰️.proto`, `🔗️.graphql`, `🔣️.json`, `🟦️.ts`, `🦀️.rs`, but no `📜️.wit`. The editor config schema has one. | low-medium | `S/🧬️schema/` (directory listing); `S/✏️editor/🎚️config/🧬️schema/📜️.wit` |
| S2 | Schema | Widget kinds are consistent: nine kinds across proto (`🛰️.proto:32-43`), GraphQL union (`🔗️.graphql`), and JSON consts. | pass | `S/🧬️schema/🛰️.proto:32-43`; `S/🧬️schema/🔗️.graphql` |
| S3 | Schema | Operator/command naming drift: enum key `"active-example"` maps to module `set-active-example`. | low | `S/✏️editor/🦀️.rs:192` |
| G1 | Degenerate graphs | No cycle or count cap exists in generation2d code. Cycles are caught in the flow host (`CycleWouldBeCreated`, `SelfConnection`). Topology uses Kahn's algorithm and reports `cycleFree`. Huge counts have no cap except SQLite limits. | medium | `S/🧬️schema/💡️inferences/🧭topology/🦀️.rs:77-79`; host errors `🖥️host/⚠️errors/🦀️.rs:49` |
| G2 | Degenerate graphs | Missing numeric inputs default silently in style/xform ops (`unwrap_or(1.0)`, text size `unwrap_or(16.0)`). Shape ops error (`MissingInput`). | low | `DRAW/🦀️.rs:63`, `:278`, `:427` |

## 2. Mutations, commands and undo/redo

- **Mutations.** 22 component directories under `S/🧬️schema/🧬️mutations/` each have a `🦀️.rs`, a `🔺️diff`, and an `↩️inverse`. Aggregators (`📄️document`, `🪢️synapses`, `🎲️generations`, `🧩️widgets`) re-export components. `📄️document` re-exports `update-camera` and `change-schema` (`📄️document/🦀️.rs:5-26`). `📦️packages` and `📥️provisional` have no leaf (see T2).
- **Undo, correct.** `delete-generation` restores the generation at its base index and restores the selection (`➖️delete-generation/↩️inverse/🦀️.rs:8-14`). `delete-widget` re-creates the widget at its base index (`🗑️delete-widget/↩️inverse/🦀️.rs:11-12`). `create-widget` inverts to delete-by-id.
- **Undo, incomplete.** Because the diff never removes synapses (W1), the undo of `delete-widget` restores only the widget. The graph state is consistent but corrupt in the way W1 describes.
- **Commands.** The editor enum maps 26 commands (`S/✏️editor/🦀️.rs:168-192`). The command module directories I listed exist. Text preview and text scan modules live under `owner-and-io`. No `todo!` or `unimplemented!` was found under the generation2d tree (grep over `generation2d/`, not over `DRAW/`).
- **Viewer.** Three declared commands (`flowEvalTick`, `flowEvalResolve`, `setContributions`) are all handled (`S/👁️viewer/🦀️.rs:94-112`, `:210-212`). The fallback refusal at `:111` is unreachable from the UI.

## 3. Preview evaluation against the draw flow

- **Operator coverage.** The draw extension registers 19 operators: `shape.rect/ellipse/circle/line/polygon`, `path.polyline/rect`, `style.fill/stroke`, `xform.translate/rotate/scale`, `group.merge`, `bool.union/difference/intersection`, `clip.apply`, `text`, `gradient.linear`. The struct count (19) matches the operator count.
- **Routing.** Preview evaluation sends every extension kind through one `ExtensionInvocation::new(extension_id, "evaluate", …, "flowEvalResolve")` (`S/🧵️preview-eval/🦀️.rs:226-236`). No per-operator branch exists.
- **Servability.** Kinds missing from the live registry are reported by `unserved_kinds` (`:149-151`, which calls `🖥️host/🚦️eval-status/🦀️.rs:56-66`). A run with unserved kinds stops re-arming (`:275`), and the on-demand activation request is emitted (`owe_attached_previews_carrying`, `:196-206`).
- **Degenerate inputs at operator level.** Missing shape inputs fail with `MissingInput` (`DRAW/🦀️.rs:34-37`). Kernel errors map to `EvalError::InvalidInput` (`DRAW/🦀️.rs:11-13`). Text family refusal is at `DRAW/🦀️.rs:428`.
- **Draw text refusals reachable by the user.** `draw.text` refuses an unknown family (`DRAW/🦀️.rs:428`). Text import refuses an unsupported family (`S/🚪️io/🦀️.rs:265`). Both surface as node faults. Whether the UI shows them is unverified (P2).
- **Progress and cancel.** Exist (P3). I did not verify the UI bar.

## 4. Schema variants and inference

- Widget kinds match across proto, GraphQL and JSON (S2).
- The `.wit` variant exists only in editor, presence and preview subdirectories, not at the root (S1).
- Inference: the root `🔣️.json` declares only `topology` (`S/🧬️schema/💡️inferences/🔣️.json`). The `👁️evaluation` inference is a second family with its own JSON, GraphQL, proto and TS files, and is not declared in the root inference JSON. Whether it is registered is not verified.
- The topology algorithm is correct for cycles (Kahn, with depth 0 and empty order on cycle, `🧭topology/🦀️.rs:77-79`), but edge counts include dangling synapses (W3).

## 5. Not verified

- The fault-to-UI path (P2). It crosses framework code outside this area.
- Undo runtime behaviour for no-op connects (W5).
- Whether any runner executes the two `.feature` files outside the searched trees (T1).
- Whether the `👁️evaluation` inference is registered (section 4).
- Whether the `🎲️generations` directory (59 lines, no inverse) is an aggregator or a missing mutation. Not read.

## 6. Gaps ranked

1. **Wrong results.** W1 (dangling synapses on delete), W2 (evaluation errors silently empty in inference).
2. **Wrong results, lower risk.** W3 (edge count), W4 (raw connect accepts self-loops and cycles), W5 (no-op undo may error).
3. **German requirement not met.** I1 (20 English-only mutation diagnostics), I2 (English fault prose).
4. **Promised but missing.** E1 (PDF export not routed), T1 (feature specs not run), S1 (no root WIT).
5. **User-reachable refusals.** E2 (SVG export refuses multiple drawings or nested drawings).
6. **Useful.** T2 (misleading test name), S3 (naming drift), G2 (silent numeric defaults).

No gap was found in: unimplemented or `todo!` paths under the subset, undo for component mutations, or operator coverage of the draw extension.
