# Editor compiler authority

The prior release report wNU3BhI identified two Editor errors. The live placement source already uses `emit.ephemeral_writes.push(mutation.into())`; the emission field is `Vec<EphemeralWrite>` and the transient owner provides `From<WindowTransientMutation> for EphemeralWrite`. No placement edit was needed.

The current Editor package includes `📬️store-preparation/🦀️.rs` directly and declares `semio-framework-value-native-owned`, but does not declare the direct decoding-loan crate. The store preparation trait requires the loan's `NativeRetirementDecodeControl`. The owned crate publicly reexports that same type under `native_decoding`, so the Editor signature now uses that declared path. The separate store-preparation package happens to declare the loan crate, but does not supply dependencies to the Editor package that includes the source.

A focused source-authority check failed before the change (run 20261228T031221174Z-45976-g1vx0j) and passed afterward (run 20261228T031234664Z-46660-1h00ok) through `repo tools exec --light node`. It checks the Editor dependency, reexport, trait-path use and transient conversion declarations. This is static validation and is not Rust compilation; no heavy build was launched while release planning was active.
