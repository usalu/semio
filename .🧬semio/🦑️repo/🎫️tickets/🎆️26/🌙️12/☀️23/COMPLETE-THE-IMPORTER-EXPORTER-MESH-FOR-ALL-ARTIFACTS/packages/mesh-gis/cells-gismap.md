# gismap cells (2026-12-23, 22:35 CET)

## Stopped: machine g1-m07 is rewriting gismap right now

No source file was changed by this writer. Nothing was built or tested.

Evidence: replica journal `/Volumes/semio-store/v1/origins/*/segments`, compared by sha256 with the local tree.

- g1-m07 (ticket `26/11/22/GIS-PLUGIN-END-TO-END`) published newer versions of `🚪️io/🦀️.rs`, the json, geojson and txt import leaves, the svg, png and pdf export leaves, the `🔺️diff` unit crate mirror (21:36 to 21:40) and editor files (up to 22:13). They are not applied on this Mac.
- Their new files have not been published at all: `🚪️io/🗺️exchange/🦀️.rs`, the `dwg/🔖️ac1024` leaves and `✏️editor/🎮️commands/🔁️transfer/🦀️.rs`. Their mirrors and io root mount them.
- The local tree is half of their change. It cannot compile: the editor uses `commands::transfer` (no file, no mount), and the dxf import leaf calls `bounded_source` and `checked_import`, which exist only in their unapplied json leaf.
- They deleted the `dwg/🔖️ac1018` leaves at 20:23. A write from this Mac (g1-m21, 21:26) brought them back. This needs a decision between the two sides; their version uses `ac1024`.

## What their unapplied version holds (read from the store blobs, not compiled)

- Import and export kinds add `stdio.csv` and `stdio.xml` (GPX, KML). The pair of kinds is still two functions in `🚪️io`, not the `GISMAP_*_STDIO_KINDS` constants in the schema crate.
- svg, png and pdf export draw a fitted page (`page_drawing`, longer side 1024 units).
- json import limits: 16 MiB and 100,000 features, plus a geometry check.
- No svg or pdf import.

## Cells

State is for the local tree. No cell is done, because the crates do not compile here.

| Cell | State | Leaf here | Waits for |
|---|---|---|---|
| import dxf | gap | world drawing leaf | their json leaf, transfer command |
| export dxf | gap | world drawing leaf | build, third-party check, editor choice |
| import dwg | gap | `ac1018`; passes the result of `decode_drawing` (now `Noticed`) to the bridge, so it likely does not type-check | their `ac1024` leaf |
| export dwg | gap | `ac1018`; writes the world drawing with the page encoder `encode_drawing`, which flips y (should be `encode_world_drawing`) | their `ac1024` leaf |
| import json / GeoJSON | gap | present | their json and geojson leaves, transfer command |
| export json / GeoJSON | gap | present; CRS stays WGS 84 lon/lat (RFC 7946) | build, editor choice |
| export svg | gap | unfitted page: 1 degree is 1 page unit | their fitted leaf |
| export png | gap | same page as svg | their fitted leaf |
| export pdf | gap | separate crate `semio-s-artifact-gis-gismap-pdf-export`, composed in `🌎️hub/🧩️compositions/🌍️gis` | see below |
| import svg | gap | none | design below |
| import pdf | gap | none | design below |

## Proposed for the open cells, after their files arrive

- pdf export: `SemioDrawingFormat::Pdf` now exists in `encode_drawing_reporting`, and the drawing export crate already depends on the pdf writer. The leaf can be mounted beside the others and the separate crate removed.
- svg and pdf import: `decode_drawing` reads both. Neither format carries a coordinate reference system. Have the export write a visible scale and extent caption (`EPSG:4326 W S E N`), read it back on import, and for foreign files place the page in the current map extent with a notice.
- Move the kinds lists to the schema or snapshot crate as `GISMAP_IMPORT_STDIO_KINDS` and `GISMAP_EXPORT_STDIO_KINDS`.
- Editor: add the drawing formats to the format table of their `🔁️transfer` command.

No new Cargo dependencies were added, so there is no "manifests ready" for gismap.
