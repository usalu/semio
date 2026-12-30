# Current descriptor sealed-host refusal

Both recent exact descriptor logs `🗑️generated/descriptors-capacity-1798420273316.log` and `descriptors-capacity-retry.log` reached the managed run/import checks and then failed `The sealed host implementation digest disagrees` (reference e26a6880). No component publication success follows those failures.

The current owner `repo/.../🏗️build/🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs:67–83` reads the inherited owned partition, verifies the door/partition and refuses when its calculated implementation differs from the requested host implementation. This is a sealed identity mismatch. Existing `narrow-descriptor-release-routes.md` and `descriptor-phased-recovery-audit.md` establish no equivalent graph-free route preserving six prerequisites and publication custody. No reproducible alternate route was established by this inspection. The safe owner action is normal implementation promotion/reconciliation and then the standard managed action once the correct identity is available; clearing a pin, directly invoking the underlying script or skipping prerequisites is not established as equivalent.

Read-only inspection; no publisher, compiler or resource mutation was started.
