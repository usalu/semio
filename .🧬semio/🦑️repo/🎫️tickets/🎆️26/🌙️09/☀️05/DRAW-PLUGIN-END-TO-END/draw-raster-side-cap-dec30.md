# PDF and EPS thin effect rasters

The output pixel-area budget alone could produce a 20,000-pixel-wide raster for a 10,000-unit drawing at 2×, wider than the render child's 16,384-pixel maximum. Run 20261230T171356609Z-8859-7m7og8 reproduces the oversized result.

PDF and EPS now apply the actual raster dimension and area limits to both the output and its symmetric compositor input halo. The existing directional export bounds remain responsible for output placement. The SDK TypeScript façades expose the editing module's constants so these limits have one source of truth. Fractional scale fitting reserves the compositor and coordinate rounding pixels before calculating the output resolution.

The PDF.js case renders an intentionally thin, blurred 10,000-unit drawing above its original 1× sample density while satisfying the actual image limit. The complete PDF and shared geometry selection passed 24 cases and 1,421,340 assertions in 20261230T171818861Z-30354-yqmddy. The combined SVG and EPS TypeScript suites passed 42 cases in 20261230T171757896Z-20500-vs0dwm, including the thin EPS and inactive SVG matte cases. The native regressions have no verified result.

Six superseded ticket-generated previews were cleared. Free disk was above the 26,843,545,600-byte soft threshold in the latest sample, but the memory warden remained at the swap ceiling. The pinned release producers remained live and waiting at 17:18 UTC. The supported fleet routes cannot currently collect and adopt both canonical Draw producer artifact sets, and Pages remains the preview.
