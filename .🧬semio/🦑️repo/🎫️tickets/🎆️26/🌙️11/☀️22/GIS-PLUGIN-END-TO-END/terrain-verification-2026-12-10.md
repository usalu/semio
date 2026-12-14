# Terrain Verification, 2026-12-10

The previous 42-test editor library result predates the split into `commands`, `windows`, `history`, and `mounted` integration targets. It cannot establish the present status of those suites. The earlier lane report records no completed verification after that split.

Started the `history_operations_receive` regression in the current `history` target using `repo cargo`, offline and locked, through the shared prototype store. The operation has not returned a compile or test result. Repository capacity reported a hard disk condition: about 22.95 GB free against a 14.50 GB hard threshold and 12.26 GB lookahead; the host collector reported 865 failed attempts. No Terrain source was changed and no current passing result is claimed.

Remaining verification includes the current editor integration suites, the terrain archive reopen and brush browser paths, and the Terrain root package. The current native run must complete before interpreting the earlier receiver failure or changing its implementation.

The pending operation was cancelled after several minutes without a result. The disk condition is an observed infrastructure constraint; the operation did not report a specific waiting reason before cancellation.

The native history operation was restarted and remains pending. The 11 runnable Terrain TypeScript test files ran locally via `SEMIO_OFFLOAD=never repo tools exec --light bun -- test` with explicit relative file paths: 26 passed, 0 failed, 384 assertions. These include SQLite ownership and round trips, document contracts, independent terrain raster and grading calculations, and window configuration. The `rust-package-commands` TypeScript file is a command helper, not a test suite. This result does not verify native or browser behavior.

The restarted `repo cargo` MCP call ended with `timed out awaiting tools/call after 300s`; no compiler output or test verdict was returned. Repository admission during the wait reported competing grants and limited memory headroom. The timeout alone does not establish a test failure.

A native CLI retry waited for launcher installation, then ran generated-source prerequisites and reclaimed 7.3 GiB. It exited 2 before compilation: `Repository Cargo cannot start natively` because the tool registry `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json` was unreadable or not trusted for `cargo`. No native test verdict was produced.

A live-workspace retry (`SEMIO_SOURCE_SNAPSHOT_MODE=off`) admitted the current registry and entered Cargo. The original `toolRegistry` refusal means the bounded registry read failed or its bytes were not a JSON object; a valid differing registry would have produced `registryChanged`. The earlier bytes were not preserved, so the exact cause cannot be established. The gate refreshed `gisterrain/Cargo.lock` and fetched missing crates. A 1536 MB, one-job inherited capacity grant started compilation in warm lane `pc54b6`. At the coordinator's request the run was interrupted (exit 130) due to host disk pressure, while compiling `semio-os-store-link-schema` and `semio-os-store-one-item-batch`; no test ran. Run custody: `20261210T025610041Z-12987-p9hbnk`; no lane was manually removed.

## Focused Release Test Route

The editor Cargo manifest declares integration target `history`, whose root-level test is exactly `history_operations_receive_under_mounted_copy_quanta`. The managed live-workspace route, when capacity permits, is:

```sh
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=release --parallelism=1 -- test --locked --offline --manifest-path '✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml' -p semio-s-artifact-gis-gisterrain-editor --test history history_operations_receive_under_mounted_copy_quanta -- --exact --nocapture
```

Confirm the result explicitly reports one test, because `--exact` can succeed with zero matches. The test itself is not profile-gated: it checks four tagged operations, cold decode equality, and retained receiving with the actual `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation` quantum and large stock. `assert_eq!` remains active in optimized builds. The repository maps release configuration to Cargo's release profile; prototype uses dev, with authored per-package optimizations. Release is a valid optimized native execution of that specified contract, not proof of identical prototype behavior: optimization, debug assertions, overflow behavior, and profile-dependent dependency code may differ. No build was run to establish either verdict.

Shared unit-cache reuse is conditional, not guaranteed by a release label or a similar package selection. The portable unit key binds toolchain, normalized rustc arguments, source closure, extern identities and relevant environment; admission revalidates source observations, and Cargo's fingerprints independently govern scheduling. The owner recipe and published source/receipt checks are separate. A verified matching release unit can be reused only when its required identity and dependency evidence match; source/configuration drift or missing outputs means a miss. See `portable-unit-key-audit.md` and `cargo-owned-lock-plan-memo-audit.md` for source locations and boundaries.

## History Integration Compile Repair

The native history target failed to compile because an integration test invoked private `Gis3dCommandJobFactory::new`. The fixture now invokes the public `ArtifactEditor::register_tool_job_factories` path using `ActionBus` and `ArtifactToolFactoryRegistry`, then checks every declared retained tool's registered concrete factory type and exact execution contract. The mounted receiving test and its quanta are unchanged. Static checks confirm the public reexports, registry return fields and trait signature. No build was started; native compilation and the test verdict remain outstanding.
