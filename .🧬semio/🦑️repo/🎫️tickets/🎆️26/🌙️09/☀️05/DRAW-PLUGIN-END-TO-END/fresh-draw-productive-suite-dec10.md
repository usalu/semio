# Draw Productive Browser Workflows

The English suite runs on the macOS Chromium host and verified Draw component `b75d68151ae6ee9084054f4ff04605b88a98efc37e7219b590f8f6187ee2c7fc`. The host opened against current source before additional XML and panel diagnostic changes. These outcomes apply to those served bytes.

| Workflow | Observed result |
|---|---|
| Base editor, real PDF and reopen | Boot, blank and Demo, copy/paste/cut, folder attach, pointer rectangle, undo/redo, persistence, PDF and reload checkpoints completed. The extended sequence timed out after starting the subsequent 192-shape SVG replacement, so the complete check failed. |
| Attached 48-shape SVG, PDF, then 192-shape SVG | Passed. The first 48 took 1,434 ms; the second import took 14,656 ms and exposed all 192 logical layers, with 55 panel rows and zero captured faults. Its path differs from the failing first 192 import. |
| Attached SVG then reconnect | The 48-shape import reached the logical tree in 1,389 ms. Its folder event log remained at the initial 1,124 bytes. After reload, the expected SVG root did not appear within 60 seconds. The first test relied on the Saved label, so it did not distinguish an absent append from a reload before an eventual append. The probe now waits for on-disk growth and then restores the semantic tree. The revised check awaits execution. |
| Group persists and ungroups | Passed. Initial and reopened group order, depth and two children matched, both distinct colours were independently observed, and ungroup left both children at the expected depth. The actual folder event log grew from 864 to 2,501 bytes. No runtime fault appeared. |
| Appearance persists | The exact `#112233` fill painted 10,362 decoded pixels and the event log grew from 1,532 to 3,413 bytes. After reconnect, the engagement reported one layer while the initial Artifact locator snapshot returned four rows. The check failed before reading the restored fill. The revised check waits for exactly one named row before its Inspector and pixel assertions. |

The browser host reused a single verified publication. Elapsed import timings describe this managed run with concurrent host work. Viewer raster, 192/768 edit performance and startup are still in flight at this checkpoint.

## Image and Medium-Scale Export

The Demo-based PNG chooser was opened and received the generated file, but the root layer count stayed at one for 60 seconds. No browser fault was captured and the journey never reached Viewer. The revised case starts from the actual blank drawing, records file-selection metadata and then requires editor and Viewer pixels. This first failure does not locate the problem within the host read, guest import or publication pipeline.

The 192-shape edit case produced three real 384 × 288 PDFs. Independent PDF.js rerendering found 288 changed pixels after nudge and an exact undo digest match. Downloads took 53.388 s, 53.609 s and 53.303 s. The guest event spans in these three observations peaked between 4.834 s and 4.944 s. The test still failed on `AliasCapacity` at reconcile generation 75. These durations reflect the contention during this run and are distinct from the separate diagnostic run. The targeted recheck will also enable native PDF-phase diagnostics only for its 768-shape edit case, through the runtime's local storage opt-in.

## Full Suite Result

The complete nine-case wrapper verified the exact served artifact before and after the suite. Three cases passed (attached import/export/replacement, durable group workflow, repeated startup) and six failed. For 768 shapes, the logical tree exposed all 768 children, the panel emitted `AliasCapacity` at g84, and no PDF download began within 120 seconds. The targeted recheck separates native PDF diagnostics from the ordinary timings.

The startup probe reached visible canvas and its two animation callbacks in 5.437 s on the first navigation and 3.288 s on the second navigation within one Chromium context. First-contentful paints occurred at 3.272 s and 1.112 s on the navigation clock. Both worker-reported URLs yielded the same verified 173,557,201 bytes. Their query strings differed, both responses used `Cache-Control: no-cache`, and page resource timing did not enumerate the worker core requests. The shorter second navigation does not establish a core-response cache hit. Neither milestone is a fully painted Demo or input responsiveness measurement.

## Targeted Recheck

A second 48-shape attached SVG import reached the logical tree in 1.946 s. Its folder event log still stayed at 1,124 bytes for the full 60-second pre-reload persistence window. The revised check failed before refreshing the page, isolating the missing durable append from reconnection timing. [Persistence source trace](svg-import-folder-persistence-audit-dec10.md)

The revised appearance journey passed after waiting for the named Artifact row to update. The fill was still `#112233`, with 10,362 decoded pixels both before and after reconnect. The event log grew from 1,534 to 3,418 bytes and retained that size after reconnect. No faults were captured.

The blank-drawing PNG control timed out waiting for the file chooser. The first isolated diagnostic attempt tripped an unrelated generic dispatch-instrumentation anchor. The diagnostic runner now isolates only the two actual file reader/chunk modules and routes their original response through if instrumentation cannot bind. The normal renderer and served Wasm remain unmodified by this probe.

## Focused follow-up checks

The held `b75d6815` appearance run passed after waiting for the Inspector to show the sole exact named layer. Its fill was `#112233` and the independent canvas count was 10,362 matching pixels before and after reconnect. The attached event log grew from 1,534 to 3,418 bytes and remained at 3,418 on reopen. The held attached SVG case showed all 48 logical layers in 1.946 seconds and the event log stayed at 1,124 bytes for the full 60-second save assertion. The held Demo raster case reached `importImage` with one complete PNG chunk and the host dispatch returned with its owner current in 39 ms. Its layer count still held at 1. These runs verified the exact staged Wasm and hosted receipt around the workloads. The live Rust working tree has changed since that guest was published.

With selection bypassed for an isolated diagnostic, the held 768-shape PDF case did execute the export command and reached the complete two-minute download timeout. The regular 768 edit run separately stopped in an engagement selection wait before export. The renewed browser harness identifies the actual failing checkpoint for future runs. The exact held server was then stopped and a new native Wasm/materialization run was started against the edited working tree.

## Current follow-through

The repaired TypeScript PDF producer passed all 15 focused tests, including independent painting, grant equality and cancellation. The complete package gate then passed 728 tests, strict typechecking and publication-authority checks. The real native reconcile-cursor crate passed all four record tests, including both new diagnostic cases. The new component build admitted its 839 source units and entered native compilation after the older verified server was stopped. Another native PDF test is independently waiting for the managed memory grant. The ticket stays open until the new exact guest is published and the mounted regressions are resolved.

## Updated guest and durable SVG

The managed build published `ca78b8d43f57f8ba1973efdae1b16b27757b2d91d9e53e8af5dd29d294ce95a3` with a current source verdict, and independent SHA-256 verified all 41 staged files. The hosted receipt and all three core digests matched. The attached 48-layer SVG case passed after the installed host persistence wiring. Logical intake took 1,927 ms, the event log grew from 1,124 to 3,792 bytes and all 48 layers returned after reopening in 5,567 ms. The browser run verified the exact artifact around the whole case. The next diagnostics cover raster, the retained Layers panel, 768-layer selection and export-only PDF.

The updated guest's 192-shape mixed intake displayed all logical rows in 2,452 ms. The scoped Layers panel fault now identifies `DocumentSeal(Allocation)` at generation 83. The same fault appeared in both 768-shape runs. The 768-shape selection probe completed its canvas hit and Layers row selection, reaching `1 layer · 1 selected`, before timing out on the first PDF. The separate export-only 768 run also timed out. The first raster attempt encountered an incompatible test fixture before file selection; the mounted file-import fixture now has its own schema and name, separate from the same-ID replacement oracle, and passed all 2,304 independent decoded pixel checks. The corrected mounted raster recheck is running.
