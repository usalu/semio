# 🔎️ Pre-compile review: comments, frames, templates, displays, lane chunks

Read by hand; no cargo, no `tsc`.

## Fixed
| Where | Defect | Change |
| --- | --- | --- |
| `NodeGraph/🗒️annotations/🖱️layer/🟦️.tsx` | Two users: the open editor compared its draft with the latest text, so applying only a colour wrote the old text back over another person's edit. | Compares with the text and colour the editor opened on. |
| `NodeGraph/📺️displays/🟦️.ts` | An SVG value with a lone surrogate made `encodeURIComponent` throw during render. | Surrogates are replaced first. |
| `NodeGraph/📺️displays/🟦️.ts` | A picture source had no size bound. | `DISPLAY_IMAGE_CHARS` (2,000,000); longer values are written as clipped text. |
| `🧊️wgpu/🕸️node-graph/🗒️annotation-gestures/🦀️.rs` | A read-only graph still started a move or resize and dispatched `nodeGraphEdit`. | The press needs `sync_cache.editable`. |

TypeScript after the fixes: annotations 11, displays 4, templates 3 pass. The Rust edit is not compiled.

## Doubts
- Native frame drag with more than 150 members: `annotation_release_into` publishes one `nodeGraphEdit` per 150 members under one gesture id. Input: a frame holding 151 nodes. If history does not merge actions of one gesture, that is two undo steps.
- `template_fragment` (Rust) and `templateFragment` (TS) keep a wire that names no neuron of the tree; `edit.paste` would then insert a dangling edge. Input: a template with `neurons:[a]`, `synapses:[a→missing]`. Only an extension declaration can cause it.
- `Ctrl/Cmd+C` on a frame in the hidden list copies the frame alone, while `Ctrl/Cmd+D` takes its members too.

## Checked without finding a defect
- Undo and redo (every change is existing child leaves), replica ids of pasted annotations, clusters refusing annotations.
- A frame drag lists each member once (React and native), so `drag-nodes` gets no repeated target.
- Chunk keys: content hash with a repeat suffix; chunks concatenate to the payload and cut on character boundaries.
- Imports, dependencies (`pack` is the lib name of `semio-framework-pack`), `FlowExtensionMembers` and `FlowExtensionContributes` literals, `render` and `render_source` callers, fixture paths.
- SVG is only ever an `<img>` data URL; all value text is rendered as React text. Label files carry English and German.

## Not read
Tidy TypeScript and its tests, the catalogue spotlight internals, extension manifest admission of templates and displays, the existing node-graph-edit unit tests, the gui parts of the flow plugin that only pass annotations through.
