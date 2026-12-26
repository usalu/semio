# Delete selection research

Every registered BIM entity kind currently has a delete mutation, so unsupported selected entities are not reachable through the current registry. Explicit IDs are not deduplicated by `BimDispatchCtx::named`; repeated library IDs formerly produced repeated single-delete mutations and the second mutation targets an already deleted record. The delete plan now preserves first occurrence only. The regression uses a portable input fixture and verifies that the emitted gesture contains one mutation and removes the material.

The repository test-file invocation was started before the fix, but its compilation did not produce a pre-fix receipt before the source changed. Its result must not be interpreted as a confirmed red run.

The first `repo test-file` call timed out after 300 seconds without a result. A focused `repo test-rust` call for the new regression was started afterward. The JSON fixture is parsed with serde_json; an independent third-party delete implementation is not available in this repository.

SQLite independently checks the fixture by inserting the materials, deleting the selected IDs with a parameterized `IN` statement and comparing both returned count and remaining IDs. `repo tools exec --light python` passed (run `20261226T133511694Z-93229-1fv0ht`). The focused Rust test (`20261226T132821864Z-47570-gpo8w3`) and test-file run (`20261226T131821203Z-97406-nc8hrw`) were cancelled at the 300-second timeout while waiting for capacity; neither executed the regression.
