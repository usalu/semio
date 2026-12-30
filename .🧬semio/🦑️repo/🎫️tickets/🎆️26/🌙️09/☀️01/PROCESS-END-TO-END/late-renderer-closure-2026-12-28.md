# Renderer closure check at 20:04 UTC

An extensionless source audit scanned 2,577 renderer and Process files and found eight unresolved imports (`20261228T200344991Z-53775-r335m7`). The wider framework scan examined 22,223 files and found the same eight renderer imports, one WindowChrome test fixture, and the known generated Async type-only import (`20261228T200432217Z-56442-mf6n49`). The renderer paths are being recovered in separate owner batches.

The test-only `WindowChrome/🧪️tests/scope.json` existed on g1-m21. The peer's consuming `scope.test.ts` matched the local test and six other readable peers by SHA-256 `d87f6e3cbe15c1af6ad62c3f2845942cca38a2e8cf6f802b7cbe1f5fd6a999af`. The exact fixture bytes `cf8a33f37822f0a0a06b3de04ffd44bbafd7a5b07c3779bbb96451e36af7d0ee` were restored with exclusive creation after validating the peer proof and the local test digest (`20261228T200504380Z-58152-n62mjz`, `20261228T200535336Z-60137-2xa0mm`).

The existing test passed in pinned Chromium (`20261228T200622501Z-62323-gd9ud3`, 1/1). It bundles the actual shared-border implementation, moves and resizes a panel, samples painted overlays across animation frames, nests and retires a parent independently, and checks that authored anchor attributes survive cleanup. This is a focused browser run on the live source. The immutable Release and hosted browser matrix remain pending.
