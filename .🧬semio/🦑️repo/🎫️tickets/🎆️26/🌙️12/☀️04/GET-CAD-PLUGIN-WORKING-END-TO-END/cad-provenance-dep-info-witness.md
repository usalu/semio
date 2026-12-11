# CAD Provenance Dep-Info Witness

In component run `wGmFIqM`, the Cargo JSON compiler-artifact for `semio-s-artifact-cad-cad-interaction` names the `.../8eb7a9313a7fd766/out/libsemio_s_artifact_cad_cad_interaction-8eb7a9313a7fd766.rlib` and matching `.rmeta`. The prefetch code maps these to `libsemio_s_artifact_cad_cad_interaction-8eb7a9313a7fd766.d`, which does not exist in that output directory.

Two actual dependency records exist there. `semio_s_artifact_cad_cad_interaction-8eb7a9313a7fd766.d` uses package-relative sources such as `../../〰️curves/🦀️.rs`; `semio_s_artifact_cad_cad_interaction-eae3121fcca1741f.d` uses workspace-relative sources such as `✏️s/🔌️plugins/📐️cad/.../🕹️interaction/〰️curves/🦀️.rs`. The prefetch currently selects only absolute source entries, so neither record establishes the observed malformed absolute witness. A scan of 1,869 `.d` files under the current wasm32-wasip2 prototype lane found no absolute token containing the CAD workspace prefix twice.

The warning log and the exact prefetch-selected upstream dependency record remain unlocated. No repair is justified by this evidence; no code, path bounds, authoritative checks, or active build were changed.
