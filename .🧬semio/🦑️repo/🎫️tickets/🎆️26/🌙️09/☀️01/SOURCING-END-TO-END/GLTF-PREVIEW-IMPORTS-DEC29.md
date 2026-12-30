# glTF preview decoder imports

Compressed glTF preview now starts only the required Draco, KTX2 and Meshopt module imports concurrently. KTX2 still requires the actual renderer; plain glTF retains the ordinary single-loader path. Decoder owners are created only after all required modules resolve, so an import rejection cannot leave an instantiated decoder. Each created decoder is registered for disposal immediately, including when its later configuration fails. Existing pending decode work is still awaited before disposal.

The neutral fixture covers plain, individual, mixed and renderer-gated imports. The focused Vitest suite passed 14 tests, including a withheld Draco import proving the other required imports start before it resolves, failed import without decoder creation, constructor/configuration/parse failure cleanup, and pending decode retirement. Ajv validates the fixture and fast-json-patch independently compares expected module sets. Tests use mocked modules; no browser, network or real GPU execution was run.

## Mounted preview scope

The active Sourcing World3d GLB surface calls the ordinary GLTFLoader through its own asset port. The concurrent compressed-loader helper currently has no production caller. The shared HTTP preopen runs outside a bound Canvas and caches by URL, so it cannot authorize KTX2 against the exact renderer. The inner compressed loader also needs to preserve the mounted parser’s registered dependency routing and cancellation before adoption. The helper tests establish its local behavior; they do not establish compressed playback or faster previews in the release.
