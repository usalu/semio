# Hub Check In Replay Extraction — 2026-12-10

The running Check In path now calls a private materialize_check_in_candidate function for its real active checkpoint and committed ledger replay. It retains the pre-existing descriptor, checkpoint-id check, exact selected head, codec authority, cancellation, progress, and limits. The caller retains its subject and document-gated checkpoint publisher. This extraction changes no outward route and confers no Package read authority.

The typed original callback accepts a hydrated snapshot and cannot yet consume this serialized candidate. The owner is adding a serialized-pair query; connecting it requires proving the candidate and live subject/frontier still match at the time of each payload source admission and page use. The helper is private and its job control is Check In specific; no new caller has been added.

repo test-file --dry-run maps the existing startup/check-in test to semio-hub-boot-laws --lib. No Rust build or test executed; the extraction has not been compiler verified.
