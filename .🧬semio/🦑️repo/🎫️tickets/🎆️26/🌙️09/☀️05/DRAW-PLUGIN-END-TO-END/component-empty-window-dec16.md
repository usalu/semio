# Empty Draw Window Investigation

The observed shell opens `s.draw.drawing@1/*#editor` and mounts its `drawing-composite` window, but contains no `drawing.play.composite` UI node and no canvas. The readiness beacon only requires a session and initial example readiness, so it does not prove a window body was published.

The Draw body renderer routes `drawing.play.composite` through `with_visual`; even absent a prepared geometry scene, `canvas_window::render` emits a `scene_surface` with artboard records. Thus missing node is upstream of the React `PagedSurfaceView` and its lane loading, or the renderer is not called/completing.

`ShellHost/🔁️contributions-refresh/🟦️.ts` increments a refresh generation before awaiting `program.refreshUi` and abandons returned bodies on supersession. The observed repeated message activity could starve that publication, but this remains a hypothesis until generation and request/response instrumentation confirms it.

The live probe established the local refresh returned `drawing.play.composite`. The production mismatch was a raw BuiltNode stored by the reducer while both main and extra window renderers read `.store`; publication now constructs store heads before dispatch. Behavioral coverage uses `window-bodies.json` with Vitest and an independent Ajv schema oracle. The repo test-file call did not complete under fleet and memory pressure and was cancelled; no pass is claimed.

On 2026-12-17 the mismatch recurred: `windowUiBodiesV1` again stored raw nodes while the shell still consumed store heads. Restored store publication before both pending and applied dispatch, retaining existing stores and JSON identity for unchanged bodies. The registered ticket Vitest configuration passed both suites, 16 tests, including the original wiring assertion and store notification coverage. The installed repo reported its contract was stale while executing Vitest.
