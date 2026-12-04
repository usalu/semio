# WGPU Serial Admission Audit — 2026-12-03

## Environment propagation

Source tracing indicates `RAYON_NUM_THREADS=1` on the managed invocation reaches the owned `wasm-bindgen` child, assuming it is present in `native-launch.ts` process environment and this launch does not reuse an already retained compiler store with a different environment. This is static evidence, not an observed child environment or proof of lower peak memory.

- `native-launch.ts:13-17` spreads `process.env`, adds the issued envelope, and passes the resulting environment to `spawnSync`.
- The renderer `🌐️wasm/📜️script.ts:32-35` projects its invocation over `process.env`, passes it into the compiler lane, and uses `buildModeEnvironment(mode, store.environment)`; that helper spreads the environment and changes only `SEMIO_BUILD_MODE`.
- Compiler store `🔒️enforcement/🏗️compiler/🟦️.ts:68-78` spreads the incoming environment into the toolchain projection. Its ingress spreads it with Rust compiler keys, native compiler scope passes it through, and the store and lane spread it while adding their own Cargo, temporary and lane variables. None of those writes `RAYON_NUM_THREADS`. A retained store can reuse its original environment, so that qualification matters.
- Renderer `🌐️wasm/📜️script.ts:42-55` passes the resulting environment to `runOwnedCommand` for both the version probe and the actual binding transform. The binder is resolved to a real absolute path; the registered-command funnel passes explicit paths through unchanged, and owned execution spawns with the routed environment. `SEMIO_OFFLOAD=never` controls the Cargo/offload path; the actual bindgen transform is a local owned child.

## Managed alternatives

The existing declared controls support waiting for the same 6,144 MB managed admission when sufficient capacity exists, or running the same canonical issued invocation on a suitable host under its own managed admission with the exact source, toolchain and verifiable provenance available there. There is no declared remote renderer build and publication adoption operation in the fleet operation catalogue, so remote outputs alone cannot be adopted into this host’s browser receipt chain. No current evidence justifies reducing the reservation: previous non-serial attempts exceeded 5 GB, and serial Rayon has not been measured. No build was started and no processes or settings were modified in this audit.
