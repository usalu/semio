# 🩹 First Errors of `semio-framework-repo-scheduler-tests` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m17 at 2026-12-24T09:19:11Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-scheduler-ticket -p semio-framework-repo-scheduler-tests -p semio-framework-repo-stage-lock -p semio-framework-repo-land-status-command -p semio-framework-repo-land-status -p semio-framework-repo-land-stage-command -p semio-framework-repo-cli-fleet-command -p semio-framework-repo-fleet-worker-report -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-fleet-contract -p semio-framework-repo-fleet-status-reader-fleet -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-reader-signals -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-context -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-fleet-status -p semio-framework-repo-fleet-worker-memory -p semio-framework-repo-limits-command -p semio-framework-repo-limits-inventory -p semio-framework-repo-prelaunch -p semio-framework-repo-cli-serve-command -p semio-framework-repo-rust-change-command -p semio-framework-repo-cli-test-rust-command`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../🦀️.rs:44)

```text
error[E0432]: unresolved import `semio_framework_repo_scheduler_command::seam::tick::expire`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../🦀️.rs:44:62
   |
44 |     use semio_framework_repo_scheduler_command::seam::tick::{expire, Owner};
   |                                                              ^^^^^^ no `expire` in `seam::tick`
```
