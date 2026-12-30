# 🗺️ Worker D: the React map view

## What works now (TypeScript only; not yet in a built site)

| Item | How it is reached |
|---|---|
| typed coordinates ("46.95, 7.44", "46°57'N 7°26'E", "7.44E 46.95N", "46,95; 7,44") | "Search places": first entry "Go to …"; moves and marks |
| online search | last entry "Search online for “…”" with the note of what is sent and to whom; never preselected; sent only by click or by arrow + Enter; results with progress, "Cancel search"/Escape, 8 s timeout, offline, rate-limit and unreachable texts; a result frames its extent and marks it |
| control column: zoom in, zoom out, whole world, my position, remove mark | right edge, between search and credits, in the same chrome-safe column, 44 px on touch |
| my position | only on click; point and accuracy circle, temporary; "Finding your position…" with cancel; denied / unavailable / timeout texts |
| cursor | pointer over features and clusters, grabbing while panning or dragging a feature, crosshair while drawing or measuring |

The mark is never written into the document. All texts in English and German (`ui.map.*`).

## The 24 px strip at 1024x768: deliberate, not changed
Seen on the published site: canvas 29–715, window 29–739. The 24 px are `WindowToolBand`
(`🖱️ui/🧱️elements/🪟️Window`, `@lg:static @lg:h-6`), a band kept under the drawing for tool prompts and results so the view
does not move when a tool starts; `Window/🧪️tests/🪜️tool-prompt` asserts it.

## Layout correction (second pass)
Legend alone on the left. Right column: tile notice, search (painted above what follows), controls, location message, then
draft actions, scale bar with coordinates, credits. The editing layer portals into `data-map-dock`. Not seen in a browser.

## Not done
- Basemap place names (1c): the map session (`MapWasmSession`) offers none; it needs a Rust export.
- The geocoder address is declared in `🧾️map-attribution` (`MAP_GEOCODER_SOURCE`), beside the tile source credits in the
  React host. It is not in the GIS plugin's tile-proxy assets: their schema only knows tiles and the scene does not carry it.
  The host therefore offers Photon for every tiled map app.

## Files (under `🧱️elements/🧭️TiledMapHost`)
New: `🌐️geocoder`, `🔭️online-search`, `📍️map-location`, `🧭️map-navigation`, `📌️place-mark`, `🕹️map-controls`,
`🎥️screen-view`; tests `🌐️place-lookup`, `🕹️map-controls`, fixture `🧫️fixtures/🌐️place-lookup`.
Changed: `🟦️.tsx`, `🔍️place-finder`, `🔎️place-search`, `👆️map-pointer`, `🛠️map-editing` (uses `🎥️screen-view`),
`🧾️map-attribution`, `🖱️ui/🌐️i18n/🗺️map`; tests `🖼️framing` (ResizeObserver stub passes entries), `🖊️editing`
(Escape sent to the focused handle). Oracle: `round-3/d-coordinates-oracle.py`.

## Tests
- All `TiledMapHost` tests: 14 files, 251 passed with `shared/vitest.sh`. Oracles: d3-geo (framing, accuracy circle), Ajv (reply), Python (coordinates 25/25).
  Geocoder only with a stubbed fetch; no request was sent.
- `tsc --noEmit` on the map host files: no errors in them.

## Not verified
- No browser run of the new controls (needs a new site build): layout at 375 px, real geolocation, real Photon, screen reader.
- In the vitest jsdom a key event on `window` is not recognised by `editorOwnsEscape`; not checked in a browser.
