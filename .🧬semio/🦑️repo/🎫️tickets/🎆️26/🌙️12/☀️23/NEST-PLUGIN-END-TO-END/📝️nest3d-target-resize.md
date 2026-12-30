# 3D target resize

The layout selects a primitive container and exposes its upper-corner translation gizmo as a size handle. Box axes change width, depth and height; cylinder horizontal axes change diameter and the vertical axis changes height. Gestures retain the original shape, stream a provisional ChangeContainer, reject invalid sizes, commit one mutation, and abort without a document change. The inspector explains the handle in English and German.

The resident solver overlays the latest held target shapes on its committed head, rebinds as the gesture changes, and removes the overlay on cancellation. It retains unrelated concurrent container fields and existing placement holds.

Shared vectors cover box and cylinder sizing and a Three.js bounds oracle independently checks them. The reference vectors passed in the existing Node runtime. Rust regression tests cover geometry, commit/cancel and solver rebinding. The focused repo test was queued for host capacity; blocker g1-m01-101 records the limitation.

The active gesture also aborts if the committed target is deleted, its geometry changes concurrently, or the selected shape cannot be resized. The former full-container mutation left the interval between command dispatch and mutation application outside the gesture guard; the conditional mutation below closes it.

## Conditional shape mutation

The resize gesture now publishes `resize-container`, carrying the grabbed shape and the proposed shape. The mutation checks the grabbed shape against the application-time document, validates the replacement and changes only the shape; unrelated concurrent fields and placements remain untouched. Its inverse swaps the expected and replacement shapes and refuses to overwrite a later geometry edit. The live solver overlays a held shape only while the committed target still matches its expected shape.

The shared concurrency fixture is checked independently with `fast-json-patch` test and replace operations, including the conflict and inverse; that oracle passed. Ajv accepted the new aggregate JSON Schema payload. Rust tests cover current-field preservation, geometry conflict, deletion, inverse and solver overlay, but the focused `repo test-file` run remains queued for native capacity (blocker g1-m01-102), so Rust compilation and execution remain unverified.
