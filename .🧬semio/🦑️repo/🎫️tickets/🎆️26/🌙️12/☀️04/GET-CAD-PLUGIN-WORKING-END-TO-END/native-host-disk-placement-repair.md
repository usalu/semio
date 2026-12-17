# Native Host Disk Placement Repair

The managed native repo installer failed with Rust E0425 while compiling `cargo/session`. Its source already requested a per-attempt disk observation and its Rust pool tests supplied that observer. The live pool implementation still accepted a fixed optional sample, and the helper for combining live observations with the warden policy floor was missing.

The pool now accepts the observer and samples once for each placement attempt that needs disk state. The same attempt sample drives settlement and is retained for release. A valid warden publication updates the remembered hard floor. After the publication expires, a new partition reading supplies free bytes against that floor. A failed physical reading after a known floor supplies zero observed free space. Before any valid publication the existing image-only behavior remains available.

Managed verification run `20261216T151047459Z-89094-m2ai8s` passed. The ticket harness compiled the exact Rust selector and room-verdict functions and drove them with the existing neutral fixture. An independent SQLite implementation matched all 6 cases and 11 observations. The same run exercised an unknown floor, an updated floor, an unreadable partition after a known floor, and the observer type used for one attempt. A full installer build and the Rust pool integration suite still require admission.
