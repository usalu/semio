# Replica Verbs Dependencies

Installer source 4d5c827e61d3 reached Cargo and failed on the local status owner because its crate manifest lacked direct process-identity, replica-entry and libc dependencies. Added the two existing first-party package paths and pinned libc 0.2.190 under cfg(unix), matching the existing guarded no-follow/nonblocking code. No source behavior changed.

Independent Python tomllib parsing resolved both paths and verified their package names, confirmed libc is Unix-only and matches the existing lock version. Cargo was not launched. Root Cargo.lock was not edited; the installer owns its detached lock settlement.
