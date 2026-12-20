# Sealed release alias and workspace lock

The release on cut `d49b18123eb4` passed the 583-unit source gate and produced a 622-unit Cargo artifact plan. At least 275 artifacts had been reported at 1,169 seconds of compilation when review found an unconditional call to `semio_framework_repo_cli_build_request::reinstall::heal` in the CLI runtime. The held CLI manifest declares no such external crate. The same sealed CLI already mounts the local build-request module, whose reinstall helper is crate-visible. The release was canceled by its exact PID and start identity before it reached that unit. The run receipt records exit 130 and the process exited.

The live runtime now invokes the already-owned CLI build-request module. The exact authored closure probe checked 265 paths and found no other unresolved direct `semio_framework_*` qualifiers in the CLI closure. It checks dependency names and leaves Rust type and link verification to the compiler.

Full locked Cargo metadata exposed eight obsolete CLI edges and orphan package entries. A separate workspace comparison found that composition publication had moved from the loan decoder to the native decoding package while its lock still named the old dependency. The shared lock now reflects those manifests. Cargo's held-lock check passed with the full graph, the plain machine-state store for the query, and the macOS ARM filter in run `20261220T070253961Z-89489-d63j5a`. The source and lock whitespace checks passed. The managed `--lockfile-path` diagnostic was unsupported on that route and its isolated scratch was removed.

The sole replacement is `20261220T070337525Z-90054-v8h4ki`. At 07:04 UTC the run was waiting for its 2,048 MiB snapshot reservation, with 1,858 MiB of effective headroom. It follows the original Warden floor and has its own source cut to verify. [Prior storage evidence](dec20-cargo-query-backing.md)

At 07:05 UTC the replacement captured `c1a63edfdad7` in 59 seconds. The sealed workspace manifest and lock, CLI manifest and module exports, repaired runtime source, serve manifest, Cargo graph schema, presentation writer and internal artifact-plan source matched the live bytes at verification. The managed graph and source gate are pending.

The sealed CLI authored-closure audit found no undeclared direct framework aliases in 268 paths on macOS, 268 on Linux, and 266 on Windows. The separate owner audit verified the seven moved route entrypoints and their direct framework dependencies. Rust type, link and native unit verification remain pending.

The replacement passed all 587 workspace source units and constructed a 626-unit release artifact plan at 07:08 UTC. Its managed Rust compiler started and needed to wait again before growing its reservation. Signed publication and installed verification are pending.
