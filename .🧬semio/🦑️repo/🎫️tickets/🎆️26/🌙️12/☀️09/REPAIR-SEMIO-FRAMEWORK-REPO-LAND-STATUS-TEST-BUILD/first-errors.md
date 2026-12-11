# 🩹 First Errors of `semio-framework-repo-land-status` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T00:01:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-framework-repo-scheduler-ticket -p semio-framework-repo-scheduler-tests -p semio-framework-repo-stage-lock -p semio-framework-repo-land-status -p semio-framework-repo-fleet-worker-report -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-fleet-contract -p semio-framework-repo-fleet-status-reader-fleet -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-reader-signals -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-context -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-fleet-status -p semio-framework-repo-fleet-worker-memory -p semio-framework-repo-limits-command -p semio-framework-repo-limits-inventory -p semio-framework-repo-library-build-unit-exec -p semio-framework-repo-library-build-unit-emission -p semio-framework-repo-library-build-unit-inventory -p semio-framework-repo-library-build-unit-planner -p semio-framework-repo-scheduler-identity -p semio-framework-repo-task-model -p semio-framework-repo-tool-report`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📋️status/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:11)

```text
error[E0603]: function `directory` is private
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📋️status/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:11:33
   |
11 |     let directory = door_board::directory(&root);
   |                                 ^^^^^^^^^ private function
   |
note: the function `directory` is defined here
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🪧️door-board/📦️packages/🦀️rust/../../🦀️.rs:18:1
   |
18 | fn directory(publication: &Path) -> PathBuf {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
