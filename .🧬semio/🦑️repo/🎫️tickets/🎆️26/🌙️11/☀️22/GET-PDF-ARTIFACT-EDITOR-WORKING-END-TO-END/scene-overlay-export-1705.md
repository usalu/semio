# Scene Overlay Export Recovery

The preview's missing `sceneOverlayLaneWire` export exists in `🎬️scene/🚚️lane-contract/🟦️.ts`, but the `🎬️scene/🛤️lanes/🟦️.ts` intermediary omits its reexport while the framework package barrel and existing `world3d-scene-lanes` test import it. The canonical wire uses the UTF-8 byte length and has shared Rust/TypeScript fixture cases.

A single edit to reexport the existing implementation was restored to its former bytes before the existing test ran. The test consequently failed at import (run `20261213T170353604Z-27761-h18791`); there was no post-repair preview readiness result. `scene-overlay-export-1705.patch` preserves the proposed one-line repair. The read-only replica conflict list contains an older December 11 conflict for this file, not a record of today's edit, so the cause of the restoration is unconfirmed. No repeated edit or replica mutation was attempted.
