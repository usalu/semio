# Signed Terrain Browser Contract, 2026-12-10

Read-only comparison against retained source cut `7acf563dff88` and the current `verify-s-shell-terrain.mjs`; no server or compiler was started.

The active supervisor launches a private Hub with the retained cut, passes its signed private link to the s React prototype, and runs `shell-first` (Map-only then full Studio), `shell` (Studio with exchange) and `shell-index` (Space Index). The browser wrapper grants a 7,200,000 ms first-open timeout only for `shell-first` and `shell-map`; other stages use the harness's normal limits.

The retained cut declares Home's `s-home-create-space`, the Space Index's `s-space-create-artifact`, the Create Artifact dialog with `Name` and `Kind`, and an `openArtifact` row action. GIS descriptors use `GIS Terrain` and `2D Map`; the Terrain demo asset contains `Institut de Botanique`, and the cut declares the `clearOverlays` action and the renderer emits `terrain-feature-list`. These match the corresponding harness expectations. This is static contract evidence, not proof that the signed route mounts or persists successfully.

A conditional harness risk remains: Home and Space Index use windowed table rows, while the harness waits directly for named rows without scrolling the table. The baseline's two-human session helper pages windowed tables when locating rows. A crowded existing Home or Space Index could put a required row outside the mounted window; whether this occurs for the private Hub's actual rows is not established. No harness change was made without an observed failing state or a targeted fixture establishing the active route's row placement.
