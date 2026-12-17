# Staffage usability checks

## Cards and measurements

The corner title on an asset card uses one line and at most 70% of the card. Ellipsis leaves the corner visible. The full title stays in the link and in a tooltip. The compact phone list retains the full title. Section and category headings still wrap.

Measurements in catalog facts, comparison, detail dimensions, model mass and length, and the playground picker use English or German number formatting with up to three significant digits. Redundant trailing zeros are omitted. Unit selection follows rounded magnitude, so 999.9 W reads as 1 kW. The same 0.012345 m length reads as 1.23 cm and 1,23 cm respectively. Editable quantities and to-scale drawings retain their original units and precision.

## Export and placement

On the asset page, Export opens the formats above the viewer. The header toggle preserves the options when collapsed. In the playground, Copy link and Export SVG are in the header, with progress and cancellation directly below. SVG needs a fully loaded section or plan. The 3D scene can be shared by link.

The picker combines catalog categories with text search, resetting pagination on either change. Single-Family Houses includes all eight existing designs. No assets were added. The placement calculation uses the previous and incoming footprint. A house needs its drawing before placement because the origin can be offset from the middle of its site. Plan depth allows for asymmetric sites. Section framing reserves space under the ground line for basements and sloped terrain.

## Verification

The ticket scripts use Chrome with emulated viewport sizes. They do not represent physical device testing. The release runs on the local loopback server. Refresh any tab opened before the rebuild.

- React and site TypeScript checks passed. The full site check completed via the repository scheduler after earlier resource interruptions.
- 123 distinct focused tests passed across 10 React test files. The measurement test and the playground tab suite passed again after the geometry changes.
- The release build checked 2,340 catalog payloads against source, with zero missing or stale, and validated 45 CSS resources. The initial import graph retains lazy 3D modules.
- In Chrome, all eight houses fit in both the section and plan at 1280 × 800. The slope house also passed category selection, combined search, SVG plan download and 3D preparation in English at 1280 × 800 and German at 360 × 740.
- The exact heat pump title and facts were checked in both languages at 800, 1024 and 1280 pixels wide. The phone list and opening and closing Export were checked at 320 pixels. The detail workflow exercised all six styles, SVG, PDF, DXF, GLB, FBX and JSON downloads, comparison and persistence. PDF.js warned about its standard font data URL during validation. Document parsing and drawing operator validation passed.
- Wheel zoom, pinch, drag and placement checks passed on the local server for the cellar drawing, plan view and playground. The local release entry is 🌐️-BWbiFcDN.js.
- All 38 English and German viewport checks on browse, category, collections, comparison, playground and asset routes passed the overflow and alignment checks.
