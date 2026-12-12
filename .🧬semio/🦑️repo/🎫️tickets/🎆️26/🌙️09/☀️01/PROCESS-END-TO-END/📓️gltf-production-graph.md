# GLTF Production Graph

The GLTF inferences facade used only the real inferences crate; the projection test crate contained reexports and test-gated checks. Its production dependency was removed, while the independent workspace member remains and its library target was shortened to `semio_gltf_projection_tests`. The matching facade dependency entry was removed from each of ten dependent lock files, without removing standalone package records or changing other entries.

The language-neutral fixture and Python graph test in `gltf/🧪️tests/🕸️production-graph` use Cargo's unit graph as an independent oracle. The test passes: the WASI Process component includes the implementation and excludes projection tests; the GLTF workspace still lists the standalone test target. Full locked Cargo metadata succeeded for the Hub and Process3D workspaces. GLTF's full locked metadata reports a lock update is needed; its existing lock contains other concurrent changes and was not regenerated. Its locked no-deps metadata passes.

In the current Process component unit graph, repetition ratio's target and every downstream extern name are `semio_gltf_repetition_ratio`. For the reported `r.g1` lane with debug profile, the compiler-output path calculation found no units above 256 UTF-16 units; the maximum was 235. This is a planning check, not a completed build.
