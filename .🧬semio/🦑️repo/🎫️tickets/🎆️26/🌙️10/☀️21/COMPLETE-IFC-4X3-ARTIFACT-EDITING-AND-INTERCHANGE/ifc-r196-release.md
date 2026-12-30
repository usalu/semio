# Standalone IFC Pages R196

Staged and independently byte-verified on December 29 at 15:06 UTC. The checkout contains 8 static files and 6,481,610 bytes, inventory `a86c5072472e8bc655e051307e92a64af2c08eaadbab1c9211e673a18f6b5f06`. The user retains commit and push.

The viewport now offers all six fixed orthographic directions. Bottom, Back and Left have English and German labels. Changing the language retains the current view.

- Chromium showed the expected lower leg of the asymmetric L-shaped profile in Bottom view. The German locale retained that view and exposed Back and Left as Hinten and Links. The 1,383-byte native download matched the source, SHA-256 `225d0aad08b9a33c72d065eddb2af0759829d946bfb2609bc28e50b779b45da8`, receipt `20261229T150559430Z-79962-fv69pb`.
- Ordinary viewport tests passed 11 checks and 84 assertions against independent Three.js axis and anchor calculations `20261229T150454355Z-66611-fmi0qf`. The neutral baseline reproduced the three missing directions `20261229T150420217Z-60920-kb24bv`. Strict TypeScript `20261229T150454343Z-66612-3idmh8`.
- Ordinary build `20261229T150454337Z-66610-ilp11b`, independent build `20261229T150454368Z-66613-rfetp1`, authentication `20261229T150517870Z-71418-hjqwjw`, stage `20261229T150603883Z-81061-ohbww6`, installed checkout verification `20261229T150610903Z-82653-2far64`.
- [R195](ifc-r195-release.md) covers native logical edits and anchored zoom. [R194](ifc-r194-release.md) remains the most recent full managed acceptance with 89 checks and 837 assertions while the expanded R197 managed suite waits for capacity. The queued R196 run `20261229T151120904Z-29942-bh8w2k` was canceled before Chromium launch to run the superseding package. The native component site and authoritative shared IFC editing remain open.

- System WebKit 605.1.15 drew 37,333 opaque geometry pixels, edited the wall Name and completed the actual native download in `20261229T150711000Z-95699-szb5vp`. Its 953-byte IFC matched the application Blob and the earlier WebIFC-verified R189 export, SHA-256 `de2ef36a09883be961c06e0f1a5b281d57344c95d7bd45edd09ee0844318e614`.
