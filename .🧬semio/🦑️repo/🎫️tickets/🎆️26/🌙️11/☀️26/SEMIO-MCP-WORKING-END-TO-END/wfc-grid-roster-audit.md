# WFC Grid Roster Audit

Grid2D has a source-level roster parity test, `every_tool_job_id_is_a_declared_migrated_verb_with_a_command`, checking the editor definition, retained tool IDs, and command decoding.

Grid3D retained tool IDs correspond to migrated grid commands and window actions; `commit-fill` is a hidden migrated app action. Its existing roster test compares tool IDs, publication contracts and bounded proofs, but does not check all retained IDs against the built manifest. Add a built-manifest parity test to prevent registration regressions. This is a static audit; no build or test was run.
