# Graph Service and Door Outages (2026-12-06 afternoon)

## 1. Captured runtime entry rejected the loader
- **Symptom:** every graph service start failed: `Internal error: Closed captured runtime entry command required`.
- **Cause:** the bun stdin loader of the source closure grew to 35249 bytes. The closure policy allows `maximumLoaderBytes` 65536, but `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json` capped `maximumLoaderBytes` and `Command.arguments.items.maxLength` at 32768.
- **Fix:** both are now 65536.
- **Guard:** `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🎟️loader-bound/{🟦️.ts,🐍️.py}`. It checks that the entry admits the closure bound and that both loaders keep 25 % headroom. Results: 3/3 pass, and the Python check prints ok.

## 2. Uncaptured provider require refused
- **Symptom:** the Cargo manifest check failed: `Uncaptured implementation require refused: …/🛠️repository-tooling/🔌️provider/🟦️.ts (required by 🧰️framework/🔨️modules/🏃️process/🔌️providers/🟦️.ts)`.
- **Cause:** a peer's bun loader change (14:41) now refuses computed requires whose targets were not captured. The `ComputedImportSites` row for `🔌️providers/🟦️.ts` declared no roots.
- **Fix:** declared the provider modules from `📚️library/🏃️process/🔌️providers/🔣️.json` as roots in `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json`. Promotion then succeeded (snapshot 2d5045b86e49).
- **Tests:** the authorizer sites tests pass 7/7. One closure sites test, `installed-dynamic`, still fails because of the peer's unfinished loader change.
- **Open:** the `styling-python` provider is not a root yet. Capturing it fails with `Declared private first-party package required: @semio-tech/ui-styling/builder/python/contract`. Commands that request that port will be refused until that package is declared for capture.

## 3. Edits reach commands only after promotion
Commands run on the last sealed snapshot. Contract fixes become active only after a successful promotion (`SEMIO_REPO_SEAL=promote`, or a landing). A fix that blocks promotion keeps the old, broken snapshot running.

## 4. The cargo-workspace provider pulled a test module and `ajv` into production
- **Symptom:** procedural build7 failed: `Concrete captured workspace path required: ".cache/…/node_modules/ajv/dist/ajv.js" (importer chain 🗂️workspaces/🦀️cargo/🧩️capabilities/🧪️tests/🟦️.ts <- 🏃️process/🦀️cargo-workspace/🔌️provider/🟦️.ts)`. The provider became a captured root (outage 2), and it statically imported the `🧪️tests` module, which uses the third-party `ajv`.
- **Fix:**
  - New production module `🗂️workspaces/🦀️cargo/🧩️capabilities/✅️contribution/🟦️.ts`. Its `runCargoCapabilityContributionChecks` uses the framework validator `validateJsonSchemaSubset` against the shared corpus.
  - The provider imports it.
  - The tests module keeps `ajv` only as the independent oracle: `runCargoCapabilityContributionOracleChecks` asserts that `ajv` and the framework validator give the same verdicts, then runs the production check. `🧪️tests/🔬️script-commands/🟦️.ts` runs the oracle.
- **Results:** oracle 7 laws and provider 5 laws pass. Promotion succeeded (snapshot 6f0e52a3fcf4).

## 5. Peer half-edits between 16:34 and 17:25
- **`memorySafetyActiveV1`:** while it was moved from `🪓️memory-safety` to `🌊️pressure`, it was first missing, then declared twice. During that time promotion was blocked and every command failed.
- **Loader transport switch:** at 16:37 the transport moved from `--eval` to a content-addressed `.loader.js` file. A snapshot cached before the switch failed with "Actual single evaluated immutable loader required". It recovered once the tree was promoted again.
- **`firstConflictStreamV1 is not defined`:** the resident graph service ran a snapshot that captured `👁️observation/🟨️.mjs` partway through an edit. Restarting the service on the same snapshot did not help; it needs a new promotion before the restart. `🐚️promote-then-run.sh` now does promote, then service restart, then the runs.
- **"Repository runtime registry handoff refused":** the seed launcher has the registry digest compiled in. A peer change to the registry broke every handoff. Fixed by reinstalling the seed: `bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh`.
- **Recommendation:** the native launcher should rebuild or reinstall the seed by itself when the registry digest drifts, rather than refusing every command host-wide.

## 6. Capacity self-deadlock of a nested run (2026-12-07 13:10 to 2026-12-08 02:20)

**Symptom.** `repo run semio-hub-procedural-component:component` (build12) held two admitted grants:
- the outer `run`, 4679 MB;
- the `component` target, up to 4720 MB.

Its inner cargo and nx steps then waited on the same managed budget, so nothing ran for about 13 h, at about 0 % CPU. Every other admission queued behind it, with negative spare:
- journeys `mount` r12;
- check-mcp5 cargo-orchestration;
- comp-run4.

The wait limit (300 s) was logged as passed, but nothing acted on it.

**Fix applied.** I killed the build12 process tree. The queued admissions were granted within seconds.

**Clean fix (framework).**
- An inner admission should draw from its ancestor's grant (a nested lease), not from the global budget.
- The capacity door should treat "every running holder is itself waiting for admission" as a deadlock. When it sees that, it should refuse the youngest waiter with exit 75, so the retry wrappers resubmit it.
- Passing the wait limit should escalate: cancel the waiter and report it, rather than keep logging "nothing changed".

## 7. Native `repo` stale against a changed cargo launcher contract (2026-12-08 03:20)

**Symptom.** Journeys r13 got through planning, then failed in the `typegen` / `generate` tasks of three packages:
- `framework-os-shell-rs`;
- `framework-actor-rs`;
- `ui-contract-rs`.

Each failed with "Repository Cargo ingress unavailable: the checkout contract or environment is not admitted". Every `repo cargo` call on the host failed the same way.

**Cause.** `⌨️command/🦀️cargo/🦀️.rs` admits a call only when the live `🏃️process/🦀️cargo/🚪️launcher/🧬️schema/🔣️.json` is byte-equal to the `CONTRACT` compiled into the binary. A peer changed that file at 03:20, and the installed native `~/.local/bin/repo` was built on Dec 6.

**Second blocker.** `🚀️launcher/📥️install/🐚️.sh` failed with "Owned bootstrap executable required". The installation schema's `launcherSeed.marker` changed on Dec 7 16:35 to `", seed, runtime "`. The Dec 6 seed at `~/.local/share/semio/launcher/bin/repo` prints the old `"seed (contract 1), runtime"` line, so the installer no longer recognised it as a replaceable seed.

**Fix applied.**
1. Moved the old seed aside to `repo.seed-20261206`, renamed, not deleted.
2. Reinstalled the seed: exit 0, launcher 1.1.0.
3. Rebuilding the native command through the seed with `repo run repo-mcp:install` (`🐚️native-repo-reinstall.sh`).

**Clean fixes (framework).**
- **Recognise seeds by a stable identity.** The installer should recognise its own seeds by an identity that never changes with the version text, for example a dedicated stable byte marker section. Then a marker text change cannot orphan installed seeds.
- **Rebuild on contract drift.** A native CLI whose compiled contract digest differs from the live one should rebuild itself (or hand off to the seed, which reads the contract at runtime) instead of refusing every cargo call with a generic text. The refusal should at least name the drifted file and the one command that repairs it.

## 8. Unknown placeholder in the resident host text (2026-12-08 04:15)

**Symptom.** `repo` commands that start the graph service failed with "Internal error: unknown-placeholder:resident.the-graph-service-runs-under-the-access:value3". This hit journeys r14 and the MCP agent's test runs.

**Cause.** A peer edit to `🏡️resident/🏗️composition/🌐️host/🟨️.mjs` passed `value3`, a German fallback folder name. The catalog key uses only `{value}` and `{value2}`, and the catalog requires both languages to carry the same placeholder set, so `value3` can never be valid.

**Fix applied.** Removed `value3` from the call. The catalog test now passes for this key. Two unrelated catalog failures from peers remain:
- `land.enoent-no-such-file-or-directory-open`, which reads the same in both languages;
- `cas.language-en-or-de-required`, which is unused.

**Clean fix (framework).** Placeholder sets are checked only at runtime, on the error path. A typed `sayBuildV1(key, values)` whose `values` type comes from the catalog key's placeholders would reject this edit in the typecheck. This needs `BuildTextKeyV1` mapped to a placeholder type.

## 9. Build text catalog test drift (2026-12-08 06:30)

`📚️library/🏗️build/📖️texts/🧪️tests/🟦️.ts` failed (1 pass, 2 fail) on catalog drift left by peers moving other owners' strings into the build catalog. Fixed:
- `📖️texts/🔣️.json`: removed the unused `cas.language-en-or-de-required`; gave real German text to `land.enoent-no-such-file-or-directory-open`, `revision.eisdir-illegal-operation-on-a-directory-read`, `revision.no-such-file-or-directory` and `incremental.cargo-metadata` (they were identical to English).
- `📖️texts/🧪️tests/🟦️.ts`: the usage scan now includes the new catalog clients `🤖️agent-clients` and `🧼️workspace-cleanup`; the `refuseBuildV1` key regex no longer reads a kind word (`"invalid"`) as a key when the key is a non-literal expression (`refuseBuildV1("invalid", refusal.kind, …)`).
- Result: 3 pass, 0 fail.

## 10. Graph service parked in `access(2)` on a TCC-protected checkout (2026-12-08 07:00 to 08:10)

**Symptom.** `repo service host start` stayed in `source.served` and, after 600 s, failed with "made no progress in phase source.served ... Candidates 5f31674a2d0f"; the watchdog then ended `repository:build` with exit 124. The started service (`service host run`) sat at 0 % CPU with only the lease database open and no child, no socket and no lease row, so no capacity, lease or network wait explained it. The `source.served` text is only the client's last profile mark; it does not locate the hang.

**Method.** The sealed service snapshot is a copy of the live code, so temporary trace lines were written (through a plain `node:fs` import; a bare `require` fails the promotion's built-in import coverage gate) and promoted with `SEMIO_REPO_SEAL=promote repo scheduler status`. Each round halved the path:
`runHostServiceCommandV1` > `withRepositoryResidentWatcherV1` > `withRepositoryCacheStoreV1("tools")` > `openRepositoryCachePartitionV1("leases")` > `openPersistentNativeImageBodyV1` > the shared `native-fixed-image:.cache/b/l` lease (granted in 4 ms) > `applyNativeImageVolumeSilenceV1(".cache/b/l/m", "open")`. A `sample` of the service showed the main thread blocked in the kernel in `access` (libsystem_kernel), reached from `accessSync` in `observeNativeImageVolumeSilenceV1`. All traces were removed afterwards.

**Cause.** `observeNativeImageVolumeSilenceV1` asked `accessSync(serviceDirectory, R_OK|W_OK|X_OK)`. On this host `access(R_OK|W_OK)` of anything below `~/Documents` or `~/Desktop` blocks in the kernel, while `stat`, `open`, `ls` and `access(X_OK)` answer at once (`test -r CLAUDE.md` times out, `test -r /etc/hosts` does not). The user's `tccd` (pid 58626) is parked in `CFUserNotificationReceiveResponse`: a macOS file access consent dialog is pending, and the blocking call queues behind it. A synchronous system call cannot be cancelled, aborted or timed out by the process, so the whole service froze with its event loop idle; the same wedge shows as `U` state processes (a `git ls-files` and the replica supervisor).

**Fix (code).** `🍎️image/🤫️silence/🟦️.ts` no longer calls `access`. Writability is derived from the owner and mode bits of the lstat it already holds (`permitsRwxV1`), which is the only fact the policy needs (a directory the user cannot write refuses as `foreign-service-directory`). A new test, `observation derives writability from mode bits and never calls the access system call`, covers the 0o700 and 0o500 cases and asserts that the module source contains no `access(` call. Silence suite: 8 pass, 0 fail (`SEMIO_TEST_ARTIFACT_DIR` must be set for the older race test). After promotion the service started (pid 75558, `The repo graph service is running`).

**Host action still needed from the user.** The pending dialog ("repo/bun would like to access files in your Documents folder") must be answered with Allow once; it cannot be answered from an agent session. Until then any other synchronous `access`/TCC-checked call below `~/Documents` can park a process the same way (the replica supervisor and a `git ls-files` were already stuck).

**Clean fixes (framework).**
- Forbid `access`, `accessSync`, `existsSync` on protected roots in framework code through a guard test (`R_OK`/`W_OK` probing is a consent trigger); use `lstat` plus mode bits.
- Run the consent probe (`probeConsentV1`) as the first thing every door does and refuse early with a typed row, instead of discovering the dialog inside a synchronous call deep in storage open.
- Give the client a service-side progress marker per boot stage, so "no progress in phase source.served" names the real stage (`image-open`, `silence`) instead of the last client mark.
- Root `package.json` vanished for minutes at 08:05 (the replica daemon replacing it); `repo` then answers "No repository found" until it is back.

## 11. Mass file loss in plugins at 08:05 (2026-12-08 08:35)

**Symptom.** Journeys r17 failed in the graph load: `Build owner manifest absent: ✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.toml (required by @semio-tech/framework-os-dev; stale owner …)`. The declared repair `repo ./📜️script.ts verify build-owners sync` refused too, because the taxonomy names missing generator outputs (`external-step-assets`, `report-actor-network`) and a missing `spatial-kernel-session-bindings` project.

**Finding.** At about 08:05 the working tree lost most tracked files of several plugins. Only `node_modules` symlinks were left behind:

| Plugin | Tracked in HEAD | Files left |
|---|---|---|
| `📐️cad` | 1304 | 0 |
| `🕸️dag` | 308 | 2 |
| `🗒️note` | 895 | 24 |
| `📸️remodel` | 1763 | 22 |
| `📜️imperative` | 358 | 1 |
| `🗄️stdio` | 30775 | about 11870 |

`📋️build-owners.json` has 1588 of 5395 rows whose manifest is gone. `🌀️procedural` is intact (2350 of 2350). The replica reports `converged` at the same time, so the loss is fleet-wide, not local. No ticket on 12-07 or 12-08 records a deliberate removal. By 08:33 the counts were rising again (stdio, note and remodel together from 11916 to 12071), which looks like re-materialisation.

**Action.** No restore from here: `git checkout`/`restore` are forbidden, and writing HEAD content back would fight the replica and any deliberate peer move. The file counts are being watched until they settle, and journeys reruns after that.

**Clean fixes (framework).**
- The replica should refuse to converge a deletion of more than N tracked files per second, or of a whole owner subtree, without an explicit deletion intent (a journal row from `repo` naming the move). It should quarantine such a deletion instead of replicating it.
- `verify build-owners sync` should be able to drop rows of vanished manifests even when unrelated taxonomy checks fail. Its scope is the registry, not generator contracts.

Recovered: by 08:55 every affected plugin matched HEAD again (cad 1304, dag 308, note 895, remodel 1763, imperative 358, stdio 30776). The loss lasted about 50 minutes and healed without intervention.
