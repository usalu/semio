# Grouped ownership compiler errors

The first e67f grouped profile reported three errors in `semio-plugin-original-job-ownership`. Two E0599 diagnostics refer to `OriginalSourceEncodingOwner::retirement_pending` in `projection-producer.rs` and `projection-birth.rs`. The third reports a borrow escaping the immediately invoked `FnMut` closure in `projection-producer.rs` at the completion admission.

The retained e67f source contains that closure. The live producer has since been changed to a lifetime-bound `step_outcome<'a>(&'a mut self, ...)` method, and `InteractiveJob::step` calls it directly through `InteractiveJobStep::from_callback`. It still admits completion with the producer's retained published payload. This is the coherent source-level correction for the reported borrow shape. The new source has not yet been compiled in the grouped product. The stdio and PDF components were not linked by the failed profile.
