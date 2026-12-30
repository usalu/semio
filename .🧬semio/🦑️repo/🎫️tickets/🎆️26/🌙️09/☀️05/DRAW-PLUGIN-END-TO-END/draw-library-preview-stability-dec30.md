# Stable persisted previews

Renaming a document caused the mounted library to reread its unchanged persisted thumbnail, revoke the displayed object URL and create a replacement. A real in-memory-store regression reproduced two URL creations for one unchanged preview. This creates unnecessary image replacement and decoding during ordinary metadata changes.

The library keeps the existing URL when both revision and thumbnail bytes match. Comparison and retained comparison bytes are limited by the existing thumbnail policy maximum; larger inputs follow the existing replacement path. A separate mounted test verifies changed bytes still replace the image even if a revision is the same. The neutral fixture supplies both images and SQLite independently checks equal and changed cases.

Validation: the full mounted library integration and adjacent suites passed 90/90 across seven files after the shared custody recovery receipt fix. The unchanged-preview test uses the real memory store; the changed-bytes edge uses a controlled library double. This is not a live-browser flicker measurement. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.
