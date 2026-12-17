# Readiness Activation And CAS Volume

`running.json` recorded repo-mcp stage 72240 launched under readiness digest `0714544728e6`; a direct reimplementation of `readyModuleCodeV1` over the live directory yielded `942cbc5a966d` at inspection. The stage record proves the stage was launched under a different digest, not which code the current supervisor loaded. Its exit receipt was absent at inspection. The supported readiness control is `.cache/f/ready/cancel`, which applies to whichever stage is in flight and is not an exact PID-bound request; writing it after a stage changes risks cancelling a different run. The watchdog also restarts older stages only under its documented stale/quiet or stale/waiting conditions, and can adopt a running stage across supervisor restarts. No cancellation was made.

A read-only repo-tool invocation observed installed contract mismatch and live-loader failure caused by the absent `casVolumeImageV1`; it served stored generation `ea3946b876ad`. An existing background reinstall was already reported. The on-disk CAS schema is plain directory only; the old image compaction and gate modules disappeared concurrently during this investigation. Two remaining image-only tests were removed. The actual CAS store now applies the existing plain-directory root check: a file or symlink is refused. The existing independent-oracle directory-meter suite passed five tests with 29 assertions. No build or explicit promotion was started.

To compute the current live readiness source digest, from the workspace run `repo tools exec --light bun -- -e 'import {readyModuleCodeV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts"; console.log(readyModuleCodeV1())'`. The digest is a sorted SHA-256 over relative names, byte lengths and bytes of `.ts`, `.json`, `.mjs` under that directory, excluding test directories. An input source digest does not prove which version a live supervisor has loaded.


## Readiness import and directory migration follow-up

The active pinned Bun import initially failed at the image-maintenance dependency of partition opening. Removed stale image refresh, elastic-image re-open and image reserve calls from the opening boundary. The original verified store identity proof/rebind and its race check had been overwritten; restored it narrowly from the surviving 1797459560200 source, including reader and maintenance call sites. Readiness no longer imports the obsolete image-grow runtime merely to render its message, and the readiness disk guard no longer enumerates image shards. The host reserve uses the authored machine reserve and floor rather than the removed shard floor.

The import still fails before digest calculation: host-capacity imports native storage stale/backend registry, which loads the mounted-image cleanup/shard/availability chain, and availability dereferences the removed ImageProtocol reclaim schema. The directory migration remains incomplete in backend registration, opening, cache-GC and readiness image guard/doctor branches. No schema defaults or image operations were restored. Identity test import was also blocked by the same removed image schema (initially image reserve); no test pass is claimed on this cut. No heavy build or activation was started.


## Directory backend and existing-only open

The backend schema and composition root now select and bind the directory partition across Darwin, Linux and Windows; the language-neutral selection corpus and independent Python oracle pass (4 tests, 73 assertions). Restored cache-store identity tests pass (3 tests, 18 assertions). Pinned Bun readiness import succeeded at digest 9935f47aa436 at that source cut; later edits change that digest, so recalculate at activation.

A separate fixed-directory existing-only open retains the shared issued lease and checks the published receipt, anchor, mapping and root, refusing absent, pending or inactive state without boot healing, recovery, provisioning or activation. A real-control test with language-neutral cases and a SQLite expectation was added. Direct execution reached the lease but the ticket-generated artifact path exceeded the 256-byte path rule, so it did not complete; the repo-managed test was cancelled while the primary sealed promotion was active and must be rerun under its governed short test-artifact directory. No successful existing-owner custody test or live supervisor adoption is claimed yet.

The readiness directory guard suite also passes: 16 tests, 133 assertions, including independent Python models. The obsolete shard-specific test was replaced by the directory path behavior.


## Live backing adoption boundary

Read-only inspection found the live graph and diagnostics cache directories contain unmounted fixed.dmg files and empty mounts without receipts. The lease and tools partitions contain mounted fixed.dmg backings and published receipts; their mount roots contain live entries. The directory-only backend does not recognize fixed.dmg as its fixed.dir anchor and deliberately cannot adopt these as directory partitions. Existing cache reset supports only recomputable graph/nx/rust/products/dependencies and first opens the lease partition, so it cannot establish a safe transition of the old lease/tool backings. No backing, mount or holder was changed. Activation on this host requires a separately governed quiescent machine-state transition; a fresh machine with directory partitions avoids this pre-existing backing conflict.


The authored alternate is an explicit absolute, short SEMIO_MACHINE_STATE_DIRECTORY. machineStateResolveV1 retains it, machinePathV1 relocates checkout .cache/.nx into it, and machineStateIdentityV1 distinguishes services by it; it must be propagated to the entire new supervisor and children. This creates a cold independent state and has not been exercised. The Darwin machine-path image guard retains a bare-mount check, so normal birth must be tested before treating this as a proven launch path. No new state or image was created by this inspection.


## Default directory-state namespace audit

The current auto placement regards checkout .cache/b as provisioned and, when its old Bun probe succeeds, leaves state there. This necessarily routes the default launcher to the old fixed.dmg lease partition even though directory storage expects fixed.dir. Explicit SEMIO_MACHINE_STATE_DIRECTORY remaps both .cache and .nx and is propagated by the TS build door, but setting a default only in that door is too late: the native CLI launcher resolves its pinned runtime with Rust machine_state::path first. A separate early MJS resolver also uses the shared schema.

A coherent zero-touch change would declare one stable directory-state namespace in the machine-state schema, select it on every platform before runtime lookup unless an explicit state directory was supplied, ensure Rust/MJS/TS routing and service identity agree, and pass the resolved declaration to every child and supervisor. The neutral routing and choice fixtures and Rust/Python parity must cover cold launch, explicit override, snapshots and identity; the central capacity warden must remain shared. This is a new canonical directory namespace, not a transfer or manipulation of the active mounted images. The alternate-state launch is still unproven, and Darwin's pre-birth bare-mount guard is a separate possible blocker. No source was changed as part of this audit.


## Native launcher registry handoff

The full native frontend verifies the checkout registry and hands its digest to the retained seed at ~/.local/share/semio/launcher/bin/repo; the native version fast path does not exercise that handoff. The installed seed contains the short generic handoff refusal seen in the alternate-state run, while current authored seed prints a longer diagnostic and embeds a canonical authority SHA-256. The current live registry hashes to 9800262776ad6e2e45596eddf7e9212ee7fb54c42a6ce376e14a3f91dac8f75d and its current canonical authority hashes to ae3375d6f361a0dc9ba973da161f73579c044b5052e05acce4ed6de38ae3a1e7; the installed seed contains neither digest. This establishes that the retained seed is old, although raw binary inspection alone cannot distinguish every individual rejection cause.

The supported launcher bootstrap (launcher/📥️install/🐚️.sh via native bootstrap) compiles the small current seed with the exact canonical authority, probes it, and atomically replaces an owned seed. The source already supplies the desired authority validation, so no weakening or speculative source edit was made. No installer or other build was launched during the main operation.


## Cold alternate-state bootstrap

Pinned runtime candidate discovery was verified to find the existing user Bun with a missing alternate state; the ENOENT arose later in prepareBootstrapWorkspaceV1 when a shared checkout node_modules symlink still named the verified checkout dependency generation and realpathSync was called on the absent new namespace. The workspace bootstrap now walks namespace ancestors with lstat, accepts only a missing component as absent, refuses symlinks/non-directories, verifies and retains the exact existing checkout generation when the alternate namespace is absent, and rechecks the original endpoint identity before retention or removal. It never removes another state's live link.

Read-only checks on the live checkout passed for a missing alternate state and refusal of a symlink ancestor. The focused managed-link fixture was expanded with a neutral absent/symlink corpus and SQLite comparison. Its direct execution under this ticket's generated root fails the independent 256-character path constraint before the regression cases; rerun through the repo-managed short test root after the active build. No launcher install or heavy operation was started.
