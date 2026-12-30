# Native Tender PDF through the retained Layout producer

Read-only source review; no build or integration test was run. See `layout-mounted-natural-file.md` for the current generated-document path and its verification limits.

## Existing producer and ownership

`LayoutPlayApp::build_tool_job` admits `exportPdf` as `LayoutOriginalExportWork`. Its retained `advance_export` checks the mounted command, operation and exact snapshot owner, resolves selected pages and creates `LayoutExportJob::from_admitted` with the operation/generation, original snapshot, output chunks and parent identity. It supplies original image and Drawing ownership, advances under retained budgets, exposes progress and eventually returns `WorkStep::CompleteDownload`. The PDF branch of this existing engine is the appropriate producer; the synchronous Layout interchange composer is not an equivalent threaded-text renderer.

`with_pdf_source` attaches editable Layout JSON. It does not preserve the exact Tender snapshot or Tender's original file bytes. A Tender round trip therefore requires explicit, opt-in, bounded ownership and attachment of Tender source, plus an actual PDF attachment importer; attaching only Layout JSON cannot satisfy it.

## Existing mounted handoff

Tender's `OpenLayout` runs `checked_layout` and emits `SpawnPluginInstance` with the Layout app and natural JSON. `applySpawnPluginInstanceEffect` and `ensureSpawnedPlugin` create a new mounted instance, call `prepareSpawnedNativeJsonV1` and `importAppMedia`, then `keepGeneratedDocument` initializes, persists and focuses the new document. The latter returns only a boolean; the effect is one-way and does not provide a correlated export result, an export cancellation chain or a generated-session handle back to Tender. Its descriptor and mounted native behavior have not yet been proved in a browser.

A direct native Tender export needs a host-owned operation which retains the exact Tender source identity, creates or admits the generated Layout under an explicit lifetime, waits for successful initialization, exports from that same mounted Layout snapshot and closes or retains it deliberately. Cancellation, errors, document revision checks and bounded output must propagate across every step. Focusing a new tab and asking the user to export manually is a useful existing workflow, but is not a direct Tender PDF job.

## Shared host export route

The host already implements retained media export via `submitMediaExport`, `pollMediaExport`, `takeMediaExportChunk` and `cancelMediaExport`, checking instance, parent document, base revision, offsets, progress and caps. The document-transfer host also has `exportMediaFile` and a declared-media download path. These APIs require a mounted Layout instance and its own snapshot identity; they cannot accept a Tender snapshot directly.

Layout's declared media outputs currently cover SVG (`layout:out`) and natural JSON (`artifact:native`). The media job factory accepts only `MediaKind::Vector` and `MediaKind::NativeJson`; its retained producer already uses `LayoutExportJob::from_admitted`, `with_snapshot_close_lease`, output credit and `ArtifactMediaExportResult`. PDF listed in export format metadata is not itself a `submitMediaExport` port. Exposing a PDF media output through that factory can reuse the retained PDF renderer and existing host transfer instead of adding a renderer. The port needs an explicit descriptor, MIME `application/pdf`, PDF schema, page and source policy, original-image/Drawing admission and the same snapshot lease, budgets, cancellation and terminal cleanup. Confirm options transport before choosing a fixed or configurable profile.

The current PDF engine's `binary_output()` sends binary formats through its base64 stage, and package commit chooses the encoded buffer. Existing media projection is for vector output. A PDF media factory must explicitly support raw PDF media chunks or an independently verified decoding contract; merely selecting PDF and declaring `application/pdf` would send the wrong bytes. Also verify the actual PDF format schema against repository contracts rather than inventing one.

An alternative is dispatching the existing mounted `exportPdf` window action and routing its segmented download, but there is currently no correlated host continuation from generated Layout creation to that command or back to Tender, and its download result is owned by Layout's operation. Either route needs explicit lifecycle and ownership; the media route has reusable identity and transfer checks.

## Required proof

Exercise the actual mounted Tender → generated Layout → retained PDF job → host output route, with PDF.js or another independent parser checking multi-page text, page order, and optional exact Tender attachment/recovery. Cover cancellation and revision changes during both creation and export, size limits, failed mounting, output encoding and owner cleanup. The prepared independent checks and source inspection do not establish this end-to-end route today. The current Store replay source/build and available disk are known constraints; no incomplete PDF command should be mounted on the basis of this review.
