# Camera action Rust readiness review

Repository search found two exhaustive test-only matches missing Action. Updated generation3d window-and-menu-laws to collect Action id and label and BIM chrome unit tests to collect its id, matching their existing semantics. Other inspected candidate matches use fallback arms.

Production WGPU measure staging handles Action in both paths; the direct component binds Activate to the ActionDescriptor and the panel projects a UiButtonNode. Schema projection contains the action fields and names consistent with the Rust variant. These are source inspections, not a Rust type check. Receipt and generated schema completeness was not independently established. No heavy build or Rust test was run.
