# Original-first print export for ordinary image frames

Ordinary linked images with an inline proxy always paint that proxy today. The live `requires_original_image` predicate and retained `qualify_picker_link` both require an absent proxy. An operation with both sources therefore emits the same picture whether the committed Original is available or missing. That is a source-selection policy. Existing cards and package assets already report an Original read that actually fails and falls back.

## Smallest implementation boundary

- In the Layout export image owner, make `required_original_image` prefer a Store-qualified Original for an ordinary PDF, SVG or PNG frame whose link has both sources. Require a ready ordinary link, a nonempty bounded link ID and a canonical qualified address under the current Store snapshot. Preserve the existing no-preview path and the preview-only path. Keep explicit inline draw-item proxies under their authored owner.
- On the retained caller side, change the picker qualification in `📤️export-tool-job/🧵️retained/🔗️asset.rs` and `OriginalImage::begin` in `🖼️original-image.rs` together. The public-looking core eligibility result alone cannot change selection. The retained picker currently rejects the same preview presence independently.
- For a genuinely missing Original where a preview exists, mark the active ordinary image item as continuing with its preview, record the existing localized `layout.export.original-unavailable` loss, and let the existing release-first branch close the read and its paid pages. Guard subsequent `required_original_image` calls with the per-item decision so the render cannot request the same declined Original again. Reset this state in `FidelityState::next_item`. Leave the stored link and snapshot intact.
- A successful read already has format-specific custody. SVG takes the complete bounded paged byte donor and streams a self-contained data URI using `PagedSvgImage`. PDF and PNG take the same donor through `PagedImageDecodeJob`, reduce samples only to the existing placement/output budget, and retire replaced raster storage. PDF currently retains up to 300 dpi at placement and PNG uses the requested output scale. SVG can retain the complete source. No new decoder or rendering branch is needed for formats the existing path supports.
- Treat a missing eligible Original with no preview as an export refusal as it is today. Do not equate malformed identities, declined credentials, wrong receipts or cancellation with a missing Original. The shared session currently converts the host's structured `Missing` receipt into a generic invariant failure in `📖️original-session.rs::accepted`. The safest implementation exposes a narrow typed missing result at that boundary and recognizes it from Layout; error-text matching or reusing the card catch-all would erase the distinction. Unsupported Originals or decoding ceilings warrant their own outcome if a later policy elects to allow those fallbacks.

## Identity, bounds and cancellation

The current picker lends the exact captured Store link from `ParentSource` under the operation and extracts its canonical BLAKE3 address. `DocumentOriginalPagedRead` validates the operation-bound authority and requires the Open receipt to echo the expected address. Each received page must match the admitted owner, offset and extent. The bounded reader moves its pages only after the complete remote close or reconciliation proof. At the time of this policy audit, guest page receipts bound the address without rehashing the assembled bytes. That export-local check was implemented separately. [Retained Original integrity](retained-image-original-integrity.md). The local browser Store hashes the imported Original while saving it, opens its content-addressed Original by the supplied address, and reads held chunk references. Guest re-verification, if required by the trust boundary, can reuse the existing bounded package asset inspection pattern ahead of any render admission or embed.

The existing read bounds cap the source at 64 MiB with retained copy, depth and work quotes per turn. PDF and PNG keep the existing decoded image and aggregate pixel limits. Read admission, advancement and transfer already recheck cancellation and work budgets. Preserve those gates, allow missing fallback only on a live operation, and retire the read/collector via the same releasing owner instead of discarding it on the transition. A cancel after PDF/SVG/PNG output begins still follows the export queue's existing completion and close path.

## Independent quality fixture

`original-first-image-fixture.json` specifies a synthetic 240 × 120 px striped Original, a 24 × 12 px preview derived from it, and a 48 × 24 pt placement rendered at 300 dpi. An Original-backed PDF embeds 200 × 100 samples at that placement, and an Original-backed SVG preserves the 240 × 120 intrinsic size. Both produce the same physical output dimensions as the proxy versions. The target mounted test should additionally assert that an available Original is read once with no availability warning, a missing Original with a preview yields one warning and a valid proxy output, and a cancelled or digest-refused operation yields no download.

The independent witness renders each reference artifact with Poppler or Sharp, verifies the SVG embedded image's observed size through XML parsing and Sharp, and measures feature contrast. It uses reference format bytes and does not stand in for a live Layout export run.

| Format | Original source size | Original contrast | Preview source size | Preview contrast |
| --- | --- | ---: | --- | ---: |
| PDF | 200 × 100 px | 243 | 24 × 12 px | 32 |
| SVG | 240 × 120 px | 255 | 24 × 12 px | 25 |
| PNG | 240 × 120 px input | 255 | 24 × 12 px input | 25 |

The witness passed in `20261227T084007702Z-57195-w0exkg`. Run it from the repository root with `TICKET` set to this ticket directory.

```sh
repo tools exec --light node -- "$TICKET/original-first-image-oracle.mjs"
```

This audit made no live or frozen production change. Making the print paths Original-first is a coordinated source policy and lifecycle change, rather than a single predicate correction.
