# Host Capacity Attachment Removal

The shipped host policy and closed Host and Reason schemas exclude attachment limits. The admission decision no longer reads that removed field in TypeScript or either Rust implementation. The gate no longer performs attachment-triggered sweeping, and ETA classification no longer accepts the removed reason. Native host sampling no longer emits the removed Host field. A shipped-policy regression validates a normal host with Ajv and calls the real decision.

The managed test-file invocation `20261217T033425185Z-9230-1ypjzf` failed before executing tests: the live warden imports the unrelated missing `hostBackingPressureMegabytesV1` export from the decision owner. The backing-pressure model must be restored by its owner before the test can run. Older broad host-capacity fixtures and assertions still contain attachment fields and verdicts and require hand correction; no successful Rust or full-suite validation is claimed.
