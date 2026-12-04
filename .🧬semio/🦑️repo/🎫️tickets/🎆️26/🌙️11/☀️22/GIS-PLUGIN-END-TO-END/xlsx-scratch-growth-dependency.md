# XLSX Scratch Growth Dependency

The frozen Hub failure at `7e552e26d42e` reported E0432 for `semio_s_artifact_stdio_xlsx_base_scratch_growth` in the XLSX base inferences crate. Its `cell-address/🦀️.rs` imports that crate directly. The live inference manifest lacked the corresponding dependency; the provider package already existed.

Added a direct relative path dependency to the inference manifest and the matching inference dependency edges to the XLSX and Hub Cargo lockfiles. The vocabulary crate also imports the binding and already declares its dependency. Other checked lockfiles already contained the inference edge.

Verification: a focused language-neutral Node filesystem assertion confirmed the import, manifest path, provider package name, both updated lockfile edges and provider entries, and the vocabulary dependency. All assertions passed. No compile or broad build was run; a Hub retry remains necessary to establish the build result.
