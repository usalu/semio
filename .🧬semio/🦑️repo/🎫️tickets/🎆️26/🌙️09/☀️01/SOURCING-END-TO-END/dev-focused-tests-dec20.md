# Focused Sourcing Development Checks

The dev route, verified source receipt, birth retention and prepared selection tests passed. Prepared activation test initially failed because its extracted function harness omitted the new factory-roster collaborator and helper; updated the harness and all six fixture cases pass.

The sourcing paths test fails at module load: it imports requireServeInstanceProjectedPathsV1, which is absent from the instance module. Its projected-path refusal scenario remains unverified. The repo test-file fleet attempt waited on a shared snapshot; the focused tests used repo tools exec bun.

## Instance Path Resolution

Restored projected copy validation and preflight for component staging and instance seeding, rejecting escaping paths and paths beyond 256 characters or UTF-8 bytes before writes. The schema now specifies the limit and compact instance path names; owner keys retain 64 bits encoded in 13 case-insensitive base-32 characters. The Python oracle and language-agnostic owner fixtures were updated. The Sourcing path budget and private-instance suites pass: 14 passed, one browser test skipped. A new staging test confirms overlong copies are refused before destination creation. Typecheck could not run because the repo source snapshot was invalid under concurrent churn and the local compiler exchange failed. Managed servers must start with the updated layout; no managed browser run was performed here.
