# WGPU renderer witness for the fresh GLB decode build

The first browser output for cut `5f86f47d5785398388e852136a73df4979059a2dbdf547d20a1b44b914163208` was published from compiler lane `p23808`. The physical owner, compact compiler witness, raw Wasm, wasm-bindgen, transformation outputs and both published files all match the Wasm observation. All 12,165 recorded invocation input hashes match and all 2,274 distinct production unit artifacts are present and match.

The production currentness validator refuses the first candidate at the two fresh reuse records for `semio-framework-replication-codec`. Their unit dep-info inventory matches, but the consumed-byte validator rejects `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🦀️.rs`. The dep-info records 5,344 bytes and BLAKE3 `a8b2e05712bc9ba553cce2f81972b8012b5bbc2f903670760d8299f8f466926a`. The previously served a8 snapshot has those bytes. The exact new cut and live file each have 5,480 bytes and both fail that consumed-byte check. The new source cut is intact, and the verifier correctly refuses the old reused unit.

The command is already recovering under a fresh compiler lane, `peb0e2f`. If that also refuses the renderer on stale consumed bytes, the registered exact-renderer route can turn off native unit reuse and offload while retaining source and artifact verification. It keeps the ordinary compatible guest. The fallback can require significant compilation. This audit did not launch it or modify any process.

```sh
SEMIO_UNIT_CACHE=off SEMIO_OFFLOAD=never SEMIO_LAND_CACHE="$HOME/.l" \
  SEMIO_DEV_STALE_COMPONENT_POLICY=serve \
  repo --language=en dev playground shooting wgpu prototype \
  --renderer-source-cut=5f86f47d5785398388e852136a73df4979059a2dbdf547d20a1b44b914163208
```
