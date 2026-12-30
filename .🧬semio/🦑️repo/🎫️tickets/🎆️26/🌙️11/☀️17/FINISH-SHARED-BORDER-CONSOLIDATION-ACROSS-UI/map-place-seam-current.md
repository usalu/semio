# Map place-search shared seam

The online-search option was a shared-border cell but also supplied a native `border-t-2`, producing an extra two-pixel line above that option. All entries now use the same borderless cell styling, leaving the shared-border owner responsible for the boundary.

The Chromium regression mounts the actual place finder with a local geocoder and authored Zürich places, types the search query, compiles the live Tailwind classes, and measures the online result after the local results. Before the fix Chromium reported three local results, zero gap and a 2 px native top border; afterward it reports three results, zero gap and a 0 px native top border in English and German. Clicking the online option invokes the supplied geocoder with the entered query. The test passes in Chromium: 1 test, 2 locales. One separate retry was needed after Chromium unexpectedly exited during startup; the passing run completed normally. The neutral JSON records the expected geometry and counts.

## Files

- [🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🔍️place-finder/🟦️.tsx)
- [shared-border.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🔎️place-search/shared-border.test.ts)
- [shared-border.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🔎️place-search/shared-border.json)
