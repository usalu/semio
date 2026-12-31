# Public credit-limited surface export

Native run 312 found that Frames called `semio_plugin::scene_surface_within_credits`, but the crate root omitted that symbol from its explicit `app` re-export list. The underlying window-surface function already measured actual surface usage against `SceneRoom`, trace reserve and the body-node budget, and was already reachable through the app facade. The root now re-exports that exact function; no limits, allocation behavior or runtime owner were changed. Frames already limits layer bytes and overlay count before invoking it.

A mounted Rust law exercises the root export using a neutral minimal Canvas2D fixture. The separate Lodash oracle passed for the fixture. Scoped `repo limits` passed with no overages; the semio-plugin test closure measured 249,013 / 262,144 source bytes and 3,737 / 4,000 lines. The native Rust test remains pending; no parallel heavy build was started.
