# Rust Placement Dispatch Audit

The live TypeScript placement reader expected Darwin properties absent from the shared placement JSON. The Rust session and shared placement corpus use the exact machine-state child `c/r`. The TypeScript reader was aligned with that contract.

The checkout's Library state is `/Users/ueli/Library/Caches/semio/state/3f08bbea`; its `c/r` does not exist. The existing warm volume at `/Users/ueli/.sr/5b3a187995334cacbc74/m/r` is rejected by exact placement. On Darwin, the Rust store requires a published case-sensitive directory receipt and exact physical reservation. No supported reuse of that warm volume at the declared path was established; machine-state auto-attachment excludes relocated state.

The shared short-path fixture produces 240 characters under Library `c/r/m`, versus 229 under the existing short placement. It passes the 256-character bound with 16 characters of headroom; it cannot establish that longer Cargo paths will fit. No cache or mount was changed.

The placement test was submitted with repo test-file and was waiting for capacity at the time of this audit.
