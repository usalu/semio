# Vite Engine Serving

The retained source-cut Vite server rejected its selected Surface WebAssembly package because the cache product directory was outside the explicit filesystem allowlist. The Vite configuration now adds only the selected managed engine package roots to that list, using the same deliveries as the managed engine plugin. The lazy Puzzle package remains excluded and continues through its guarded channel.

The focused regression starts Vite with and without the selected roots and checks that the Surface WASM changes from HTTP 403 to 200 while a neighboring product file remains HTTP 403. The test uses Vite itself as the independent serving implementation. The prepared-engine test suite passed via `repo tools exec bun`: 5 tests and 47 assertions.
