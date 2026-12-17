# Raster React Dev Server

The standard React prototype launcher is serving the Raster demo at [Raster demo](http://127.0.0.1:6161/?plugin=raster&example=demo). The WebGPU dev server was stopped before React reused port 6161.

```sh
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_FLEET_FETCH=off SEMIO_DEV_STALE_COMPONENT_POLICY=serve S_LOCAL_ONLY=1 S_DATA_DIR="$PWD/.cache/raster-react-dev-data" S_OS_PORT=6161 repo ./📜️script.ts dev playground raster react prototype --serve-existing
```

The standard launcher activated and staged a compatible cached Raster component from source cut `45ee4df2e9a7107cc1e9818c319092c86a514c7a2ac80fedc9262abb17c31260`. The previous local cache publication is preserved at `.cache/b/p/m/raster-react-prelaunch/🖨️raster`. The compatibility check remained enabled, and the launcher reported that the staged component matched its sources and activation receipt. The explicit local development data directory avoids opening a nested image on the products volume while that volume is mounted with ownership disabled. The redundant source rebuild was stopped after Vite was ready.

- HTTP returned 200 and served the Raster React entry.
- Playwright launched Chromium, reached the OS ready state, dismissed the introduction, selected English, and verified the visible Raster Composite canvas.
- The Vite process remains running on port 6161.
