# Staffage local Pages browser audit — 2026-12-26

Headless Chrome against the local Pages build served on loopback. Fresh loads of overview, all assets, humans, collections, compare, playground and Barista detail rendered without observed page errors.

## Navigation

Navigating from Humans to Collections retains the former pane in the DOM. At a 1280 × 800 viewport, the Humans heading was at x=-1264, y=-2278 and the active Collections heading at x=16, y=45. The former pane is offscreen; body innerText alone therefore gave a false impression that both pages were visible. Thirty-five Tab presses after navigation focused controls belonging to the active Collections pane. No navigation failure was established.

## Export

On Barista, opening Export and clicking the enabled Export DWG button produced a download named `barista_latte-art-pour-t2p47_elevation_dark-line_realistic_1-100.dwg` (16.5 kB) and a successful status message. The audit did not independently parse the file or validate its geometry. DXF and SVG export controls were also enabled, but their output was not exercised.

## Limits

This was a short smoke audit, not exhaustive cross-browser, accessibility, performance, or export-format validation.

## Idle oracle probe

The failed adapter log exposes only the combined boolean, so its failing input cannot be recovered. A separate single-Chrome 40-second reproduction measured longest task 68 ms (<1000), 726 idle callbacks (>0), 54 mutated previews out of 55 (<55), and 20,772 elements (≤400,000): all passed on that run. Mutation coverage was one preview below its threshold; this is a narrow margin, not proof of the original failure cause. `idle-oracle-probe.cjs` reproduces the observer and prints each input.
