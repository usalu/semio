# Renderer Overlay Startup

The renderer imported `sceneOverlayLaneText` and read `SceneLane.overlay`, but neither was present in the TypeScript framework contract. Existing World3D and Canvas lane fixtures and Rust producers still publish normal manifest entries, including World3D selection; no registered lane is marked as an overlay. This change adds the dormant optional descriptor flag and a strict self-framed UTF-8 byte-length parser to the framework exports without changing producer wire behavior or lane tables.

The language-neutral JSON vectors cover empty, ASCII, multibyte and supplementary characters, incomplete and oversized frames, and malformed length headers. The renderer test compares valid byte lengths with the existing third-party iconv-lite encoder, exercises an explicitly synthetic overlay lane and torn-frame retention, and verifies that the canonical World3D selection remains manifest-backed.

Validation: the pre-change managed test failed on the missing export. `SEMIO_LANGUAGE=en repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/overlay.test.ts'` passed 4 tests with 22 assertions after the change. Two `repo test-file` snapshot attempts captured stale exports and failed before tests. A submitted typecheck was cancelled to avoid competing with active robotic compilation.

The separate canvas overlay test describes a partial future contract: its expected folding behavior is not supplied by the existing manifest-based canvas producer. Completing and validating that wire feature requires coordinated schema, producers and consumers and is outside this focused startup fix.
