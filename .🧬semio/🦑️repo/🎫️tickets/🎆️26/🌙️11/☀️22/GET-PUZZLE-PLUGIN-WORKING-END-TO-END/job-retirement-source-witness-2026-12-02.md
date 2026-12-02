# Job retirement Source witness

The saved native build reported three errors caused by an incomplete retirement signature change: the Job decoder owner forwarded an `OriginalSourceTurnWitness` but the underlying `OriginalDecodeState::retire` did not accept it, and `StepContext::with_native_retirement` did not supply the witness to its owner. During this audit another live change completed both ends. The current state method accepts the optional witness and forwards it to `retire_with` and the existing native continuation; the StepContext disjointly borrows its real `source_turn` to construct the witness, while retaining the separate Source identity for the Work recipient. This does not invent an authority or use the unsafe detached witness helper. No production edit was applied in this audit.

The existing `native_pending_producer_returns_and_recovers_under_original_job_source` law in Job construction tests retains a real pending receiving effect, traverses `with_native_retirement` under the same Source dispatch, rejects a foreign caller, and recovers the original action before paid closure. It is the relevant regression seam, but was not run here. A fresh build and that law are needed to verify the concurrent repair.

The law is a `#[cfg(test)]` unit in `semio-framework-job`, nested under `component::original_construction::tests`; `testkit` enables the real Job fixture and native caller. No matching Job test executable was found in the retained `current-native`, `native-2d-dec02`, `current-native-3d`, or `current-native-5d` build and target paths, and the verified fingerprint archive contains no matching Job test-library fingerprint. The active native `cargo check` cannot itself produce this test executable. The least expensive valid fresh invocation, after the selected warm target is idle, is:

```sh
XDG_CACHE_HOME=/tmp SEMIO_LANGUAGE=en repo tools exec --light cargo -- test --offline --locked --manifest-path '🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/Cargo.toml' -p semio-framework-job --features testkit --lib native_pending_producer_returns_and_recovers_under_original_job_source -- --test-threads=1
```

Confirm the output reports one test rather than a zero-test filtered success. The framework workspace lock exists and lists the fixture-caller package; complete locked offline resolution has not been established by this inspection. This command was not run and must not contend with an active Cargo process for the same target.
