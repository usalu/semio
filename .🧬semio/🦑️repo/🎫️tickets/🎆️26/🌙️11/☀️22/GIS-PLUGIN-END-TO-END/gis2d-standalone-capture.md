# GIS2D Standalone Capture

The ticket-local capture-gis2d-standalone.mjs expects the existing normal GIS2D playground already serving http://127.0.0.1:6040/?example=demo. From the repository root run:

`repo tools exec node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/capture-gis2d-standalone.mjs'`

It checks the existing Desktop Chrome device fixture, GIS2D shell identity, visible map selector and size, successful actual map tile response, absence of page errors and stable painted PNG using the existing 11×11 quantized color criterion. It saves the same verified screenshot bytes to 🗑️generated/gis2d-standalone-painted.png only after the witness passes, and emits gis2d-standalone-painted with dimensions, color count, renderer and tile count. This is the standalone GIS2D map surface; no distinct Map Viewer role or signed Hub acceptance is claimed. Paint and a delivered tile do not prove the entire map or tiles have settled beyond the observed interval.

Node syntax check and --preflight passed. Preflight validates blank and varied synthetic PNGs in memory only. No browser, server or build was started by this preparation; no actual screenshot is claimed.
