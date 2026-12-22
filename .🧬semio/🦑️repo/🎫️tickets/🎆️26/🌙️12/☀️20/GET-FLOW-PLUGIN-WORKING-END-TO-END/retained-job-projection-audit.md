# Retained job projection audit

Read-only inspection of retained source `4e6b33f7e12e` while PID 70181 ran. The expanded `NativeSnapshotCause` has six variants; `🧰️framework/🔨️modules/🧵️job/⚠️failure/🫴️projection/📸️snapshot/🦀️.rs` handles receiving, the three effect variants, value, and retirement. Flow evaluation's match on `OriginalTurnPrimary` has a wildcard for all other cases. This inspection is not proof of every downstream API or runtime behavior.

The active descriptor log `🗑️generated/native-flow-live-repository.log` emitted a fresh `semio-framework-job-failure` compiler artifact at line 3770, proving that retained version of the expanded projection compiled in that lane. No Rust error diagnostic was present when checked. The captured BREP STEP production call passes `StepLengthUnit::Millimetres`, and the only other matching Flow extension call is a two-argument test.

For a real next failure, search the active log for Cargo JSON `"level":"error"`, lines beginning `error[` or `error:`, and `build-finished` with `success:false`; the Cargo compiler-message includes the exact captured source path and diagnostic. No additional compiler was started.
