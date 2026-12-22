# WGPU Surface Birth Check

The managed cut reached `semio-renderer-wgpu-contracts` and found missing direct `semio-framework-value-native-storage` and `semio-framework-value-control-contract` imports. The live manifest now declares both workspace dependencies. The funded birth code uses the current native storage reserve, seed, take and release APIs; it binds its original Source, initializes each slot and metadata part separately, and transfers or retires each allocation through its quoted owner. Static signature inspection found no additional definite mismatch.

A single-job Wasm check against the prior ticket target was attempted with a ticket-local Cargo lock. It was stopped after approximately 110 seconds because it was rebuilding over 100 dependencies and had not reached the contracts crate. It reported no error before termination. The managed renderer check remains necessary; no successful Wasm compile is claimed.
