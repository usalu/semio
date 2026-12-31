# PDF and EPS effect bounds on corrected arcs

An eccentric arc extends past the bounds calculated from its authored radii. A valid crop could therefore produce a blank export, and vector mask overlap checks could miss a shared region. The PDF and EPS writers now share an incremental path cursor that uses transformed arc extrema. The cursor is reset for each independent path. PDF calculates raster bounds one segment per turn, removing a synchronous whole-path scan from the TypeScript implementation.

Both PDF writers also include descendant effect spreads when measuring each member of a filtered scope. A nested shadow now survives when the export contains the shadow but omits the source path. EPS already includes descendant spreads.

PDF.js showed the blank corrected-arc crop in run 20261230T165915241Z-93402-ujn30y and the missing nested shadow in run 20261230T170202775Z-71775-g0dqc5. The PDF and shared geometry selection passed 18 tests and 786,054 assertions in 20261230T170329570Z-11528-gihkv3, including comparisons with independent Sharp output and a rotated affine bound check. The pre-existing PDFium oracle was excluded after its machine-capacity timeout in 20261230T165556031Z-14892-vo7sys.

EPS passed 26 tests and 515 assertions in 20261230T170136200Z-59196-610h1g, including independent raster and Sharp mask comparisons. Rust PDF geometry and effect tests are queued in 20261230T170132292Z-56981-e9i531. The Rust EPS fixture receipt 20261230T165820230Z-69911-al0b72 was cancelled by the scheduler after 300 seconds with no native result.

The production producers continue to wait for host recovery. Staging and browser acceptance remain downstream of those producer receipts. The Pages directory still contains the preview.
