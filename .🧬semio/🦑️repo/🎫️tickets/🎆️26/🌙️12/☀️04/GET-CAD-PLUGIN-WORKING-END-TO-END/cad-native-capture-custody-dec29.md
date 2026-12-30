# CAD native release custody

The managed launcher writes `semio.cargo.capture/v1` with an exit, Cargo command, source root, observation and the path and SHA-256 of its full receipt. The receipt is formatted as `semio.cargo.provenance-receipt/v1`. Its decoded invocation carries the exact Cargo arguments, manifest, input digests, compiler units and emitted artifact digests.

The ticket verifier requires a completed observation and hashes the physical receipt against the capture before decoding it with the repository's public decoder. It checks the selected locked workspace, package, release profile, WASI target, and agreement between the caller-pinned lock, the invocation's lock digest and the live lock bytes. It streams the raw primary `.wasm` digest and verifies its WebAssembly component header. It emits the artifact path and digests needed for materialization. Receipt paths can be absolute or relative to the repository.

```sh
repo tools exec --light bun -- "$T/production/verify-cad-native-capture.ts" \
  "$T/🗑️generated/cad-extension-building-fixed-dec29.json" \
  cad-extension-aec-building feb9ed76da4a10c1a1e3a646cfde95a0bf6e07d5ae653cc65213c2a4fd3e9fef
```

PID 5639 was observed running the exact Building WASI release with `--locked`. The current capture was still absent at 16:24 UTC. If the launcher finishes compiling without an outer capture receipt, look for the matching invocation in the managed lane or shared `semio-cargo-provenance` ledger. Match the exact invocation, lock, time and artifact digest before considering it evidence. If no completed matching receipt remains, rerun the same scoped, locked shared-store command with a fresh capture under repository capacity. The shared store can reuse the existing compiler units. A raw file alone cannot establish that the current invocation produced it.

The neutral test uses the repository encoder and decoder on two successful capture path layouts and nine refusal cases. Independent Python SHA-256 checked the fixture lock and raw component digest. The real CLI refused a previous unsuccessful Building capture. The actual current Building output remains unverified until its capture arrives. [Portable fixture run](/Users/ueli/Documents/semio/.cache/f/runs/20261229T162532522Z-73280-xjeuce/output.log) · [Independent digest witness](/Users/ueli/Documents/semio/.cache/f/runs/20261229T162546160Z-84525-4xkp9t/output.log) · [Actual failure refusal](/Users/ueli/Documents/semio/.cache/f/runs/20261229T162546165Z-84523-w69ovh/output.log)
