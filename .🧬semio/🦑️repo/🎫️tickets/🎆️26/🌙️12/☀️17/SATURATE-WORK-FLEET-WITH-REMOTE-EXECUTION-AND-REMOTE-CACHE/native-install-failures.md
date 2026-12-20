# Native install failures (m03, m07, m14, m15, m20, g1-server)

Paths relative to `🧰️framework/`. Times CET, 2026-12-17.

## Root causes

### 1. `Existing lease database required (reference c267f9ab)` on g1-server (and `repo tools setup all`)

- Fault record `.cache/f/faults/c267f9ab.log` names `ExistingResourceLeaseAbsentErrorV1` thrown by `acquireExistingSharedResourceLeaseV1`, so the earlier typed-error fix was in the running code and still did not help.
- Why the earlier fix could not work: the existing-only reader is entered inside an admitted command scope (`withExistingRepositoryStrictCommandLeasesV1` -> `withNativePlatformExistingImageReadV1(existingLeaseOnly)`). A refusal inside that scope is recorded in the failures of the process admission (`closedV1`, `🧭️routing/📥️invocation/🏃️process`), so every later admission is refused with `Original process admission closed - first failure: ...`. Catching the typed error in `preflight.ts` therefore only hid the type: the run still died (the boundary prints the recorded first failure). Catch-and-continue is impossible; the reader must not be entered at all when it cannot succeed.
- The actual missing database on g1-server: the image reader needs three lease databases: the directory admission, `native-fixed-image:<dir>` and the mapping lease `native-storage-mapping:<sha256(<dir>/m)>`. For the rust partition `.cache/b/r` the first two exist, the mapping lease never was published (checked with a probe script: `native-fixed-image:.cache/b/r` true, mapping false). A reader that finds one missing refuses.
- The same pattern sat in `repositoryFundedDarwinCompilerPresentV1` (`lstat` of the lane directory only), which gates the adopted-compiler path in the compile (`compiler/🟦️.ts`), `withRepositoryFundedCompilerPartitionV1`, `tools setup` (`🛠️setup.ts`) and the preflight.

Fix (probe first, never throw inside a scope):
- `🔨️modules/🏃️process/🔒️leases/🟦️.ts`: `existingResourceLeasesPublishedV1(directory,resources)` is a pure, side-effect free check that the admission database and every named resource database exist (re-exported by the `📦️packages/🟦️typescript/🔒️leases` barrel).
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts`: `nativeStorageMappingResourceV1(root)` (the resource name, previously private).
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts`: `nativePlatformExistingImageCustodyPublishedV1(leaseDirectory,directory)` = image guard + mapping resource of `<dir>/m`.
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts`: probes before the rust-image read; no custody published means "no compiler custody" (`required` still refuses with `Existing Darwin compiler custody required`). The try/catch on the typed error is removed (it could never work).
- `.../🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts`: `repositoryFundedDarwinCompilerPresentV1` is true only when the lane directory exists and the parent and child images have their lease databases, so compile, setup and partition callers never enter an adoption that must fail. A fresh machine (no lease databases at all) now installs; the writers create their databases on first use as before.
- Tests: `🔨️modules/🏃️process/🔒️leases/🧪️tests/🔭️published/🟦️.ts` (2 pass: nothing created by the probe, admission plus resource needed, file name oracle through `node:crypto`), `📥️preflight.test.ts` (rewritten test: probe called once with the lease directory and the rust directory, read never entered when unpublished; new test for `repositoryFundedDarwinCompilerPresentV1`; 5 pass).
- Pre-existing failures that are not from this change: `native dependencies checks before toolchain preparation` (another agent removed the `preflightExistingRepositoryCompilerV1` call from `🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts`; the test still demands it) and `📥️strict.test.ts` (it transpiles `requireExistingRepositoryCompilerV1` alone, which now delegates; stale).

### 2. `repo:install failed (101)` in the native compile fallback (m03, m07, m15, m20)

- Real error found in an earlier g1-server fallback run (`.cache/f/runs/20261217T155656129Z-90162-y3up89/output.log`): `error[E0599]: no method named iter found for struct Listing` in `🔗️graphql/🗄️fs-context/🚧️blocker-commands/🦀️.rs` (another agent's half-edited blockers refactor, fixed since 17:25). Exit 101 is cargo's code for any compile error.
- Root cause class: the fallback builds a frozen snapshot of the live tree; the tree is edited by dozens of agents and replicated live, so every transient compile break (scheduler identity refactor, blockers `Listing`, a stale `Cargo.lock` with dropped dependency edges that `--locked` refuses) fails the attempt and, on the worker, repeats every attempt until the tree compiles. The failure showed only `repo:install failed (101)` because the cargo tail was dropped; `nativeFallbackReasonV1` (previous pass) now appends the 2000 character tail, which reaches the workers with the delivery below.
- I also verified the full fallback command on the coordinator: `cargo build --release --locked --bins` first failed with `cannot update the lock file` (Cargo.lock lagged the manifests: dropped edges to `semio-plugin-decl-*`, `semio-framework-value`, `serde`, `semio-renderer-wgpu-agent-elements`); `cargo metadata --offline` rewrote it canonical (the snapshot settler `🏗️build/📸️checkout-snapshot/🔒️lock-settle` does this inside the frozen checkout for the real fallback). The build then compiled cleanly for 8 minutes under host load until I stopped it.
- After delivery the workers pass: m03, m15 and m20 report `ready`.

### 3. m14: `repository:command failed with exit code 1` (native 1/5)

Still open after this pass, see "Open".

## Delivery

Sealed snapshot `9c5b860e5be8fc63bed6e74e5837749481ae32f3e4dd6cb1656578981ee62b0e` (contains the lease probe, the preflight fix, the native fallback tail, 3875 files). `repo fleet mesh call <origin> adopt <digest>` then `restart-replica` on g1-m03, g1-m07, g1-m14, g1-m15, g1-m20 (m18 untouched).

| worker | adopt | restart-replica | `why-not-ready` after |
|---|---|---|---|
| g1-m03 | ok (3875 files) | ok | ready |
| g1-m15 | ok | ok | ready |
| g1-m20 | ok | ok | ready |
| g1-m07 | ok | ok | stage dependencies 3/5 (moved past native 1/5; the printed text is the last error of the old stage run) |
| g1-m14 | ok | ok | native 1/5, exit 1 (open) |

## Open
- g1-m14 `repository:command failed with exit code 1`.
- g1-m07 dependencies 3/5 still prints the old lease text; recheck after its stage run.
- g1-server `repo run repo-mcp:install` verification: see the final report of the agent (run `20261217T191427994Z-96158-wbli9z`).
