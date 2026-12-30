# Page turns in the 120-page PDF (WAVE-4/speed)

## Measured on http://127.0.0.1:6263/ (`perf-turns.ts`, `turns-before`, traced)

| Gesture | canvas gone at | canvas back with the new page |
|---|---|---|
| one PageDown | 1233 ms | 2979 ms |
| second PageDown | 951 ms | 3553 ms |
| ten PageDown at once | 882 ms | 8813 ms |

Guest worker: 2.4 s busy for one turn (wasm 1.5 s, 161 requests), 7.5 s for the burst (wasm 6.0 s, 372 requests). The guest is the bound; no intermediate page was ever painted.

## Changed

- **Old page stays visible (live TS):** `Interpreter/🖼️surface-views/🟦️.tsx` replaced any non-ink surface by a bare `<progress>` while a scene lane loaded. It now keeps the last complete scene on screen with the bar over it (`🚚️surface-scene-lanes/⚛️receive` reports `loading`). In-source suite of the Interpreter: 263 pass, 2 fail with and without the change. No new law; not seen in a browser (6263 is an older build).
- **Thumbnails (patch `1-thumbnail-picture-budget.patch`, not compiled):** the strip window now ends at 4 MiB of pictures.

## Not done

- **Latest wins.** Merging needs to know that two next-page presses sum. The shell is domain neutral and the guest takes no count, so it needs a declared merge rule on the action (`ActionDefinition`, Rust) plus a `count` the guest honours; then the shell holds view actions while one runs, merges them there, and edits no longer queue behind them. Nothing of this is written.
- **First pixels under 100 ms, neighbouring pages in idle time.** Not attempted. One turn costs over a second of guest CPU, so preparing neighbours needs the guest's work per turn profiled with function names first.

## Update: why one page turn costs what it does

**The cause is read in the source, not profiled.** The view command answered every `next-page`, `previous-page`, `go-to-page` and zoom with `UiDirtyScope::Full` (`✏️editor/🫧️transient/🧵️work/🦀️.rs`): every mounted body was rendered again, the thumbnail strip with its pictures included, and each paged picture is a host round trip. Only the canvas, view controls, text layer, outline and comments depend on the page. This fits the growth with the page count (about 23 guest requests per turn for 3 pages, 161 for 120), which was not split by surface.

## Patches for the next engine build

Both apply to the live tree without fuzz. Neither is compiled.

- **`1-thumbnail-picture-budget.patch`: final.** The strip window ends at 4 MiB of pictures.
- **`2-page-turn-scope.patch`: final.** A step that only moves along the document publishes five bodies instead of everything. Law: `only_a_step_along_the_document_leaves_its_lists_unchanged` (page-editor tests). The reader's view path is unchanged.

Expected, not measured: a page turn no longer renders thumbnails, layers, attachments, signatures, object and accessibility bodies.

## Still open

- Latest wins: nothing is written (see above). The smallest sound version: `merge: sum | replace` on `ActionSemantics`, a `count` on next/previous in the guest, and one waiting slot per merged action in the shell's input funnel, superseded presses settled as `superseded`.
- Deep compare in `adopt_objects`, `PageSheet::of` per call: unchanged; `interaction_cost_by_document_size` is in the integration's native run.
- Profile by name once `wasm-slim.sh names` has run.
