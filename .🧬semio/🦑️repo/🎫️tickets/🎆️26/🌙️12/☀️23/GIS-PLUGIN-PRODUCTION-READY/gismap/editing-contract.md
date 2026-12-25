# 🤝️ gismap editing contract (Rust editor, React host, WGPU host)

All parts implement exactly these names. Change this file first if a name has to change, and report it.

## Utilities (toolbar tools of the map window)

`select` (initial), `drawPoint`, `drawLine`, `drawPolygon`, `editVertices`, `measure`. Registered like the gisterrain utilities (`UtilityDefinition`, `window_kind_utilities`, `initial_utility_id`), English and German names, `allows_actions_while_active`, cursor `crosshair` except `select`.

## Scene

`TiledMapScene.map_descriptor_json` gets one more top-level member next to `overlays` and `policy` (the scene contract itself does not change):

```json
"editing": { "tool": "select", "snap": true }
```

A missing member means `{"tool":"select","snap":true}`. Every host and the Rust surface parser ignore unknown members.

Overlay features (`overlays.positions|routes|regions[]`) are `{id, coordinates:[[lon,lat],…], label?, style?, icon?, link?, width?, color?, opacity?}`. `color` is `#rrggbb`, `width` is screen px (> 0), `opacity` is 0..1. A region ring is open (first vertex not repeated). The document keys are `color`, `stroke_width`, `opacity`.

## Commands (host `dispatch(name, args)`; args camelCase)

| Command | Args | Effect |
|---|---|---|
| `drawFeature` | `collection`, `coordinates` (JSON text `[[lon,lat],…]`; positions exactly 1, routes ≥ 2, regions ≥ 3 distinct), `label` (may be empty) | one create mutation = one undo step |
| `editVertex` | `collection` (`routes`\|`regions`), `featureId`, `operation` (`move`\|`insert`\|`delete`), `index` (0-based in `points` / outer `ring` as listed in the overlay), `lon`, `lat` (ignored for delete) | one undo step; other vertices, altitude ordinates and holes are preserved; delete below the minimum is refused |
| `setFeatureStyle` | `collection`, `featureId`, `key` (`color`\|`width`\|`opacity`), `value` (text; empty removes) | one undo step; invalid values refused |
| `duplicateSelection` | none | copies every selected feature with fresh ids, offset slightly, one undo step |
| `goTo` | `query` (a feature label or id, or `lat, lon`) | moves the camera only |
| `fitSelection` | none | camera fits the selected features (all when none) |
| `moveLayer` | `layerId` (`positions`\|`routes`\|`regions`), `direction` (`up`\|`down`) | moves the overlay layer past the nearest visible layer holding features; stored in the window config (`layerOrder`, bottom to top, empty = declared), viewer too. The descriptor's `policy.overlays` carries the order and `reorderLayers: true` offers the legend buttons |

## Host behaviour (React and WGPU)

- Draw tools: click adds a vertex with a live preview line to the pointer; double click or Enter finishes; clicking the first vertex closes a polygon; Backspace removes the last vertex; Escape cancels. `drawPoint` commits on one click. Keyboard without pointer: Space places a vertex at the map centre (crosshair shown while the canvas has keyboard focus).
- `editVertices`: handles on every vertex and a smaller handle at every segment midpoint of the selected routes/regions. Drag a vertex = `move`, drag or activate a midpoint = `insert`, Delete/Backspace on a focused vertex = `delete`, arrow keys on a focused vertex nudge by 1 px (Shift 10 px). Preview while dragging, one command on release, Escape cancels. Handles are focusable with a localized name. With nothing editable selected a click selects as in `select`.
- `measure`: click a path; show running length, and area from 3 points; nothing is written to the document. Escape clears.
- Snapping (`editing.snap`): a placed or dragged vertex within 10 px of an existing overlay vertex takes its exact lon/lat; holding Alt disables it; the snap target is marked.
- Length: haversine, radius 6 371 008.8 m. Area: Chamberlain-Duquette, radius 6 378 137 m (same as `✏️editor/📐️geometry`).
- Always visible: scale bar, pointer coordinate readout (`lat, lon` with 5 decimals), legend of visible overlay layers.

## Language-neutral fixtures

One JSON fixture per feature, used by the Rust and the TypeScript test where both sides implement it, checked against a third-party library already present in `node_modules` (for example `d3-geo`, `@turf/*` if installed).

## Touch and pen (React done, native WGPU open)

- Double tap finishes within 24 px (mouse 5 px); tapping the first vertex closes a polygon within 22 px (mouse 10 px); a vertex drag starts at 6 px (mouse 3 px).
- A button bar offers Finish, Remove last vertex, Cancel and Delete vertex; Finish is disabled below the minimum vertex count, Delete at it.
- Handle targets are 44 px after a touch or pen press; a second finger cancels a vertex drag; a long press that opens a menu is not also a tap.
