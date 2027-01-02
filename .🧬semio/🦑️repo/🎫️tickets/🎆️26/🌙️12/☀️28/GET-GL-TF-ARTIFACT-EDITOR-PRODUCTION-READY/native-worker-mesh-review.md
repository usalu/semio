# Native worker mesh validation

The mesh read response contains rows with path, base64, byte count and SHA-256 for files, and rows with path and error for refused paths. It also has a rest list. The watcher verifies the decoded content, length, digest and local regular-file bytes, rejects absent and refused rows, and rejects duplicate or unexpected paths. A check succeeds only for an admitted worker with no differences.

The language-neutral fixture and Python harness passed 13 cases on 2027-01-01. A live g1-m21 mesh read matched .gitignore and returned does-not-exist as a difference. The focused auto admission check found no eligible runner and exited 2, so no remote test was dispatched. No local heavy build was run. Independent Ajv and Node Buffer/SHA replay passed all 12 shared wire vectors.

The auto focused watch started on 2027-01-01 at 04:52 UTC with a 90-minute observation deadline, supervisor PID 25180 and exclusive log `🗑️generated/native-gltf-focused-jan01.log`. Dispatch requires ready admission and matching inputs.
