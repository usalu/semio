# Held Schema Settlement Failure

The seventh owner's actual Rust error is E0425 at `🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs:42`: its matcher stores `drive::Settlement`, but the held ddb `🎛️drive.rs` does not define that type. The current live root still refers to the same type, and live `🎛️drive.rs:32` now defines `pub(super) enum Settlement` with associated `Post` and `Release` metadata demand and advancement code. It is the authored candidate implementation for the observed missing type, not a separately located external type.

An empty enum or name-only export would not implement the metadata state machine. Live root/drive compatibility, dependencies and meaningful tests remain to be verified; changing live files cannot modify the immutable ddb cut. No Rust edit or build was made by this audit.
