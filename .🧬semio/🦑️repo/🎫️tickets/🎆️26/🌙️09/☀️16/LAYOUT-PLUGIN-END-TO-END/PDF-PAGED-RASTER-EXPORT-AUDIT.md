# PDF Paged Raster Export Audit

SVG production owns each encoded source through `PagedRasterLease` and `PagedRasterUriWork`. PDF production reads `PagedRaster.samples` directly. No definite Rust type mismatch against `Arc<PagedRaster>` was found in the SVG or PDF exporters.

PDF writer phase 33 fills up to `PAGE` bytes of its retained pending fragment with one `PagedList::get(pixel)` per output byte. The original turn currently admits the default depth-only demand, invokes `advance_step`, and reports CPU 1. It therefore neither accounts for each paged-list lookup path nor quotes and pays the retained fragment writes under the effect; the RGBA-to-RGB projection also repeats lookups for the same pixel.

A safe framework-first repair should borrow one bounded contiguous sample span at the current pixel, quote and pay its actual retained-path depth and lookup work once, constrain the channel projection to that span and the admitted destination capacity, then charge actual output bytes, metadata and CPU before publishing the advanced cursor. Partial channel offsets must survive grants and page boundaries; cancellation and errors must leave committed progress and source custody observable. The owner should never flatten the image or allocate a per-pixel buffer.

Regression coverage should include RGB and alpha streams crossing both source sample leaves and output pages, comparison with an independent PDF renderer, one-unit-short work/copy/depth grants with unchanged cursor and destination, partial channel continuation, cancellation, and source retirement. This was a read-only audit; production files were not edited while the signed capture runs.

The initial span optimization was rolled back after audit because one-unit Work turns could not make progress. The neutral cross-leaf RGB/alpha fixture and standalone wire test remain; no native test was run.

## Package and Remaining Work Boundary

The owning package is `semio-s-artifact-draw-drawing-write` in the drawing Cargo workspace. From the repository root, managed checks are `SEMIO_LANGUAGE=en repo tools exec cargo -- check --locked --manifest-path '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml' -p semio-s-artifact-draw-drawing-write` and `SEMIO_LANGUAGE=en repo tools exec cargo -- test --locked --manifest-path '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml' -p semio-s-artifact-draw-drawing-write pdf_paged_image_spans_preserve_wire`. Neither was run under the active release.

A strict one-unit Work turn cannot advance the current source path: `PagedList::contiguous_at` traverses its path atomically and the exact lookup quote exceeds one unit. Honest support requires a resumable funded shared source-path cursor or another framework primitive with equivalent actual-work accounting; carrying an advance payment before executing the lookup would misstate performed work. The focused test covers copy denial and wire content, but not one-unit Work resumption or native execution, so the patch is not verified for strict one-unit original grants.

## Framework Source Cursor Design

Provide a `PagedList` source cursor that captures original owner identity, index and immutable logical length and executes a single bounded path event per original effect. Each event checks cancellation and the same retained custody, quotes its state writes and depth, performs only the next actual root/branch/leaf lookup under its exact Work budget, then yields a borrowed contiguous leaf span with its end index. The consumer projects a bounded prefix under separate copy/CPU credit and releases the loan before advancing. Denied grants preserve both cursor and output; errors return prior receipts. Closing must fund any retained path owner and release it before the source may retire.

A safe cursor cannot retain references into a list owned by its own consumer without a self-reference. The framework API must either accept a separately retained source loan whose lifetime covers the cursor, or introduce a first-party pinned owner/projection that safely keeps the original list immobile. Re-traversing the root on every one-unit turn still requires accounting for the whole repeated path, and storing only an index does not solve that. PDF and WGPU should both consume the same borrowed leaf-span interface once source custody is proven.

Test the shared primitive against an independent flat-list oracle over leaf and branch boundaries: one-unit Work turns, one-short copy/depth, source replacement and cancellation at every path state, exact receipts, no allocation on denial, complete retirement, and no borrowed span surviving a turn. Then test PDF RGB/alpha channel offsets across source leaves and output pages, including one-unit Work and copy grants, against PDFium; test WGPU UTF-8/JSON spans across the same boundaries and malformed source.

## Actual PagedList Custody Constraint

`PagedList` stores its radix nodes as nested owned `Vec<Page<T>>` values. A truly one-node cursor needs to keep the current borrowed child slice across effects. PDF currently stores the plan containing the list inside the same movable writer that would store such a cursor; WGPU similarly owns its lane source. Safe Rust cannot construct that self-reference, and index-only state must traverse from the root again. The existing `PersistentListRead` is for a different `PersistentList` retained-reference owner and does not apply to paged samples.

An independently borrowed external source can support a safe `PagedListPathCursor<a, T>` containing only references into an immutably borrowed `&a PagedList<T>` and its current path; each paid turn selects exactly one branch and leaves the borrow alive. Consumers would need a stable, separately owned source loan whose lifetime encloses this cursor, with a two-owner driver or a safe first-party pinned owner/projection abstraction. The latter requires a real safe borrowing protocol and must not hide unsafe raw pointers, a transmute, source substitution, or extra traversal. Until that architecture is designed for both consumer lifecycles, no child cursor is linked or staged as a purported solution.
