# Sheet preview source recovery

The missing sheet-view and math owner were read from live peer g1-m21 and exclusively created after SHA-256 verification. Their digests are 73d48b85368916012e20b236a99bd63d809469482a586c02943c48c0e94181a2 and ce8b6c34e59ab8cb77c40d3ce61f525780fcc11e9310529fdc153c0efe735b42. Their explicit relative imports exist. The existing mounted test required a missing neutral fixture, also restored from g1-m21 and verified as a28f789c5bec67f315c6eee2544fc72aa66e1e6235afde680e52a3dcb62d6ee1.

Scoped Vitest via ticket wrapper passed all three non-screenshot cases (20261228T193052795Z-2736-gdjpgd): Three.js transform oracle; mounted pan, wheel, pinch, keyboard and controls in both languages; and full raster rerender on zoom. The temporary screenshot case was intentionally skipped. This is jsdom coverage, not a production browser or build proof.
