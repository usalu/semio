# Child Projection Metering Audit

The live checkout already passes `&mut copied` to `ChildRestoreProjection::from_snapshot_metered`; the held snapshot predates that change. The only other invocation is the admission unit test and also supplies the counter. A fresh snapshot resolves the reported E0061 at that call.

The paid caller admits and precharges the structural copy bound, passes the separate visitor work charge to the admission API, and reports the actual copied bytes on both partial denial and success. Existing admission and plugin tests cover denied traversal, partial progress and paid retry. The focused composition admission TypeScript checks ran with their first three checks passing; no Rust or WASI build was attempted in this audit.
