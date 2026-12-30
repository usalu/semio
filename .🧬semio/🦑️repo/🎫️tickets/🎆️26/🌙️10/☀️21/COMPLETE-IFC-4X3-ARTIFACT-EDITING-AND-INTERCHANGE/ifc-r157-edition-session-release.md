# R157 keeps early-edition worker requests in their own session generation

Closing or canceling an operation settles the pending request for the captured Worker. Late progress and results cannot close or complete a newer Worker. A competing low-level request cannot overwrite the active message handlers. After canceling an uncertain dispatched edit, the operator rebuilds the replacement Worker from acknowledged history.

The prior real owner failed a deterministic cancel-A/start-B test when A closed B (`20261228T191232154Z-25857-aijak9`). The isolated exact shadow passed 5 tests and 13 assertions covering that race, stale progress, explicit close and resume after uncertain cancellation (`20261228T191600115Z-87708-qr3x6z`). Whole-operation property query serialization remains a separate integration gate.

Chromium used the pinned loopback Worker harness (`20261228T192947383Z-70117-ilvwwj`) and passed 3 cases and 28 assertions. It checked byte-exact IFC4 and IFC2X3 name/title history, cancellation and recovery of spatial lookup and STEP export, and malformed UTF-8 refusal. In the authenticated product UI (`20261228T192800837Z-65692-bqboe2`), both editions accepted a project Name change, Undo and Redo. Their actual exports matched the original STEP files apart from the addressed edit (`20261228T192900390Z-68169-95vw4a`). Independent WebIFC matched all 56 IFC4 and 2,049 IFC2X3 records with that one changed argument (`20261228T192932920Z-69531-ij8nf3`).

Two independent bundle builds authenticated in `20261228T192755719Z-65341-5006dc`. Guarded ordinary owner application `20261228T193050637Z-72559-f7v4x9` installed the exact session postimage. Strict ordinary TypeScript `20261228T193058271Z-72852-kt1t74` passed, and the ordinary bundle matched the accepted build (`20261228T193103851Z-73004-wu2dq5`). Pages staging and independent verification (`20261228T193110146Z-73218-2qr6dn`, `20261228T193114219Z-73404-5p3jlf`) matched eight assets totaling 6,385,824 bytes and manifest `42f943489890cf51060b423d5e78f9ce85c807a81b27f6c002e073459bd9d7d3`. The user retains commit and push.

The full standalone regression against the exact packaged Worker passed 107 tests and 481 assertions across 14 files (`20261228T193207360Z-75438-82xv7f`).

The same staged manifest passed German Chromium editing and Undo at a 390 by 844 viewport (`20261228T193901440Z-89638-0ujcb8`). The canvas was 366 px wide, the document width stayed at 390 px, exact GlobalId search selected the sample wall, and undo restored Demo Wall. The temporary viewport override was cleared.
