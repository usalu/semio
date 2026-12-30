# Sourcing preview accessibility and interaction audit — 28 December

## 1. Photo planes cannot be picked to look through their cameras

The shared editor/viewer preview promises that picking a photo uses its camera. `🧬️schema/🧾️domain/📷️photos/🦀️.rs:33–47` emits each valid-camera photo reference with `locked: true`. `♾️infinite/🌍️world/🎨️r3f/🧷️r3f-foundation/🟦️.ts:131–135` defines locked references as not selectable; the reference layer disables their raycast and its pointer callback (`🖼️reference/🟦️.tsx:321–329`). Even a direct handler call sends an empty interaction selection when locked (`📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts:184–190`). This is a source-demonstrable contradiction, not a mounted browser observation. The viewer preview unit test `👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs:26–52` injects the selected photo ID directly and proves camera switching only after selection; it cannot detect the blocked physical pick. Separate selection from relocation authority, preserve immovability, and test actual pointer selection and keyboard-accessible photo choice in both locales with independent selected-camera observation.

## 2. Photo load failure can silently retain a previous texture

`♾️infinite/🌍️world/🎨️r3f/🖼️reference/🟦️.tsx:259–290` stores the loaded texture in local state, starts a new load when the URL changes, and silently catches rejection without clearing the previous state. If the same reference ID changes URL and the new load fails, the old image remains rendered under the new reference; if the initial load fails, the layer returns null at lines 307–309. `World3dHost/🟦️.tsx:785–800` provides no loading or failure feedback at that boundary. The earlier preview audit described localized media status, but the inspected current route no longer exposes it. Add owner-scoped loading/error status and retry with localized accessible announcement; ensure a changed source cannot display old pixels as the new photo, dispose old and late textures exactly once, and test failure, retry and source replacement without requiring GPU fallback.

## 3. Photo plane pose is discarded

Sourcing's photo reference emits quaternion `rotation` at `📷️photos/🦀️.rs:39–44`. Current `WorldReferenceRecord` omits rotation, and `World3dHost/🟦️.tsx:785–795` forwards only ID, source, origin, width, lock and opacity to the R3F reference layer. Its `applyWorldReferencePose` uses `orientation` and defaults to identity. Consequently the emitted plane orientation is lost at that projection. Add the exact quaternion mapping, verify coordinate convention and nonidentity pose against the existing scene placement oracle; keep camera selection independent. This is source-derived and not a rendered screenshot verdict.

No Chromium, native build or product edit was made. Recheck shared source before repair.
