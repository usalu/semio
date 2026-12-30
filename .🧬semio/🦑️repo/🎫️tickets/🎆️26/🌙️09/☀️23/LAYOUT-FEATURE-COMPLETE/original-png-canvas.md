# Original-only PNG canvas cards

Place Image stores an image card, whose registry job normally opens actual asset bytes. A ready Original creates a selector, but without a proxy the old job refuses to open and the card serializer only tagged encoded image nodes. Its placeholder never requested the Original. The renderer's flat image record already accepted a selector without a URL, but it bypassed the card image transform, clipping, normalized source window and styling.

The live image extension now offers one metadata-only projection for a qualified PNG using the same exact `Plan` as the decoded job. It uses trusted upright dimensions and returns placement, clip, flips, normalized original window, opacity, grayscale and effective placed PPI. `print_issue` uses the same localized 150-PPI policy as the existing image job. Neither operation opens a decoder, creates a proxy, or changes the existing asset input contract.

The Canvas2D host accepts the resulting source-less scene node and paints the decoded image through the normal scene transformations, clipping and source crop. It requests the bounded Original, checks actual PNG media type and verifies the decoded upright dimensions before painting. Existing URL-backed card previews still use the ordinary preview and Original upgrade path. Place Image records encoded PNG dimensions from IHDR. The browser checks the decoded upright extent against those dimensions before applying the crop, so an eXIf quarter turn that swaps the sides is refused by this preview route. The JPEG picker likewise keeps encoded SOF dimensions, and this PNG-specific route does not resolve JPEG Originals.

Scene integration restricts the route to a ready image card linked to a local qualified Original, with a PNG path, valid dimensions and no image proxy. Non-PNG cards and cards with a proxy retain their existing handling. No WGPU or general Card trait changes were needed.

## Verification

- Three actual Canvas2D paint tests passed. Sharp confirms the cropped pixels, and the source-less test checks scene transformation, clip order, tint and opacity. Run `20261227T135726900Z-46292-70u52v`.
- Four live Canvas2D loader tests passed, including concurrency, type and upright-extent refusal with no URL, successful source-less painting, and release. Run `20261227T140044491Z-64045-zf0yh9`.
- The isolated native test compiled the current image Plan and Card host serializer against the actual Card contract. It verified pixel-free JSON geometry, selector, grayscale, opacity, caps and bilingual PPI behavior. Run `20261227T140117166Z-66766-q9ugmp`.
- The full interactive browser journey and bundled Layout rebuild are tracked by the release owner. This proof used live isolated tests.
