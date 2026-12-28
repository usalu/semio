# Block mesh format browser proof

The same neutral 2 by 1 triangle is encoded for the normal file chooser in GLB, self-contained glTF, OBJ, binary STL and ASCII PLY. All four new source fixtures independently decode in the existing Three.js loaders to the expected raw coordinates (20261227T161620170Z-12530-5fvg7p). The tests require exact positions, a single additional representation and instance, and no scene change on malformed input. PLY and STL expect the authored Z-up to glTF Y-up conversion.

The promoted inspector receipt 1ffd6554bbfe58fdc654de40ad60f4a6611ec942f120526cbd86e433a5f5447a passed real OBJ pick and rejection in both editors (20261227T161149595Z-99611-wgrp6b). Additional Chrome checks passed glTF and PLY in both editors. A normalized GLB can retain a valid in-JSON embedded buffer URI, so the independent verifier supports that as well as a BIN chunk.

Binary STL suffered actual data corruption in 3D. The rendered GLB has a correct structural header and calculated bounds derived from corrupt positions, including 1.4824198484420776 and subnormal values. Its float buffer includes exact EF BF BD UTF-8 replacement bytes. Chrome CDP showed the 134-byte binary STL reaching the real bounded read helper with readAs=text and being passed to TextDecoder (20261227T162450946Z-38706-astz8r). This establishes loss before the Rust STL codec. The first valid binary GLB import also did not create its representation. The correct host owner is under investigation.

Chrome async call-stack trace 20261227T162549423Z-42038-h6m0n4 identifies the actual caller as the input funnel interception of openImportSnapshot. It synthesizes its own JSON-only chooser and passes literal text to the bounded read. The guest already declares the correct readAs=dataUrl and bounded accept list. The source change removes only this intercepted route and unused import, restoring ordinary typed dispatch to the owning guest. The mounted command-funnel fixture pins the exact format-aware picker effect. Browser validation against a new canonical Vite candidate is pending.

Chrome A/B diagnostic (20261227T163117787Z-58449-qt0zqz) removed just that exact early return from the served local JS in the test browser. It then exercised the real program effect and the bounded base64 reader, recovered the exact STL geometry after the documented frame rotation in both editors, and refused the malformed samples without changing scene membership. Local Pages files were unchanged. This establishes the source repair at the normal picker entry point before the fresh release shell rebuild.

The canonical command-funnel suite also had an absent test input, window-ownership.json. Both the local revision and all four authenticated peers lacked it. Reauthored its missing neutral input matrix from the live mounted test and action ownership contract, covering focused, removed and replaced panes for local gestures, program tool selection and addressed commands. The canonical suite is being rerun with the picker regression included.

Chrome A/B diagnostic 20261227T163141664Z-59244-01o5zn also passed both binary GLB picks through the real editor, verified byte-for-byte preservation of each accepted source GLB and confirmed the distinct malformed sample was refused without changing scene membership. The browser receipt helper now explicitly distinguishes an instrumented result from release acceptance.

## Uninstrumented release verification, 28 December CET

The normal 3D and 5D file picker accepted each valid fixture and refused each malformed fixture without changing scene membership. The STL test compared the exact normalized triangle and the GLB test compared the accepted bytes exactly. The release page was served without code interception. All runs used receipt `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`.

| Format | Chrome run |
| --- | --- |
| STL | `20261228T010238895Z-58257-fqatrd` |
| GLB | `20261227T163519040Z-69692-4ajqx0` |
| glTF (self-contained) | `20261227T163531515Z-70051-lnu3vl` |
| PLY | `20261227T163542170Z-70442-33ha9p` |
| OBJ | `20261227T163553351Z-70891-n54wao` |

An initial STL attempt reached the 5D malformed-file check before the editor had reopened the saved document. The complete repeated run passed both editors. The checkout has been promoted to this receipt.

The mesh smoke now waits for the editor and any visible document-opening cover before each chooser invocation. Chrome repeated the valid-binary and malformed STL acceptance in both editors on the promoted checkout (`20261228T011606955Z-3731-nuyzk7`).
