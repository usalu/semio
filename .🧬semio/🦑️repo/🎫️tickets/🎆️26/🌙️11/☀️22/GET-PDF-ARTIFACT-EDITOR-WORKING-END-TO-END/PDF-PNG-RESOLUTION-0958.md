# Exact PNG resolution and allocation

The public PNG controls show the selected resolution in both languages. The two visible options are 150 ppi and 300 ppi, and the supported action also accepts 72 ppi. The authoring path uses 150 ppi for an omitted or blank input. It rejects malformed, zero, negative, fractional or unsupported input. The replay path validates the same exact choices and never truncates an explicit fractional resolution. Other export formats carry no PNG resolution.

PNG preflight and allocation both use the same checked rounded dimensions from the captured viewport. The prior fractional area calculation admitted three oversized geometries in the seven-case fixture, including a 6324.55-point square at 72 ppi that would allocate 40,005,625 pixels. The checked constructor also refuses arithmetic overflow and allocation failure. Preview and export share the constructor.

The independent SQLite checks passed all 12 DPI fixtures at both the authoring and replay boundaries and all seven pixel-budget fixtures. The pinned compiler accepted the extracted mounted selection and resolution helpers and the exact preflight and raster constructor, without generating code. Full Rust tests, WASM and current browser execution remain pending.

[Resolution oracle](pdf-png-resolution-oracle.py) · [Pixel-budget oracle](pdf-png-preflight-oracle.py) · [Raster geometry and ownership](PNG-RASTER-OWNERSHIP-AUDIT.md)
