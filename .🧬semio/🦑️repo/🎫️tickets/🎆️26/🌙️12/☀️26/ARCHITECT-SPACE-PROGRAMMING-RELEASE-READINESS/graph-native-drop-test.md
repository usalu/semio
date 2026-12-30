# Mounted graph native-drop custody

The ticket-local neutral fixture mounts the actual `WasmGraphSurface` inside the actual `ShellScopeProvider` and creates drags with `catalogueTreeDragController`. It verifies same-shell native fallback inserts once, foreign-shell drags are refused both with and without MIME content, pointer-owned drags are refused, and a direct catalogue MIME payload with no active source inserts once. Both dragover and drop default prevention are checked; Ajv independently validates the dispatched action, insertion kind and coordinates.

The five focused Vitest/jsdom cases passed in `20261228T124939068Z-32647-prqqhl`. The GPU canvas and graph session loader are mocked, so this is a mounted DOM/controller custody check, not a browser or graphics integration run. No production source changed in this task.
