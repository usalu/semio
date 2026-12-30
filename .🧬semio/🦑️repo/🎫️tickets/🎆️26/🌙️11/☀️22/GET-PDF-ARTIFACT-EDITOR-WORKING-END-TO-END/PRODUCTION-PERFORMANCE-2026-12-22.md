# 🏎️ PDF 1.7 editor performance audit (2026-12-22)

Read-only code reading. No build, test or run; no timings were measured here. **C** = confirmed by reading the code, **S** = suspected (verify first). Line numbers are as read today on a shared worktree.

## Paths

| Short | Path |
|---|---|
| `B/` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/` |
| `E/` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/` |
| `REG/` | `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/` |

Symbols: P pages, N page objects, I image objects, T text runs, H search hits, R admitted stream roles, S file bytes, F free object numbers.

## The four flows

**Open.** Host transfers the file to the guest. Controlled decoder phases (`B/🚪️io/📥️import/🔁️controlled/🦀️.rs:26`): AllocateFile, PrepareFile, TransferFile, StashFile (keeps the original bytes), AllocateLift, Lift (the whole document), TransferLift, ClosePositions, DigestGraph (SHA-256 of the retained graph), Publish. Nothing is visible before Publish. Then the first refresh paints all pages (finding 1). Progress and cancel exist. Paged path refuses files over 16 MiB (`:69`, `:79`).

**Type one character.** Text drafts commit explicitly (`🔌️plugin/🪟️window-kits/📝️text/🦀️.rs:224-250`, `commit: "explicit"`), so keystrokes in a draft should stay in the host (S for the PDF inline fields: their commit mode was not traced). On commit: mutation → diff → whole snapshot clone and role validation (finding 4) → `UiDirtyScope::Full` → every layout window re-rendered, hidden tabs included (finding 3) → whole-document repaint (finding 1) → JSON parse and full redraw (finding 2).

**Scroll / zoom.** Camera pan/zoom is host-local and redraws every layer each frame (finding 2). Wheel only zooms; there is no wheel scroll (`E/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:596`, C). Zoom/fit/go-to-page commands go to the guest, set `UiDirtyScope::Full` (`B/✏️editor/🫧️transient/🧵️work/🦀️.rs` `ViewCommandWork::step`) and miss the canvas memo, so the whole document is repainted and resent (C).

**Save.** Native Save is step-wise and cancel-aware (`B/✏️editor/💾️native-save/🧱️program.rs:144`), with incremental append when the original is retained, so it is the better path. Export/`encode_natural_file` uses the synchronous `encode_pdf` (finding 8).

## Ranked findings (expected visible gain against risk)

### 1. The page canvas paints, decodes and serializes the whole document for any change (C)
- `B/✏️editor/🖼️page/🗺️scene/🦀️.rs:50-87` `canvas_paint`: paper layers for every page, `placement()` over every page (`:17-22`), fresh `FontMeasurements`, every object painted into `serde_json::Value`; `:38` serializes.
- `B/✏️editor/🖼️page/🔆️image-preview/🦀️.rs:18-75`, called at `scene/🦀️.rs:197`: **each image in the document is decoded, resampled pixel by pixel, PNG-encoded and base64-embedded on every repaint**. No cache.
- `B/✏️editor/🖼️page/🪟️windows/🦀️.rs:388-401`: the only memo holds one entry, only for scenes of at least 512 KiB (`:357`), keyed on view, selection, overlay, viewport and whole-snapshot equality (`:390`), and it clones the snapshot (`:399`). Selection, hover overlay, zoom, search or a peer cursor all miss.
- Also `scene/🦀️.rs:101,256`: form painting has a document-wide budget of 50,000 operations, so later forms stop painting on large documents (correctness, C).
- Cost: O(N + image pixels) per interaction, plus O(scene bytes) serialize, page split and hash, plus the same again across the wasm boundary.
- Fix: cache layers and image PNGs per page (and per image object) keyed by page revision; emit only the visible pages ±1 and placeholders elsewhere (needs the viewport/scroll reported to the guest); move selection, search and presence into a separate overlay lane; publish page by page.
- Test: JSON fixtures of 5 and 500 pages with identical page content; assert layer count, scene bytes and images-decoded count for "select one object" are equal (within paper placeholders). Zero image decodes on a selection-only change.

### 2. The canvas host redraws every layer every frame, and parses the scene more than once (C)
- `E/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:315-347` `renderFrame`: no viewport culling; `records.find` and `records.filter` per frame (`:341`).
- `E/📐️Canvas2dHost/🎨️paint/🟦️.ts:209-250` `paintCompositedLayers` walks all layers twice; `drawSceneNode` (`:127`) builds paths per frame.
- `E/📐️Canvas2dHost/🔶️scene/🟦️.tsx:97-99` and `:205-212` parse `layersJson` again besides `layers-session` `parseLayers` (~`:215`). Synchronous on the main thread.
- Cost: O(layers) per pan/zoom frame; up to 3 × O(scene bytes) parse per scene change.
- Fix: compute layer bounds once at parse and cull against the camera rect; cache `Path2D` per layer; share one parsed result; rasterize static pages to bitmaps during gestures.
- Test: a language-neutral layer-list fixture plus camera; assert the number of draw calls on a recording 2D context equals the visible layers; assert one `JSON.parse` per scene string.

### 3. The hidden "source" tab pretty-prints the whole document on every full refresh (C by reading, not run)
- `REG/✏️editing/🧾️payload-wire/🦀️.rs:199-201` `snapshot_edit_source`: whole snapshot → DSL value → pretty JSON, streams and images included.
- Called by `REG/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs:442-443`, from `B/✏️editor/🦀️.rs:286`.
- The layout puts Details and Source as two tabs of one stack (`B/✏️editor/🖼️page/🪟️windows/🦀️.rs:245`); `collectWindowIds` returns **all** stack children (`🧰️framework/🔨️modules/🖱️ui/🧬️contract/🖼️presentation/📐️layout/🟦️.ts:66`), and the refresh treats them as mounted (`E/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx:23`).
- Cost: O(S) time and several times S memory per edit and per view command, for a tab nobody sees.
- Fix: refresh only the active tab of a stack (framework, helps every app); and make the source body lazy (on request, windowed, streams elided by reference).
- Test: fixture with a layout where Source is a background tab; assert zero source renders after an edit; byte cap on the body for a 10 MB image fixture.

### 4. Every edit deep-clones the snapshot and revalidates every stream role (C)
- `B/🧬️schema/🔺️diff/🧾️pdf-diff-aggregate/🦀️.rs:161-162` `base.clone()` (objects, image bytes, pages, roles); `B/🧬️schema/🔺️diff/📄️page-info-and-pages/🦀️.rs:270-271` copies all pages again.
- `pdf-diff-aggregate:277` → `B/🧬️schema/🪪️stream-roles/🦀️.rs:140-148`: ends with `validate_role_inputs(next, next, &[], next_roles)`, so **all** roles are treated as replacements: `:128` pairwise duplicate scan is O(R²), and `:129-131` runs two closures per role with `Vec::contains` (`B/🧬️schema/🔗️graph-source/🦀️.rs:118-145`). `:142-146` also scans `next_roles` per role. Surviving roles are also cloned into `retained`.
- Not on the typed-edit path: `carry_graph_edit` (`graph-projection/🦀️.rs:29-32`, two full re-lifts) runs only for direct COS mutations or role changes (`pdf-diff-aggregate:278`).
- Cost: O(S + R²) per committed edit.
- Fix: validate only roles added or changed by the diff plus roles whose inputs changed; index roles by (identity, kind); share pages, objects and bytes structurally (`Arc`/persistent lists).
- Test: fixtures with R = 10 and R = 10,000; count closure evaluations and cloned bytes for a title change; both must be independent of R and S.

### 5. Open: nothing shows until the whole document is lifted; 100 MB is refused (C; contiguous path S)
- Phases and caps above. `🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs:495` uses the same 16 MiB admission, while the browser file limit is 512 MiB (`E/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts:129`).
- The original bytes are retained and the snapshot holds typed pages and the object graph, so memory is a multiple of S (S for the factor).
- Earlier measurements by others (`📓️thesis-open-performance.md`, not re-measured): 1,550-page thesis opens in 475-591 s, with about 28 % of worker time in the clock host-import glue.
- Fix: lazy lift: xref and page tree first, publish page 1, lift the rest in cancellable slices; lazy stream decode; digest incrementally during transfer; read the clock every N fuel units.
- Test: generated 500-page and 100 MB files from a JSON recipe (`large_pdf`, `B/✏️editor/🧪️tests/🔬️unit/🧰️harness/🦀️.rs:120`); assert work units before the first page publish are independent of P.

### 6. Search reruns on every canvas render; quadratic, not cancellable (C)
- `B/✏️editor/🫧️transient/🧵️work/🦀️.rs:263-264`: with a non-empty query, each render runs `search` then `hit_layers`.
- `B/✏️editor/🖼️page/🔭️view/🔍️search/🦀️.rs:52`: filters all runs for every page, O(P × T). `B/✏️editor/🖼️page/🪟️windows/🦀️.rs:425-426`: whole-document placement, then linear `find` per hit, O(H × N).
- `cancelled` is `|| false`, progress is a no-op (`work/🦀️.rs:135,263`).
- Fix: cache the text index per page revision, bucket runs by page once, id → rectangle map, run as a cancellable job with incremental hits, paint only visible hits.
- Test: fixture with a query and expected hits; count run visits (≤ T) and id lookups; rerender without a query change does 0 searches.

### 7. Repeated whole-document placement and object walks (C)
- `windows/🦀️.rs:425` (`hit_layers`) and `:441` (`peer_overlay_layers`, which does return early with no peers) each call `placement()`; with search and peers one render places the whole document three times including `canvas_paint`. `:442` also does a linear find per peer mark.
- `scene/🦀️.rs:90-98` `object_displayed` places the whole document to test one id.
- `B/✏️editor/🖼️page/🎬️actions/🦀️.rs:285` `object_topology` lists all objects after each document change.
- Fix: one per-page placement cache with an id index, shared by all of these.
- Test: instrument "pages placed": 0 extra for a render with no query or peers, 1 for a single-object edit.

### 8. Export is synchronous and fully re-lifts; smaller writer and save costs (C)
- `B/🚪️io/📤️export/🧬️encode-and-reconcile/🦀️.rs:270-285`: `Reading::of` lifts the whole retained graph before knowing whether anything moved, and again per graft round; `regenerate` lowers the whole document. No progress or cancel (`encode_pdf`, `:21`).
- `B/🔨️modules/📝️writer/🦀️.rs:134`: `free.iter().position` per free number, O(F²). Trivial fix: iterate with index.
- Native Save: not fully traced. `🧱️program.rs` falls back to a whole reference reconciliation (`prepare_reference`, one unsliced construction) on some routes (S for how often).
- Fix: route export through the stepped save program; skip `Reading::of` for unchanged documents (dirty lanes from the diffs); index the free list.
- Test: round-trip fixtures checked with a third-party reader; assert 0 lifts when unchanged and progress events with a mid-way cancel.

## Suggested order
3, the image cache part of 1, and 6 are small and contained. Then 4 (role validation first), then page virtualization (1 + 2 together, one contract change), then lazy open (5).

## Also noted
- `B/✏️editor/🖼️page/📝️page-text/🦀️.rs:6` `replace_page_unicode_text` puts the whole new page text into the first text run and empties the others, which loses layout (correctness, C from an earlier read).
- `identities_of` (`graph-source/🦀️.rs:77-91`) scans all objects per direct value during role recording: possible O(streams × objects) in lift/projection (S).
- Viewer (`B/👁️viewer/🦀️.rs:91-96`) renders through its own `main::render`; not traced.

## Existing benchmarks and measurements
- No PDF `[[bench]]`/criterion target found. `repo` MCP has `bench_list`/`bench_run`/`bench_compare` (not run).
- Scaling law tests: `open_cost_scales_with` at 120 and 600 pages (`B/✏️editor/🧪️tests/🔬️unit/📄️natural-route/🦀️.rs:63-66`), returning `OpenCost` turns, bytes and wall (`🧰️harness/🦀️.rs:38`); it bounds turns, not time. Real-world round trips in `📝️registered-edit/🦀️.rs:659-669`.
- Run narrowly: `sh native-cargo.sh test -p semio-s-artifact-stdio-pdf-page-editor-tests --lib -- <filter> --test-threads=1`.
- Ticket scripts (bun, against a running pane): `sweep-document.ts large-en|large-de` (open, edit, save, reopen with timings), `probe-large-open.ts`, `probe-large-cancel.ts`, `diag-thesis-open.ts`, `diag-worker-profile.ts`, `diag-canvas-turn.ts`; `large-documents-run.sh` (native, snapshot-value tests).
- Missing: any per-interaction frame or latency budget test. Add a browser probe recording long tasks and input-to-paint for select, zoom, search and commit on 5- and 500-page fixtures.
