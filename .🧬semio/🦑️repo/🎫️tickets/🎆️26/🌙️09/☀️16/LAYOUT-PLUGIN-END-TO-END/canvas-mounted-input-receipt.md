# Mounted Canvas2dHost Input Contract

The full existing mounted React input-contract target passed **33/33 tests** in 8.55 seconds with the ticket-local `canvas-mounted-input.vitest.config.mjs`, jsdom, one worker and the repo-managed light Vitest runner. Receipt: `20261210T200249152Z-6477-ck90ru`.

A focused first run passed 4/4 selected tests covering catalogue MIME and painted-world drop, preview-before-terminal ordering, initial framing, and modifier/cancel pointer wire; 29 cases were skipped. Receipt: `20261210T200227988Z-6074-t7gi0w`.

The normal `repo test-file --dry-run` failed before execution when its sealed implementation rejected an uncaptured `@tailwindcss/vite` import while loading an unrelated CAD Vitest config; the local config avoided that loader. The mounted fixture exercises real React Canvas2dHost and its installed session seam, not a complete Layout browser journey.
