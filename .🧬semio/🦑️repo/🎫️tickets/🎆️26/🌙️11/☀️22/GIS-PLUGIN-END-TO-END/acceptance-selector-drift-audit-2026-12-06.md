# Acceptance Selector Drift Audit on December 6

This was a read-only comparison of `verify-s-shell-terrain.mjs` and `📜️devices.mjs` against the live UI source. It covered about 60 selectors, routes, app IDs, attributes and labels.

- One item drifted: `devices.mjs` reads `data-map-renderer` from the map canvas, but `TiledMapHost/🟦️.tsx` emits only `data-map-renderer-failure`. The value is asserted only when `--expect-renderer` is set. `browser-acceptance.mjs` does not pass that flag, so the GIS2D stage is unaffected.
- The two literals the first pass could not find were confirmed manually. The `Delete Space?` dialog title is in `🌎️hub/🧩️compositions/🪐️space/🧩️component/🔣️.json:3874`. The `land` layer key is in `GIS_MAP_LAYER_KEYS` (`🗺️gismap/🗺️tiles/🌍️gis-policy/🦀️.rs:56`).
- All other routes, attributes, IDs and labels match the current source.
