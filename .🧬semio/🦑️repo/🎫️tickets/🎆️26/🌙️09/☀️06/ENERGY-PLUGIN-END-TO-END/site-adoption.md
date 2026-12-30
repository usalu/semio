# Site adoption

Promotion accepts repeatable `--adopt <path>=<sha256>` options and the equivalent typed `adopt: [{ path, sha256 }]` input. Each grant names a destination-relative, unowned candidate file whose current bytes have the stated lowercase SHA-256. It applies only when the candidate bytes differ. Invalid, duplicate, unused, already owned, protected and immutable-release grants are rejected. The default continues to refuse differing unmanaged files.

Dry runs and promotion both plan under the publication writer lock. The installer uses its existing journal and rollback, and the resulting receipt owns adopted replacements. Unrelated assets and protected files are untouched. A grant is deliberately not reusable after successful adoption.

Verification: the promotion-focused suite passed five tests, and the adoption test passed with real CLI execution, stale digest, writer-lock contention, cancellation rollback, Ajv schema validation, and unrelated-file preservation. All test destinations were in ticket scratch; no Pages files were touched by this work.
