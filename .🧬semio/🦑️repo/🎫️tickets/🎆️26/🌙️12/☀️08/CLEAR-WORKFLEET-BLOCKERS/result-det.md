# DET: one guarded detach port (result)

## Done
- **Port** `🧰️framework/🔨️modules/🏃️process/💿️image-detach/` (schema `🧬️schema/🔣️.json`, TS `🟦️.ts`, Rust crate `semio-framework-image-detach` `🦀️.rs`, generated standalone node copy `🟨️.mjs`, shared vectors `🧪️tests/🔣️.json`, Python oracle `🧪️tests/🐍️.py`).
  - Re-reads `hdiutil info -plist` before every polite and every forced detach; refuses unless the mount (or an own-attach device, reduced to its whole disk) still maps to exactly the expected image.
  - Force modes never, unheld (lsof holders), always, direct. Volume-unmount twin guarded by the mount table. Bilingual refusals en/de.
  - Protected list `cas-volume` in the schema (images `cas.sparsebundle`, `cas.dmg`, `cas.migrating.sparsebundle`, mounts `cas`, `cas.next`, below `.cache/semio`). Only an owner capability issued by the CAS volume modules detaches it.
- **Routed callers (TS)**: native attach (siblings, stranded, detachDeadOwner = the authorizer-compiler path), reclaim, grow, `🔁️detach`, shard, geometry `forceDetach`, cleanup command (stranded + retire + sealed-spawn deactivate), publication owner (sealed spawn), heal detacher, kick, incremental runner, fixed-images, mesh gate, CAS volume + compact (owner), orphan-images, fleet-collect leaked-images, slice-lab, checkout-snapshot volume, sandbox guarded detach, reclaim-test cleanups (helper `🧪️tests/🧰️helper`).
- **Routed (Rust)**: kick, doctor (ports, grow, probes, journal; trait `DiskImages::detach(image, device, force, cancelled)`), sandbox reclaim twin.
- **Orphan sweep bug**: scope was `<root>/.cache`; with root = home the CAS bundle was in scope. Now `.cache/b`, protected images never in scope.
- **Mesh gate / fixed-images**: import only their own `🛡️detach/🟨️.mjs` (node:* only); a law test checks both copies equal the build of the port.
- **Law test** `💿️image-detach/🧪️tests/🛡️law/🟦️.ts`: fails on any file outside the port that spells a detach/eject/unmount argument list next to a disk-image tool (tests only when a process-start call carries the word); restricts `issueProtectedImageOwnerV1(` to the schema's modules; checks the standalone copies.

## Verified-by
- Port TS 15/15 (vectors vs Python oracle, plistlib and `plutil` for the plist reader, reused device, CAS disk30, listing names CAS, forged owner, 3000-round property test). Rust 9/9.
- `repo cargo check --lib --tests` green: repo-cli, repo-doctor, agent-sessions, unit-hashes-kick, image-detach.
- bun: attach 15, `🔁️detach` 16, orphan-images 7, fleet-collect 43, fixed-images 13, mesh 32/33 (one real-sshd test fails on this host), cleanup 3, slice-lab 25, checkout-snapshot 10/11 (the real-volume test hits EACCES writing into the mounted volume before any detach), CAS volume tests (first real-volume test hits its 5 s default under load), reclaim real-image tests 5/5, sandbox guarded-detach 9/9.
- Real ASIF and sparse images detach correctly through the port.

## Not done
- Law test is red on: `📸️checkout-snapshot` tests, ~15 test files with real-process cleanups (`🧪️tests` of kick, shard, growth, sparse, receiver, budget reservation, nx funded, dashboard-execution, cluster, sidecar, image-slack, platform bootstrap, handoff), budget reset maintenance (`♻️reset`), and the Rust twins not yet routed: gc-once/image-shards `lifecycle_command`, native-image attach/grow/growth, doctor grow test fixtures. The storage/shard schema argument entries (`detachArguments`, `forceDetachArguments`) are still present.
- Rust compile of sandbox reclaim twin is covered through agent-sessions (green); image-shards and gc-once untouched.
- A dedicated named TS test for "disk30 is the CAS bundle" through `detachDeadOwnerNativeImageV1` exists as the reused-device case; no separate disk30-labelled test.

## INSTALL REQUEST (flight 86)
- New module `💿️image-detach` (incl. generated `🟨️.mjs` and the two `🛡️detach/🟨️.mjs` copies), root `Cargo.toml` member + `Cargo.lock`, new dependency in repo-cli, repo-doctor, agent-sessions, unit-hashes-kick.
- All routed files above. The authorizer source closure changed, so the authorizer digests change: the install must recompile the authorizers.
- Rust crates above need rebuilding.

## Round 3 (law test green)

Done
- Law test 4/4 green (no source or test file outside the port calls a detach, eject or unmount tool; owner issuer, standalone copies, direct-call reader).
- Routed: cleanup command (stranded and sealed-spawn deactivate through `guardedImageDetachArgumentsV1`), 13 test files through `detachTestMountV1`/`detachTestImageV1` (new `detachTestMountV1` in the helper), CAS volume test cleanups, Rust image-shards (`detach_layout`, `World::detach`), gc-once, lane growth, native-image shard growth.
- Volume unmount twin got `byDevice` (TS) / `by_device` (Rust) so the kick unmounts by the sibling volume device; kick test fakes answer the mount table.
- Schema entries removed: shard `detachProgram/detachArguments/forceDetachArguments` (TS and Rust twin), storage `availability.forceDetachArguments` and `nativeImageForceDetachArgumentsV1`, refresh mechanism now `{escalation:"volume-unmount"}`, kick `unmountArguments/forceUnmountArguments`.
- Reclaim corpus: after the forced unmount the device is gone, so the last guarded detach is correctly skipped (fixture updated).
- CAS volume real-volume tests: explicit 600000 ms budget instead of the 5 s default; cleanup via helper.

Verified-by
- bun: image-detach 15/0, kick 12/0, reclaim 41/0, shard 32/0, growth 13/0, attach 15/0, detach 16/0, sparse 7/0, bootstrap 3/0, receiver 6/0 and 2/0, reservation 2/0, markers 1/0, sidecar 9/0, CAS real elastic volume 1/0.
- cargo test: image-detach 9/0, shard-growth 8/0, gc-once 2/0, image-shards 24/2 (see below).

Not-done
- checkout-snapshot real-volume test: EACCES is a product defect, not test setup. `diskutil image attach --mountOptions owners` mounts the fresh volume root as root:wheel 755, so the user cannot write markers or the `o` base (reproduced by hand; without `owners` the root is writable). Needs a decision on the owners policy for the overlay volume.
- image-shards cargo: 2 reds from concurrent edits of other lanes (TS shard schema gained `hostFreeReservePercent` and Rust twin lacks it; Protocol differs on windows/linux caps).
- Reds not from this lane: image-slack decision tests ("serving" reason), funded and signed-fleet suites (sandbox ENOENT / action result), stage test timeout.
- Install request unchanged, plus: image-shards and shard-growth now depend on `semio-framework-image-detach`.

## Round 4

Done
- Overlay volume ownership (schema-first): the policy `create` entry (`hdiutil create -format UDSP -fs APFS -uid -gid -srcfolder <seed>`) replaces `diskutil image create ... ASIF`. `diskutil` has no owner option; only `hdiutil create` sets the root owner. The seed folder carries the marker files, so the event daemon never creates its own root-only `.fseventsd` first (that race was the second EACCES cause). Image name is now `.lv.sparseimage` (policy and the disk-watermark backing path). The real-volume test now asserts the attached root's uid equals the caller and passes with no test-side workaround; fake-run tests updated for the `create` command.
  - Consequence: a live `~/.lv.asif` from earlier runs is no longer used; a new `.lv.sparseimage` volume is created on first use.
- CAS volume tests: 600000 ms budgets reverted. Measured: `hdiutil create` of the real image takes 1 to 8 s under load (the 512 GiB size is not the cost). Split: a fake test pins the policy-maximum create arguments; the single real smoke test uses a 1 GiB volume with a 30 s bound; the migration real test runs at the default budget.
- image-shards parity: the Rust schema definitions Protocol and Rule are now the TS ones (hostFreeReservePercent, darwin-only caps and lifecycle, symbolic program resolved in `resolved_program`); platform_key is darwin only; vectors for linux and win32 now say capped/unsupported as TS does. Both definition tests and the verdict test pass (26/0).

Verified-by
- cargo test: image-shards 26/0, agent-sessions 3/0, kick 0 tests, doctor crate 8/1, repo-cli 226 tests with 4+ reds listed below. bun: volume 11/0, CAS volume 17/0, law 4/0, image-detach 15/0.

Not-done (reds not from this lane)
- doctor `reports_and_renderings_match_the_typescript_oracle`: TS renders "run: repo doctor ..." where Rust renders "ask the owner: ... (inspect: repo doctor)".
- repo-cli: `hooks::a_run_that_failed_only_on_waiting_units...` (retryable memory refusal), `entrypoint::every_verb_accepts_the_language_flag` and `workspace_commands_match_neutral_vectors` (verb fixture), `doctor::probes::storage_tests::receipts_...` (`df` probe timed out at 5 s under load 69, hostFreeBytes 0).


## Round 5 (tempfail, growthNeeded, typecheck, busy cleanup, exit 19)

- Tempfail/hooks: the Rust admission broker emits `[parent-memory]` (exit 75, retryable) and `[parent-memory-final]` (exit 78, final), so the fixture was right and both twins follow. Admission schema bounds gained `parentMemoryTag` and `parentMemoryFinalTag`; TS `failureLineV1` and Rust hooks `failure_line` apply them (final tag wins, retryable tags count as waiting). `tempfail.json`: new rows kept, pauses restored to the schema (5/10/20/30 s), `growthWaitMilliseconds` and `reasons` restored. Verified: repo-cli hooks 6/0, diagnostics 5/0, refused-unit 16/0, sidecar crashes 5/0.
- growthNeeded: removed from the admission schema (no reader anywhere); digest now 85301744..., Cargo.toml says 5a20797e... (restamped by m14), owner decision open (coordination line DET 04:4x).
- image-detach typecheck (lines 239/247): `verdictOf` typed as `Generator<{ op: "table" }, ReturnType<typeof planVolumeUnmountV1>, unknown>`; single-file `repo typecheck --local` passes.
- Busy cleanup: schema `busyPattern`, `busyAttempts` 5, `busyPauseMilliseconds` 2000; `isBusyDetachFailureV1`; `guardedImageDetachArgumentsV1({..., force})`; the native cleanup command retries a busy deactivation and then forces. Test with the Python oracle (port tests 16/0), cleanup tests 8/0, native-build 42 pass 2 fail with no busy line. No Rust twin (TS-only consumer).
- Exit 19: fixture fake cargo, expected; the two reds come from an uncommitted process-routing change closing the owner after the expected failure; routed to its author.
- INSTALL REQUEST additions: image-detach module and root Cargo.toml member plus Cargo.lock; new dependencies in repo-cli, repo-doctor, agent-sessions, unit-hashes-kick, image-shards, shard-growth; overlay image name `.lv.sparseimage`; admission schema (tag bounds) and hooks `failure_line` change the authorizer source closure.

## Rounds 6 to 9 (boot entry)

- Gate install: `gateClosureV1` (import closure, JSON excluded, cycle-safe) and staged atomic `putCompanionsV1`; oracle test with `Bun.build` metafile.
- Boot-entry tests split by concern (main, gate, native, liveness, real-module); `linkModule` instead of copying; watchdog and graceful reload are pure (`watchdogVerdictV1`, `gracefulReloadV1`) with clock/receipt vectors in the shared fixture, real worker/shim tests remain smoke tests.
- Round 9 ports: `maintainEntryV1({install})` with `EntryInstallPortV1` (default `spawnEntryInstallV1`), `installV1({selfTest})`, Rust `maintain_with(InstallPort)` and `spawn_install`; the seal already took `digestOf`. Logic tests inject `inProcessInstallV1` and a constant `digestOf`; the third real-module test stays the one smoke test with real spawn, self-test and digest.
- Timings (five parallel bun processes, load about 45): liveness 18 s, gate 29 s, native 37 s, main 41 s, real-module 41 s; wall 41 s. History: 358 s, 87 s, 41 s.
- Install closure for flight 87: entry `🟨️.mjs`, `🟨️.d.mts`, `🟦️.ts`, `🦀️.rs`, `🧬️schema/🔣️.json`, `🧪️tests/🧫️fixtures/🔣️.json`.
- Open: `🟨️.d.mts` lacks declarations of `nativePromotionProofV1`, `nativePromotionHoldsV1`, `promoteNativeV1`, `nativeUpgradeHoldV1`, `rebaseliningV1` (missing at HEAD, another lane); typecheck of `🐕️liveness.ts` reports them.
- Declarations: five promotion/hold declarations added (hold reason keeps its literal union; the native test validates fixture rows through holdReasonV1) to the entry 🟨️.d.mts; entry tests typecheck 0 errors; the real-module tests copy the module once per run into a snapshot.
- Self-heal of dead gates: gateClosureMissingV1 and healGateV1 in the entry, used by the daemon gate watch; one copy of the gate closure in the mesh module, installed beside boot.mjs as a companion; heal test in gate.ts; declarations for five more entry exports.
