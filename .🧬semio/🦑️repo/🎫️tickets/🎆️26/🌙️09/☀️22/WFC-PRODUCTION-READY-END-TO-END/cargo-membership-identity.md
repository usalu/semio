# Cargo membership manifest identity

Membership discovery captures each read member manifest, including manifests used in foreign-owner exclusion walks, by device, inode, mode, size, timestamps and SHA-256. It checks the observed identity after reading and again immediately before atomic workspace manifest publication. A removed, replaced or changed member produces the existing concurrent-edit retry; a refused publication removes its temporary file. The original workspace byte guard remains.

The full custody churn suite passed: 5 tests and 78 assertions, including SQLite identity cases, successful publication and retry. The missing schema expected by its discovery fixture was restored. No native build ran.
