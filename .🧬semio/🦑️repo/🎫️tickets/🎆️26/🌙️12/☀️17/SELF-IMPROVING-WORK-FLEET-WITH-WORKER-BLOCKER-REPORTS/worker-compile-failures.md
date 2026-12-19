# Worker compile and resolve failures (native stage)

Logs: `/Users/Shared/semio-store/v1/origins/<origin>/ready-log-native-failed.txt`; blocker events: `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`. Reproduced on g1-server against the current tree with `cg.sh` (native cargo, nightly-2026-07-20, offline).

## Triage per blocker

| Blocker | Cause | State on the current tree | Action |
|---|---|---|---|
| g1-m18-175 (3 origins, m16 still confirming) | `semio-os-flow-host-read-authoring` in the worker's held snapshot depends on `semio-os-flow-host-authoring-plans`. That crate exists nowhere in this tree, in `HEAD` or in any `Cargo.toml`/`Cargo.lock` (`git ls-files` finds no path with it); the manifest here was last written Dec 17 12:28 and never declared it. | `cargo fetch --locked --manifest-path <repo-cli Cargo.toml>` exits 0. | Resolved as not reproducible on the shared tree. The snapshots `/Users/ueli/.l/3f08/c/<hash>` that carry the dangling dependency were cut from the worker's own diverged tree (m16 confirmed at 16:59, after the replica here had long been consistent). Nothing to change in manifests or lock: restoring a crate that was never part of the tree would invent it. |
| g1-m18-168 | Same dangling path dependency as 175 (`cargo fetch --locked` exit 101 is the manifest resolve failing, not lock drift). | `cargo fetch --locked` exit 0, lock consistent with manifests. | Resolved with 175. No lock regeneration needed (`repo dependencies lock` would only churn a lock that is correct). |
| g1-m15-77, g1-m15-73 (E0308) | `script-runtime/🦀️.rs` passed `&RuntimeStores<'_>` to `adoption::fleet_archive::acquire`/`install_download`, which expected `&Installation<'_>` for a moment: caller and callee were edited by a peer in two steps. | Callee signature is `pin: &version::RuntimeStores<'_>`; caller passes `stores`. They agree. | Source in flux, resolved by the peer's second step. |
| g1-m10-320 (E0599 `code` on `Option`) | Half-landed edit in `semio-framework-repo-prelaunch` seen by the m10 snapshot (11:16). | `semio-framework-repo-prelaunch` compiled in the release build here without errors. | Source in flux, resolved. |
| g1-m10-322 (`serde_core` build script) | Not a source error: `serde_core`'s build script is compiled through `semio-build-scheduler rustc` (the unit-cache wrapper) and the wrapper exits non-zero without any rustc diagnostic. The same machine logs `the unit cache is off ... withCompilerTemporaryOwnerV1 not found in module`, a torn TypeScript tree (the same family as `ready-role-sealed-fallback.md`). Plain rustc compiles `serde_core` here. | Not reproducible with plain cargo. | The native fallback already retries "a cached native compile that failed without a rustc error of the source" once with plain local rustc (`chain.retryNotice`); the retry did not apply on the compiler-lane path that m10 took. Left triaged as infrastructure, owner: the unit-cache wrapper (not touched here). |

## Release build of the install source

`cg.sh build --release -p semio-framework-repo-cli` (687 packages in the tree, load average 85-90 on this host, so about 15 crates per two minutes):

- First pass compiled `semio-framework-repo-prelaunch`, `semio-framework-repo-library-build-unit-planner`, the dashboard daemon wire and most repo libraries without error, then stopped at a live peer edit in `host-capacity/⌨️command/🏃️run/🦀️.rs` (written 17:02): `GatePolicy.plan` private (E0616) and `Request::reshaped` not found (E0599). `reshaped` exists in `decision/run/policy.rs`; the capacity agent is mid-change. This is exactly the failure class of this ticket and not something to patch from here (another agent's area).
- A second pass was started after the peer's write; its result is in the section "Final status" below.

## Why one half-landed peer edit breaks every worker

1. The replica copies every file write to all machines within about one second, with no atomicity across files: a change that needs files A, B and C is visible as A only for a moment, and a worker that cuts its source snapshot in that moment compiles an inconsistent tree.
2. Every worker stage starts from the live tree: the native stage, `repo:install` (promotion `current`) and the `cargo fetch --locked` of the dependency stage cut a held checkout from the worktree at the instant they start. Nothing says "this tree compiled once".
3. The only existing guards are for the TypeScript side (sealed code snapshots with the import fallback of `ready-role-sealed-fallback.md`, green store generations for the replica, green repo-binary receipts for adoption). Adoption needs matching contract digests (`incompatible` forces a build), so a worker whose checkout moved past the last receipt compiles the live tree and fails with the peer's half edit.
4. Failure is reported as a blocker per worker and per attempt (39x for one cause), which makes a transient look like a persistent fault.

## Proposed gate (not implemented here)

Principle: promote what compiled, adopt that when the live tree does not.

1. Source-green stamp. After any successful `cargo check`/`build` of the repo-cli workspace (every fleet cargo run already ends with the source digest of its held cut), the runner writes a signed receipt `source-green {sourceClosure, workspace, toolchain, checkedAtMs, publisher}` into the fleet store next to the green repo-binary receipts (same signing, same registry verification as `GreenReceiptV1`; schema-first, vectors, TS and Rust twin, Python oracle).
2. Stage rule. The native stage and `repo:install` first compile the live cut. When that fails with a source error (cause matches `causePattern` of the native-fallback schema, or an `E` code from rustc), the stage does not report a blocker and does not retry the live tree immediately. It takes the newest source-green cut (store blob, hash-verified) as its held checkout and compiles that, or, if the receipt carries the binary, adopts it. The live failure is recorded as one `source-in-flux` degrading event with the digest, not as a blocking blocker.
3. Quiescence. A worker cuts the live snapshot only after the replica reports no write for N seconds (the replica already knows its last-applied write time); this removes most torn cuts at no compile cost.
4. Blocker dedupe. A report whose first rustc error names a file whose mtime is younger than 10 minutes is merged into a per-crate `source-in-flux` blocker with a short lifetime, so one peer edit is one report.

Why not implemented now: step 1 and 2 touch the release pipeline, the green receipt schema and the store at the same time as other agents edit these modules, need a bun run plus a Rust twin run that cannot complete at load 85+, and step 4 is reporter code that is out of scope for this ticket. Step 3 is a one-line policy in the replica if its supervisor exposes the last write time; it should be the first increment.

## Final status

See the end of this file (appended after the final build).

### Result (17:20)

Second pass: all crates up to and including `semio-framework-repo-prelaunch`, `semio-framework-repo-library-build-unit-planner` and the dashboard wire compiled. The pass stops at one remaining error, `E0616: field plan of struct GatePolicy is private`, in `host-capacity/⌨️command/🏃️run/🦀️.rs` (peer edit at 17:02, 17+ minutes old; `GatePolicy.plan` is private in `🎫️gate/🚪️selection/🦀️.rs`; the `reshaped` error of pass one is already gone, so the peer is moving). The repo-cli crate itself (script-runtime E0308 site) has not been reached yet, so "the install source compiles" is NOT proven; the fix belongs to the capacity agent (make `plan` accessible through a method, or call a `GatePolicy` method). Rerun: `cg.sh build --release -p semio-framework-repo-cli` once that lands.

Blockers: g1-m18-175 and g1-m18-168 resolved (evidence above). g1-m15-77, g1-m15-73, g1-m10-320 triaged as source-in-flux (callee/caller agree; prelaunch compiles). g1-m10-322 triaged as unit-cache wrapper infrastructure.
