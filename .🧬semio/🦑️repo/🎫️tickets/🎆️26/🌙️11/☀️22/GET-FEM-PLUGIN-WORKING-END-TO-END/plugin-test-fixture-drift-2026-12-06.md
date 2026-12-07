# Plugin Test Fixture Drift 2026-12-06

## Cause
`ArtifactApp::Mutation` requires `store::ArtifactPersistedOperation` (document-lane persisted operations).
`NoConfigMutation` is an empty enum for the config and draft lanes (ordinal receiving), so it must not implement it.

## Fix
The `mounted_snapshot_preparation` fixture (`PreparationApp`) now uses `TestSnapshot` and `TestMutation` from `semio_plugin_testing_fixtures`, as the schema-stamping test does.

## Results (`--features artifact-app-testing`, required by the target)
- `--test mounted_snapshot_preparation`: 3 passed.
- `--lib`: 14 passed.
- `--no-run --all-targets`: all targets compile; no other fixture drift.
