# Funded retirement replay

The compiler rebirth owner now checks for an existing funded retirement sidecar under its exclusive child gate. When present, it skips the content inspection that would reattach the detached image, and requests resume-only retirement. The platform owner rejects a missing or vanished intent before any normal child-open fallback and resumes only through the existing authenticated private retirement custody. The owner checks host room again after retirement and before birth.

The tests use neutral fixtures and SQLite checks for pending replay, vanished intent, host room loss, exact retirement routing, and existing holder and cancellation behavior. Combined focused execution passed 39 tests and 235 assertions; the repo test-file rebirth suite passed 24 cases on the live tree after snapshot consistency failed. The real ports module imported successfully. Repo typecheck timed out at 300 seconds without a result. No actual image operation was performed.

This covers the present prepared intent while the committed capsule still exists. Recovery of a later partial-unlink or already-absent capsule is not established because outer setup and the initial decision require existing committed child files.
