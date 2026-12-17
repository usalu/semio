# Accepted Array Formula Extraction

The isolated candidate in `🗑️generated/accepted-array-formula/accepted_array_formula.rs` advances the existing staged `OriginalJsonText` against the accepted array through `ActionPacket::with_accepted_array`. It retains the array throughout decoding and decoder close; it never invokes array release. The resulting owned string is transferred once to a caller-provided slot. The decoder authenticates the same formula span each turn and retains partial state across denied grants.

This candidate depends on the staged JSON materializer and ActionPacket candidate. It has not been compiled or run with the actual native packet, nor has the resulting string been attached to a durable store proof. It must not be used to release the array until that proof is implemented and tested. The staged JSON materializer previously passed its own modeled UTF-8 and denial fixture, as recorded in `reserved-paste-text-materialization-dec13.md`.

A focused Rust fixture was authored for denied admission, retries, source mismatch, one-time transfer, and array retention. Its compile attempt through `repo tools exec --light rustc` waited for Cargo tool provisioning behind the shared capacity queue and was cancelled; the fixture has not run. It uses modeled packet and text collaborators, so even a passing result would not prove native integration.
