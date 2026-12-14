# Paint Raster Source Lease

Play's node-graph wasm dependency closure failed because the paint compositor collected contiguous `RasterLease` owners into the newer `RasterSourceLease` input. Each collected lease now moves into the existing `Contiguous` enum variant, preserving its original Arc ownership and existing sorted key order without copying pixels. Paged sources remain supported by the input contract.

The live-source release wasm check for `semio-os-node-graph --lib` passed, including `semio-framework-surface-paint`, in run `20261212T172516652Z-31849-gjc7qk`. The repository jobserver expanded compiler tokens beyond the requested one while maintaining its admitted 2 GiB compiler budget.
