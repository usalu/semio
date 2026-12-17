# Page-Backed Scene Raster Migration Map — 10 December

The preparation cursor validates width × height and copies every RGBA sample into one Vec before allocating Arc<RasterImage>. That vector, including a partial candidate on cancellation, is subject to the 1 MiB indivisible release frontier. No scene-page implementation or end-to-end proof exists yet.

A clean proposed owner is PagedRasterImage { width, height, pixels: PagedBytes<{usize::MAX}> } held in Arc with a PagedRasterLease using ArcLeaseRetirement. The preparation cursor must admit the original paged backing via the same retained ledger/effect, copy row-major RGBA octets under its work receipt, retain all partial pages on failure, and publish the exact source identity. The picker is adding an owned row-major pixel-source trait to its paged PNG encoder.

## Consumers requiring coordinated migration

- Scene raster and DocumentRasterJob: RasterSceneInput validation, RasterSceneJob image lookup, affine sampling, direct composite publication and its image table currently require Arc<RasterImage> and RasterLease. Updating only RasterSceneAsset breaks both direct and transformed raster rendering; the compositor and affine sampler need a page-aware source contract or their own funded bounded read path.
- Trace job: validates the same owner, holds RasterLease and reads pixels to build luma/masks; it needs the paged lease with exact RGBA access and unchanged alpha/luma semantics.
- SVG writer: constructs the old PNG Encoder with RasterLease; migrate to the paged encoder and preserve its cancellation and URI owner release.
- PDF writer: image stream phase accesses indexed RGB and alpha bytes; switch these reads to the page source while preserving channel order and masks.
- PreparedRasterSourceWork, PagedPreparedRasterSourceWork, mounted source stamps and candidate-raster: Arc pointer equality binds source identity; change lease types together and keep exact allocation identity across publication, rebind, cancellation and Editor access.
- Scene view and viewer projection only require asset identity and authored display bounds, but the RasterText owner must borrow the paged encoded URI; the guarded JSON patch addresses the latter.
- Test fixtures construct Arc<RasterImage> directly throughout scene raster, trace, boolean, retirement, SVG and PDF suites; migrate them all to paged owners and retain third-party pixel/PNG/PDF oracle comparisons.

The existing framework RasterSceneContent::Pixels variant and generated/cropped RasterImage owners are separate raster outputs and can remain contiguous only where their actual maximum allocation and retirement budgets permit. An unbounded conversion from the new scene page source back to RasterImage would recreate the failure.

## Validation needed

Use the original finite Source and Work wallet with physical allocator observations and ≤1 MiB per-release grants. Cover partial preparation, cancellation at every backing frontier, two shared leases with identity-preserving replacement and closure, 960 × 960 and 1600 × 1600 RGBA samples, trace luma, affine/direct raster output, PDF RGB/alpha, SVG PNG bytes, and exact Viewer/Editor source identity. No performance or end-to-end result is asserted by this map.

## Staged producer and extracted proof

`paged-scene-preparation.patch` stages the canonical Arc<PagedRaster> scene source, a PagedRasterLease with ArcLeaseRetirement and the picker pixel-source trait, ledger-funded sample pages, and explicit custody for failed shared birth or vector publication. It also stages trace luma and PDF RGB/alpha paged reads and a persistent language-neutral sample law. This is a partial composite: raster compositor and affine input, SVG, mounted source workers, and existing fixtures still require migration before it can compile. All current live-file anchors were checked without writes.

An extracted native EffectBank test using the same PagedRaster, ledger slot/push and ArcLeaseRetirement mechanics passed for cancellation at 0 and 1,030 samples and complete 960 × 960 and 1600 × 1600 images, with per-release grant capped at 1 MiB. The persistent law uses the actual staged lease type; the extracted run substituted its equivalent local lease because the full composite was not applied. The production preparation cursor, trace/PDF paths and failure injection remain unverified.

## Framework source migration

`framework-paged-raster.patch` moves PagedRasterLease into the pixels codec retirement module and introduces RasterSourceLease for independently retired paged sources and existing generated contiguous sources. The staged affine sampler and compositor read RGBA by source index, and the staged stack planner follows the same source interface. The scene patch uses that lease and passes it through to direct compositing and affine sampling. Picker is adapting the generic PNG source bridge to this framework lease.

A native extracted-source test of the actual staged affine and compositor core matched 2 × 2 paged and contiguous sources against a tiny-skia render under EffectBank, including funded retirement. That run excluded the stack submodule and covered nearest sampling; an expanded test including stack compilation, bilinear, area and cancellation is staged but could not yet be rerun after its native artifact lane was collected. The full scene fixture migration and composite Cargo/Wasm validation remain open.


## Fixture and SVG export migration status

`viewer-canvas-paged-uri.guarded.patch` projects the established prepared URI owner in bounded checked page slices. `paged-scene-fixtures.guarded.patch` stages scene fixture constructors and source lease assertions; `paged-pdf-fixtures.guarded.patch` stages four PDF fixtures and depends on the scene testkit constructor. Their exact current-source guards were checked in memory; these additions have not been compiled.

The SVG exporter still owns the old contiguous encoder. Its standalone `advance(grant)` is used by Editor, while the paged PNG/URI worker requires an original allocation effect. A retirement wrapper must delegate cancellation and `close_step` for partial work, and both original and standalone callers must fund the worker before SVG image output can be migrated. No SVG production patch or proof has been completed. SVG and image-I/O fixture changes remain pending.

`svg-paged-export.DRAFT.patch` and `svg-paged-fixture.DRAFT.patch` now contain a guarded draft of the SVG work and the existing third-party PNG decoder fixture migration. The draft uses the existing original scene effect for the paged PNG/URI worker, retains a bounded retirement wrapper, and creates `BlockingTurns` for the synchronous Editor call. Its extracted syntax check passed parsing but could not type-check without the matching native Draw and pixels artifacts. It has not been run, and must not be composed as verified code until native type checking, an original-wallet cancellation test, and the independent decoder fixture pass. `paged-image-fixture.guarded.patch` covers the image-I/O fixture with the shared testkit helper; its feature visibility also remains unverified.

The exact SVG retirement adapter was compiled against the retained `qf3ff80` framework value/2D artifacts and exercised through `BlockingTurns` and `ControlledRetirement` with a minimal stub child. The first run exposed a missing terminal release quotation; the draft now supplies it, and the isolated adapter test passes. This does not exercise the real PNG worker, Draw writer, allocations, or an EffectBank wallet.

The draft SVG URI page-read loop was separately exercised against the real 13,672,246-byte generated PNG URI: it emitted 6,676 bounded chunks and reconstructed the exact bytes across all page boundaries. The test used the retained framework paged bytes implementation and a cold test fixture; it does not prove original-effect accounting or cancellation.

The SVG draft also needs work-accounting redesign: the PNG/URI worker can perform multiple paid child units in one writer step, while the writer currently increments `work` once per step. Simply constraining the synchronous effect to the existing `grant=1` would stall the worker’s atomic two-unit PNG-to-URI transfer. The final implementation must reconcile maximum work, the synchronous caller, and low-grant liveness, and test that contract before composition. The staged SVG fixture now includes cancellation at multiple partial worker points, but it remains unrun.

The full extracted SVG writer and actual paged PNG/URI code compiled together against native framework artifacts with a minimal stub Draw scene/model and a contiguous raster lease fixture. Independent exports under grant 1 and 4096 produced identical SVG; Sharp parsed it and rendered the exact 2×1 RGBA. Five cancellation cuts drained through framework original effects. The writer’s non-Sync owner required `#[value(send_only)]`, now in the draft. The actual Draw scene types, real page raster lease, `advance_original` scene driver, cumulative EffectBank and production package remain untested.

The work-budget issue described above has a staged fix: the bridge transfers PNG pages to its retained pending owner and constructs the URI worker in separate one-unit effects; SVG charges the actual performed child work and caps its synchronous effect to the remaining grant and maximum. Exact extracted real encoder/URI/bridge sources completed a 2×1 image in 209 one-unit original effects, with real pending-owner cancellation and URI-construction refusal; Sharp independently verified exact RGBA and canonical base64. The persistent bridge tests passed in the integrated extracted overlay. The full SVG writer was then tested with actual framework PagedList samples and an Arc page-lease implementation; both grant sizes matched, five cancellation cuts closed, and Sharp rendered the exact expected pixels. The remaining typed gate is the actual Draw scene/model and job fixture compilation.

Editor’s `svg_from_plan` still flattens SVG pages into one Vec and String and its caller clones the plan. That final structured Media custody is not bounded by the current SVG writer changes and must be addressed separately for large SVG output.
