# Imported Map Polygon Move

GeoJSON import stores a polygon exterior in `ring` and interior rings in `holes`. Map `moveFeature` previously looked only for `lon`/`lat` or `points`, so an imported polygon produced no mutation. Its polyline translation also discarded components after longitude and latitude, including altitude.

The Map feature command now anchors a ring, translates the exterior and every hole, and retains each vertex's remaining components. The same translation preserves those components on routes. A neutral polygon fixture and native unit check the geometry and the actual handler's two region-property mutations. Registered run `20261213T002714098Z-80572-775iky` compiled and executed the exact extracted Rust geometry helpers with a stand-in value and compared coordinates independently using SQLite; it checked the handler wiring in source. The complete native handler test, GeoJSON round trip and browser interaction have not been run. No heavy build was started.
