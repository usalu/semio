# 🩹 First Errors of `semio-framework-repo-scheduler-tests` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m17 at 2026-12-25T10:34:29Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-scheduler-command -p semio-framework-repo-scheduler-ticket -p semio-framework-repo-scheduler-tests -p semio-framework-repo-stage-lock -p semio-framework-repo-land-status-command -p semio-framework-repo-land-status -p semio-framework-repo-land-stage-command -p semio-framework-repo-cli-fleet-command -p semio-framework-repo-fleet-worker-report -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-fleet-contract -p semio-framework-repo-fleet-status-reader-fleet -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-reader-signals -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-context -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-fleet-status -p semio-framework-repo-fleet-worker-memory -p semio-framework-repo-limits-command -p semio-framework-repo-limits-inventory -p semio-framework-repo-prelaunch -p semio-framework-repo-cli-serve-command -p semio-framework-repo-rust-change-command`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🧿️companion/🦀️.rs:44)

```text
error[E0432]: unresolved import `semio_framework_repo_scheduler_command::seam::tick::expire`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🧿️companion/🦀️.rs:44:62
   |
44 |     use semio_framework_repo_scheduler_command::seam::tick::{expire, Owner};
   |                                                              ^^^^^^ no `expire` in `seam::tick`
```
