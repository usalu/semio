# Renderer Observation Budget

The WGPU renderer completed 484 compiled and published units before its old single-port physical owner's cumulative budget refused final file rechecking. The failure stack ran through `CurrentPhysicalOwnerV1.recheck` and the session seal. The original diagnostic does not identify the exceeded axis or its value.

The current shared source now passes a fresh bounded continuation to the single-port provenance custody used by the renderer. It adds only the authenticated retained file extents and a work unit per retained claim, preserves the per-file byte cap, and separately rechecks structure. This is a concurrent source change, not an edit made for this report.

The existing neutral fixture and independent Python SHA-256 oracle exercise the continuation, changed contents, inadequate byte allowance, cancellation and deadline. Managed execution of the focused test passed: 1 test, 8 assertions. This supports resuming the canonical activation; the full renderer seal has not yet been rerun with the current source.
