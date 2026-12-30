# Packed 3D orbit witness

The existing Chromium packed journey now checks Grid3D and WFC3D after their solved projection is visible. The actual `World3dHost` surface exposes `data-surface-id` and `data-viewport-camera-json`; `WorldOrbitGated` accepts a right-pointer gesture. The witness requires a visible, nonuniform canvas screenshot, performs a right-button drag, then requires both the viewport camera and the painted canvas image to change. This supplements the solved-state/geometry witness; pixel variation alone is not a semantic oracle. The receipt pin is supplied through `WFC_PACKED_RECEIPT_SHA256` as in the packed journey.

The language-neutral RGBA fixture and schema passed Bun/Ajv; independent SQLite agreed on all three cases. No browser or compiler ran. The real gesture, camera update, screenshot rendering and selector have not yet been confirmed against a packed candidate; rendering/backend timing or unsupported WebGL can cause a coverage failure and needs diagnosis. The time-travel journey uses Chromium only. WebKit, Firefox, mobile touch orbit and accessibility remain separate evidence.

Run against the next immutable candidate using the pinned full-journey command in [wfc-pinned-qa-priority.md](wfc-pinned-qa-priority.md). A successful model/status projection with a failed painted-orbit witness does not count as interactive visible preview evidence.
