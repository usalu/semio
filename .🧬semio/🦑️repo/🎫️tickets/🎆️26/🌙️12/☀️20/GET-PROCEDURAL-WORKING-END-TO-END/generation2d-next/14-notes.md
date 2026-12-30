# 🖼️ 14 — drawing readback (14a, 14b, 14c)

Apply in order after the `apply-all.sh` list (`patch -p1 -F0`). Verified only that they apply to a copy of the post-stack tree. **Nothing was compiled or run.** `apply-all.sh` was not edited, so 14 is not in its list.

The dry run of the list stops today at `08-localized-names` (flow host files that 14 does not touch); the base for 14 is the list without the patches that reject (08 and the later brep patches). 08 shares one file with 14a (`🌊️flow/📦️packages/🦀️rust/🦀️.rs`) and it still takes that hunk; 12 applies on top.

## What was wrong (checked against the code)

| claim | verdict |
|---|---|
| 1 preview blank | true. `🔣️wire` sends `""` as projection for anything but a plain rectangle; the lowering falls back to the kernel only for `"unsupported"`, so `""` fails to decode and yields no layer. |
| 2 export refused | true. `📤️svg-file/🧵️work` rendered handles with `render_scene_json` in the editor's own store; the draw component is a separate package that offered only `evaluate*` and `readText*`. Not reproduced in a browser. |
| 3 text lost | true. `TextEvaluationScan` visits direct output ports only, clip/gradient is Unsupported, the viewer asks for no text. |
| editor answer cap | true. `flowEvalResolve` shared the 8 192 B gesture quota. |

## One mechanism

- **14a** `🖍️drawing/📨️scene-pages`: the owner (`readScene`, a plain handler of the draw component) pages the flattened scene (one JSON node per line, 16 KiB pages, 4 MiB per drawing, omitted nodes counted). The reader keeps it in a 64 MiB cache addressed by the handle, which is the content hash: a complete drawing is never asked for again, a page that does not continue the entry is dropped.
- **14b** the settled evaluation hop asks for the first unread drawing; each answer returns on `flowEvalResolve` (marked by the echoed `drawScene`) and asks for the next. Editor and viewer preview lower the cached scene (transforms, clips, gradients, opacity, dashes, joins, groups, text, items inside lists). Progress percentage, refusal and omission show as canvas lines in en+de. The editor's evaluation routes have their own factory under `COMMAND_MAXIMUM_BYTES`.
- **14c** export reads the same cache. A missing drawing starts the same page chain tagged with the format; the download follows when the last page arrives. Omitted shapes raise a notice.

## Deviations from the design

- No `readSceneCancel`: the owner holds no per-request state; the reader cancels by not asking again (a superseded drawing is not continued).
- Text crosses as a text node, not as outlines: canvas and writers already draw text.
- The rectangle projection stays, only as the first frame before the scene arrives. It saves a round trip by construction; **not measured**.

## Open

1. `readText`, `flowDrawTextScan`/`Resolve` and the text custody are now redundant (the scene wins once complete). Deleting them is a follow-up.
2. Tests to adapt, expected to fail now: `📤️svg-file/🧪️tests` (export must receive pages first), any preview-eval law that lists a settled hop's invocations exactly.
3. The flow play app's preview does not request pages. It loses the in-process fallback for `"unsupported"` drawings.
4. The catalogue law (draw unit tests) compares owner and reader scene nodes per successful fixture case after disposing the handle. It does **not** run preview lowering or SVG/PDF/PNG/DXF per operator against an outside renderer; that needs a harness in a crate that links component, preview and writers.
5. The owner flattens and serializes a whole drawing in the turn of its first page.
6. `generation2d_scenes` (headless export) keeps its local store: it evaluates in its own process.

## Run

`semio-os-flow-drawing` (scene-pages), `semio-s-plugin-flow-draw`, `semio-os-flow-preview`, generation2d preview-eval, editor, viewer, svg-publication; `bun test` on `📨️scene-pages/🧪️tests/🟦️.test.ts`; then repackage the draw component so that `readScene` ships, and check one circle, one text in a list and one export in the browser.

## 14d — review of 14a–c (by reading only; nothing compiled or run)

Apply after 14c (`14d-flow-pages-and-drawing-laws.patch`). 14a–d apply with `-F0` to a copy of the post-stack tree without the patches that currently reject (07, 08, later brep ones). The flow host file moved while this was written; 14d still applied.

### Found in 14a–c and fixed in 14d
- A refused read stayed refused for the rest of the process (content-hash key, never asked again). Settled evaluations and a repeated export now ask again.
- The reader cache was bounded in bytes only; now also 4 096 entries.
- 16 KiB pages could not fit the flow app's 16 384 B raw command quota; pages are 8 KiB.
- `generation_output_layers` of an in-process evaluation (the evaluation inference, `drawing:out` when linked) read only the page cache and returned nothing for non-rectangles. It now reads the drawings the process itself owns (`read_owned_drawing_scenes`).
- Flow play app (open item 3): the settled evaluation asks for pages, `flowEvalResolve` folds them, a refusal is shown.
- Not a problem: `readScene` needs no manifest or descriptor row (handlers are not listed; `capabilities` is empty for `evaluate` too).

### Laws added
- `📨️drawing-readback` (generation2d io, `[[test]]`): one drawing per draw operator, owner and reader in **two processes** (two stores). Reader scene = owner scene; every `EXPORT_FORMATS` writer accepts it; preview layers painted as SVG agree pixelwise with the exported SVG under resvg; PNG coverage matches the SVG when the writer reports no adjustment; PDF header and DXF sections only. Text is compared by content (resvg has no fonts). The preview is painted by the test's own SVG painter, **not** by the TypeScript canvas painter. Needs a lock refresh (new dev-dependencies).
- `📨️scene-pages/🧪️tests/🟦️.test.ts`: no Rust source outside the draw component, the drawing module and three named in-process evaluators reaches a drawing store. The same scan emulated in Python over the current tree plus these patches reports nothing.

### Still open
1. **`readText` path not deleted.** It spans about 37 files (draw `📡️text`, resource owner that also carries evaluation and claims, `🔐️scene-read/📝️text`, generation2d text custody, instance-owner closing). Removing it without a compiler was judged likely to break the build; do it as its own patch with `cargo check`. Until then text is asked for twice and the scene wins.
2. A page answer that never arrives leaves the drawing "reading" in the preview; only an export asks again.
3. `readScene` answers in one turn and waits until the turn's grant carries 8 KiB: the real extension grant was not checked. It re-flattens a drawing when two readers alternate.
4. Not checked in a browser: the public action limits on the reply path, and whether the export's redispatched `exportDocument` (declared destructive) runs without a confirmation.
5. Tests expected to fail until adapted: `📤️svg-file/🧪️tests`, mounted generation2d composition laws, and laws that list a settled hop's invocations exactly (generation2d preview-eval, flow evaluation). No law drives the flow app's page chain.

### Run (additionally)
`semio-s-artifact-procedural-2d-io --test drawing-readback`, `bun test` on `📨️scene-pages/🧪️tests/🟦️.test.ts`, flow editor.
