# GIS Hub Resized Restart Cache Audit

Read-only comparison of q16a1ea cargo-artifacts-rFpWp5.log and cargo-artifacts-cJMlUv.log, supervisor-1796880659568-55869-hub.log and supervisor-1796894150598-50383-hub.log, and retained source cut 7acf563dff88. No build, process, cache or lane was changed.

Both supervisors print identical CARGO_BUILD_BUILD_DIR and CARGO_TARGET_DIR; both report the same source cut. The source_turn compiler-artifact records match profile, feature list and output path suffix 61321861b69491de; both say fresh=false. Those facts do not prove a managed key match or show whether rustc ran. Cargo's Compiling lines and compiler warnings may also result from managed replay. No individual cache lookup/restore receipt was identified in the sampled output, so the precise reason Cargo revisited those units and whether each actually recompiled remain unresolved.

The new Cargo log explicitly reports that source_turn, native_dynamic_clone, io_base64 and other units waited at least 60 seconds for memory broker admission without holding a compile slot. Thus broker delay is independently established and can delay both restore and compile work. This does not establish that it is the only cause of slower startup, nor that Warden altered outputs.

The retained native-build admission/🦀️.rs:584 documents that the admitted compiler-thread cap is rewritten only when starting rustc, after Cargo fingerprint and managed unit-cache key construction; changing the leased core count therefore does not change those keys through this specific thread-bound rewrite. It does not rule out a different environment, input or policy changing the keys. Matching paths alone are not proof of identity.

The safe supported chance of reuse is to leave the existing lane and managed store intact, keep cache enabled and let normal lookup verify closure and replay admission. Existing gismap files alone do not prove producer validity. No supported safe operation was found to force Cargo to trust them or recover the prior warm progress. Avoid copying outputs, fresh lanes, forged receipts or unverified environment changes. Obtain correlated unit lookup, restore/compile and admission events for both invocations to resolve the remaining ambiguity.

## Additional compiler evidence

The parent observed a new `semio_framework_value_source_turn` row in `.cache/b/r/m/components/build-telemetry/units.jsonl` at 1796894253954, with 107 ms wall time, 54 ms CPU, 129777664 bytes peak, and 35560 bytes output. An older same-profile row reports 34094 bytes output. The corresponding `.rlib` birth and modification timestamps are 09:18:32 UTC, after the 09:15:50 restart. Together these establish real compilation of at least this early unit; they do not establish that other units compiled, why its key or freshness changed, or whether the resize caused the difference. The parent reports the same active launcher d34 installed at 02:54.
