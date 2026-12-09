# Disk Admission Missing Dependencies Audit

The managed failed run captured at `3844dbbc1654` reported two E0433 diagnostics in `semio-framework-repo-disk-admission`: `💽️disk/physical.rs:95` could not resolve `machine_state`, and `💽️disk/🦀️.rs:152` could not resolve `semio_framework_repo_profile`. The captured disk-admission Cargo manifest declared neither direct dependency.

The current shared manifest already contains both dependencies, added independently after that capture. Their paths resolve to packages named `semio-framework-process-machine-state` and `semio-framework-repo-profile`; the current Cargo.lock package row lists both, and their source exposes the called `path` and `enter` functions with compatible argument shapes. This statically addresses both observed missing-crate diagnostics. No source was edited and no build was started by this audit. Actual compilation of the newer captured source remains unverified.

Evidence: managed `.cache/f/ready/repo-mcp.previous.log`; captured/live manifest comparison run 20261209T043828513Z-8018-vg27c2; Python TOML path and lock check run 20261209T043838747Z-8225-c5etu9.
