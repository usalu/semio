# Source churn during Process startup

Recorded 2026-12-04 07:40 CET.

The canonical Process3D development launcher emitted three fresh descriptor binary artifact events at the same build path. The corresponding 607-unit Cargo summaries measured 2,835.6, 199.1 and 16.3 seconds. Between those binary events, later startup work hit two separate locked-planning refusals and reported a changed workspace Cargo lock. The launcher recaptured the inputs through its normal retry path. The follow-up builds were substantially shorter than the first.

The authenticated Hub retry entered its managed build and copied past 172,032 files before its source observer refused a changed `norm/din4108/Cargo.lock` and retried. The command requested the stdio, GIS, Space and Process trusted packages. An independent walk over the current Hub Cargo lock found 2,037 packages reachable from `semio-hub`, including no DIN 4108 or Norm package names. That walk checks locked dependencies. Registry and configuration inputs used outside Cargo still need separate accounting.

This points to two measurable development-loop improvements. Preserve a built descriptor only after verifying its selected provenance against the successor capture. Capture the selected native Cargo and trusted package inputs for the scoped Hub launch, including the registry and configuration it actually reads. Test both against selected and unrelated concurrent edits and preserve full coherent-root acceptance as its own gate. The current native and browser jobs are still under their original custody.
