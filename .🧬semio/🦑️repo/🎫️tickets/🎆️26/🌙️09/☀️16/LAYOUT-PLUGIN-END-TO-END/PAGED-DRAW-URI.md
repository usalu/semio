# Paged Draw Raster URI Transition

The mounted Draw candidate currently retains the source image as an Arc<RasterImage> and drives RasterUriWork. Its PNG and URI stages each reserve an entire output Vec; a turn grant below the complete extent causes repeated no-progress results.

## Existing owners

- Framework pixels png/encode work/📄️paged.rs exposes PagedPngRasterSource and PagedPngEncodeWork. A source must implement RetireOwned, dimensions, byte extent, checked indexed byte access and access depth. Each advance admits one byte or one backing reservation through RetainedAllocationEffect.
- png/encode uri/📄️paged.rs builds PagedPngDataUri from PagedBytes. Its reserve and append demands are individual page and indexed-lookup operations.
- png/encode bridge/📄️paged.rs composes the two while retaining source custody until controlled closure.
- RasterLease already owns Arc<RasterImage> with controlled retirement. A direct PagedPngRasterSource implementation can borrow width, height and pixels, return pixels.get(index).copied(), and report unit depth for its contiguous lookup; no input clone or conversion is necessary. Validate the depth contract against the original effect owner before adoption.
- PagedPngDataUri exposes PagedBytes, whereas mounted SceneJsonSource requires Utf8Text chunks as borrowed &str. A safe bounded textual page loan with accounted lookup or a funded ASCII-to-PagedUtf8 conversion must bridge this mismatch. No whole-buffer UTF-8 validation, allocation or unchecked cast should be introduced.

## Required transition law

For each funded turn, either one page frontier is admitted, bounded source bytes advance, or no state changes when the grant is denied. Cancellation and source replacement retire the original raster lease, intermediate PNG pages, URI pages and projected text before terminal state. The published output must equal the contiguous encoder bytes for the same raster and the independent PNG/base64 oracle; a grant below total output size but at least each quoted page demand must still finish. JSON projection must quote traversal and any text-page construction against the same source turn.

## Pending proof

Check page allocation maximum and cumulative funding; verify effect-based worker integration and source identity across take/close. Add shared fixtures for page-boundary PNG/URI output, denied/resumed grants, cancellation at every owner transition, and same-identity raster replacement; decode resulting PNG via existing third-party image oracle. Run governed native typecheck and these tests when capacity permits. Per-byte progress in current page owners may require batching under original work accounting before acceptable large-image throughput. No production behavior was changed by this note.

## Implementation and verification on 2026-12-12

Mounted Draw now drives the framework paged PNG-to-URI bridge under its existing original source turn. Each advance first admits the bridge’s current demand, receives its measured work and retained progress, and preserves the exact plan asset, generation and job binding. The bridge borrows the same raster Arc and delivers a paged URI to the scene JSON cursor through 64-byte text spans. PNG and URI stages own separate bounded byte batches and stop at backing reservations. Intermediate PNG pages, URI pages, and the original source retain their existing funded retirement path.

The three Draw integration files passed Rust syntax parsing in 20261212T120053241Z-55354-o1i7rn. The Node Buffer oracle in 20261212T115401420Z-49649-1d9y84 verified five canonical Base64 cases and output spans crossing retained page boundaries. The test corpus includes partial work and physical grants, cached source triples, retained source identity, refusal, cancellation, and paged output decoding with the third-party PNG decoder. These Rust tests still require a native run. Maximum-grant progress and production throughput remain unmeasured.

The most recent actual signed run produced the release descriptor and stopped at source admission while the mounted Draw modules were missing. That cut predates the restored modules and paged integration. At 12:00 UTC, the host had 3,059 MB available, zero eligible headroom, memory pressure warning and 15,857 MB swap in use. The prior scoped mounted check required 1,664 MB eligible headroom and expired before compiling. The next native run must verify the live mounted crate and then stage a fresh exact signed source cut.

### Integration checks and remaining limit

The final integration, encoder, and test files passed a ten-file Rust syntax check in 20261212T120850433Z-62160-b130ku. A separate Canvas PNG decoder loaded the exact encoded oracle from the mounted test source and matched the red RGBA sample from its resolved shared fixture in 20261212T120458389Z-59089-uz10av. The follow-up accounting change records a PNG source byte already read if output append refuses and separates URI backing allocation from prior byte writes in the same effect.

The mounted scene JSON final output still uses a full contiguous String. The existing bounded borrowed JSON sink and paged scene transport can remove the producer requirement. The WGPU receiver also requires a full String, and its typed paint, gesture and gumball decoding must consume paged input without materializing a large string scalar. The receiver path is recorded in PAGED-SCENE-WIRE-AUDIT.md. The candidate output owner under generated staging is separate from the live raster-URI integration.

The final syntax check after the URI accounting edit passed in 20261212T121250308Z-65320-mig47k. The fresh scoped native request is 20261212T120941460Z-62459-0cfuef. It regenerated the declared mutation-schema document index and selected a warm build lane. Its last observed state is the capacity guard waiting for host recovery. Native typechecking and the two signed journeys are still pending.

Draw now batches multiple short encoder and retirement effects within a job step. It reacquires the remaining physical grant for each action and stops at cancellation, fuel or deadline, denial, or zero progress. The updated ten-file syntax check passed in 20261212T121703560Z-68888-6qygq0. The independent oracles still validate the fixture and wire rules. The production throughput and the actual job item ceiling have not been measured. At 12:17 UTC the host still had zero eligible headroom and the scoped Cargo check was waiting for host recovery.

## Same-page encoding spans

The shared retained list now appends a funded byte span within one reserved leaf. Each append validates leaf bounds and capacity before it copies, performs one path traversal and one length update, and records the actual copied byte count and CPU work. It retains the one-item-per-byte contract. The browser React and WGPU paths start from the same renderer Source stock and the guest coarse step can run up to 256 bounded microsteps against the remaining grant. The browser actors do not impose a one-item cap. The separate native WGPU grant remains under review.

The PNG owner borrows contiguous raster bytes and batches the checksum and append within the current scanline, stored DEFLATE block, source page and output page. The Base64 owner writes up to 64 output bytes per effect, with a single span for up to 16 complete groups on the same pair of source and output pages. Short grants, padding and page seams use the smaller funded group transition. Both paths preserve source and retirement custody. Rust tests now assert the actual 32-byte PNG span receipt and the 64-byte URI receipt, in addition to independent decoder and wire equality tests.

The affected 11 Rust files parsed in 20261212T122646786Z-76758-tg3p4c. In 20261212T122419973Z-74997-2mk2hs, Node zlib validated a neutral scanline/deflate model with 8,192 RGBA bytes, 258 input spans, two output page seams and three stored blocks. In 20261212T122646785Z-76759-xlk69p, Node Buffer validated five Base64 vectors over four body widths, including source and output page crossings. These independent tests validate the fixtures and layout rules. The production Rust tests and performance remain unverified. Scoped Cargo session 98221 is live and waiting on host recovery.

PNG encoding now shares the existing lookup-table CRC used for PNG decoding. The independent Node zlib check matched three input vectors in 20261212T123333889Z-82322-2p8ast. This establishes the checksum formula without measuring encoder throughput.

The native WGPU launcher declares 33,554,432 retained items, 512 MiB copy, 256 MiB capacity, 512 MiB release, depth 256 and 67,108,864 fuel, with part reserved for retirement. Its scheduler forwards the actor's current Kernel-issued loan without a fixed one-item cap. These are launcher ceilings. The activation and prior work can reduce the grant received by an actual Draw job. The inspected launch declaration is recorded in 20261212T123011584Z-79546-or2jr5.
