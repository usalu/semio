# Compiler Lane Retention Backing Audit

The lane pool currently passes its compiler store to the host-floor sampler. On this host that is the mounted Rust volume, so it retired idle lanes below 16 GiB even while the actual checkout backing volume had substantial space. A separate local compiler reserve already governs real lane allocation.

The verified native image owner has a mount-to-image identity and validated backing path. The lane receives a live reservation with compiler root and allowance but does not receive that image issue witness. Merely checking a backing file exists and the mount has a different device number cannot authenticate that the mount belongs to the expected backing.

A clean correction passes the issued backing identity through lane acquisition, applies the host free-space floor to the real backing volume, and leaves compiler-volume growth on its own existing reserve. No storage code or tests were changed in this audit.
