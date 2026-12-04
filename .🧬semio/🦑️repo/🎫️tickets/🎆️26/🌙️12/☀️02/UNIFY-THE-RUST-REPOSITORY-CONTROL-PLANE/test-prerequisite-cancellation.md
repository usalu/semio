# Cancellable test prerequisites

A cancelled test request could proceed through system checks, checkout requirements, verification and provisioning, then report a normal result. The neutral trace fixture reproduced the problem before the fix. Cancellation now propagates between each stage, during child probes and during source directory traversal. The same execution path handles local tests and worker-side test execution.

All 17 focused tests passed with 228 assertions, including the independent Python checkout declaration law, real Git probing, and interrupting a real running child. Scoped TypeScript compilation exited successfully. These changes apply to the existing script execution path while full native execution remains under development.

## Release headroom

The 32 GiB logical scratch disk of the old Docker guest occupied about 18 GiB of physical storage. Its last run had stopped during Rust toolchain installation. The VM runner lock was acquired exclusively and the OS reported no process holding the disk open before removal. Its serial log, exported Linux executable, receipts and separate dashboard guest were retained. Free space rose from 12.60 GB to 31.80 GB and the Bazel worker retried ordinary admission.
