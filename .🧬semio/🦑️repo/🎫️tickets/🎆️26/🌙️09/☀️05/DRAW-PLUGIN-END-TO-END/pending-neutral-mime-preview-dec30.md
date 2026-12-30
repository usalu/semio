# Neutral-MIME pending image preview

The host starts an image stand-in for a selected `.png` or `.jpg` by extension even when File.type is empty or application/octet-stream. The pending-picture decoder previously rejected those PNG/JPEG files before reading their valid dimensions, so the transfer could proceed with no decoded bitmap. It now identifies PNG/JPEG by bounded signatures for those neutral types, validates the normal encoded header, and supplies a correctly typed Blob to the existing bounded bitmap decoder. Other non-image types and truncated headers remain refused; generic WebP follows its existing route.

The neutral fixture and schema cover both formats and both MIME values. A Vitest mounted slot plus sharp-generated image cases passed 8/8 in 20261230T035421425Z-45961-hympjv, including malformed refusal and generic WebP. The original implementation failed the four decode cases in 20261230T035227076Z-96721-owxfas. That exploratory broader run also exposed unrelated stale WebP test canvas mocks missing `save`; the final focused suite does not claim those cases pass.

Scope: this is a shared renderer import-preview correction. The actual pending bitmap consumer located by source review is Paint2dHost; a Draw Canvas2d stand-in consumer or a real browser run was not established.
