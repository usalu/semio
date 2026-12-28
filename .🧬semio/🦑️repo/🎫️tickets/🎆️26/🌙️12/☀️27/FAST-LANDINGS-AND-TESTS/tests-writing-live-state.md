# 🧯️ Tests that can write into the live checkout's `.cache`

Read-only code reading on 2026-12-27. No test, `repo` command or mutating git command was run. Paths: `L/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`, `M` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts`.

## 0. Correction of the premise
`repo test-file` does **not** hand `SEMIO_MACHINE_STATE_DIRECTORY` to a plain test: `childScrub` removes it (`L/🏗️build/🔬️test-file/🔣️.json:223`, `🏃️run/🟦️.ts:43-45`; the snapshot `~/.l/3f08/s/repo` has the same rule). What it does not remove is `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`. That variable alone redirects `.cache/b/{l,c,r,t,d,p}` of **any** root (temp folders too) to live. `.cache/b/p/fixed.dir` is under `.cache/b/p`, so this is the route that emptied it.

## 1. When the environment beats the folder passed in
`machinePathV1` (M:41-45) -> `machineResolvedPathV1` (M:105-113), in this order:
- **A. Live root** (M:36-39, M:106; prefixes in `🧬️schema/🔣️.json`): `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` absolute and normalized, and the joined segments are at or below `.cache/b/l|c|r|t|d|p` -> `root` is replaced by live, whatever it was. `.cache/b/g|s|o|n`, `.cache/f` and the rest are not affected.
- **B. State directory** (M:19-22, M:107-112): `SEMIO_MACHINE_STATE_DIRECTORY` absolute, at most 120 characters -> every `.cache/...` and `.nx/...` moves there, unless the root is that directory, has it as its `.cache`, or lies **inside** it. A longer value is silently no declaration.

Sibling routes with their own environment reading:
- `repositoryShortRootV1` (`L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🏠️short-root.ts:9-12`): LIVE_ROOT replaces the workspace for `short-root` partitions.
- `rustPartitionPlacementV1` (`.../📂️paths/📍️placement.ts`): with `SEMIO_RUST_PARTITION_DIRECTORY` plus state directory set, the rust partition ignores the workspace completely.
- `machineStateDeclareV1`/`ResolveV1` (M:167, M:215): only fill an empty declaration (protected, unprovisioned checkouts; default is under `~/Library/Caches`, not live).
- Mesh `🟨️.mjs:365-369` spells the origin-key path with the state directory itself.

### Who sets the variables
| Run | Test process sees B (live state) | Sees A (live root) |
|---|---|---|
| `repo test-file` from live, plain/vitest/provided/suite TS file | no (scrubbed) | only if inherited |
| `repo test-file` from a snapshot lane | no (scrubbed) | **yes** |
| `test-file` modes `cargo`, `case`, and suites with a `run` launch | yes if declared | yes if inherited |
| `test-file` mode `oracle` (`🏃️run/🟦️.ts:118`, unscrubbed) | yes if declared | yes |
| `repo run <project>:test` from a snapshot (suite runner, no scrub) | **yes** | **yes** |
| `repo stage test`, landing gates (`🎭️stage-run/🟦️.ts:343-350`; `🔬️gates/🟦️.ts` `landTestFilesV1` `holdEnvironmentV1`) | sets B=live, scrubbed again for plain files | only if the calling `repo` had it (the overlay has no receipt) |
| Fleet checkout-test worker with overlay (`🔬️checkout-test/👷️worker`) | sets the worker's own live state, scrubbed by test-file | inherited from the worker's environment (not traced) |
| Retained Rust worker (`🚚️transport/👷️worker.ts`) | scrubbed | scrubbed |

Binding in a snapshot: `📸️snapshot/🧷️origin/🟨️.mjs` `snapshotViewBindingV1` sets **both** LIVE_ROOT and state=`<live>/.cache`; the door adopts it (`🚪️door/📜️script.ts:22`).

### Two protections that already exist, and their limits
- **Scratch preload** (`bunfig.toml [test]`, `🧪️testing/🟨️bun/🧹️scratch`, `🧹️scratch/🟦️.ts:30-33,54-62`): `TMPDIR` becomes `<checkout>/.cache/scratch/...`. Under B that is inside the state directory, so `tmpdir()` roots keep their own state. It does nothing against A, nor for roots from `SEMIO_TEST_ARTIFACT_DIR` or elsewhere, nor for vitest/python.
- **Fence preload** (`📦️budget/🚧️fence/🟦️.ts`): refuses live store paths only where code calls `requireMaterializedPathV1` (lease APIs, `repositoryCacheControlDirectoryV1`). Raw `fs` writes and `repositoryPartitionBaseDirectoryV1`/`repositoryCachePartitionRootDataV1` results pass.

## 2. Test files, riskiest first
### Under A (any `test-file` run from a snapshot; no state directory needed)
1. `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-independent-fit.test.ts:18` -> `repositoryPartitionBaseDirectoryV1(temp,"dependencies")` -> `machinePathV1` (`📦️budget/🟦️.ts:85-89`); `writeFileSync(<live>/.cache/b/d/image.json,{maximumPhysicalBytes:67108864})`. **Overwrites the live dependencies image receipt** only when live has none: its first row reads the live receipt and fails before the writing row (proven in a scratch copy, `test-state-guard-proof.py`). Cleanup removes only the temp root.
2. `L/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts:67-68` -> `repositoryCachePartitionRootV1(temp,"rust")`; mkdir and receipt write into live `.cache/b/r/m/cargo/lock` (may attach the live image first). No protection.
3. `L/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts:13-15` -> `repositoryCachePartitionRootV1(owner,"rust")`, mkdir below live `.cache/b/r/m`, then the Cargo lock adapter works there. It deletes only the state directory variable.
4. `L/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts` (the incident, `.cache/b/p`): **now guarded** in the working tree (`strayStateV1`, lines 21-35, refuses to start).
5. Fail-closed, refused by the fence at `repositoryCacheControlDirectoryV1` (`.cache/b/c`) when the preload runs, else they create directories and take leases on live `.cache/b/l`: `L/🏗️build/🕸️graph/🧮️derived-nodes/🎯️task-state/🧪️tests/lease-admission.test.ts:21-23`, `L/🏗️build/🧭️invocation/🏃️run/🧪️tests/recording-admission.test.ts:23-25`, `L/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/🤲️reader/🧪️tests/lease-admission.test.ts:25-28`.

Looked at and not hit: `host-share.test.ts` and `🕸️graph` budget test (private repository, which deletes LIVE_ROOT, `🧫️private-repository/🟦️.ts:48`); `📦️budget/🧪️tests/🟦️.ts` (writes use plain `join`); `🧭️generation-consumers` (declares its own state directory, which wins); `cas`, `observation/reuse`, `serve`, `ticket-build`, `.nx` tests (prefixes A does not share).

### Under B (state = live and the temp root is not inside it)
Needs a run that keeps B **and** a root outside `<live>/.cache` (artifact directory outside it, preload off or not loaded). With the preload, `tmpdir()` roots are safe. Writers that would then hit live, unprotected (they neither delete nor override the variable):
- `.cache/f/sidecars` / demand / worker files: `🛰️sidecar/⏸️release-yield/🧪️tests/{📣️demand:40,96, 🏗️worker-executing:18}`, `🛰️sidecar/🧪️tests/💓️supervised:19`.
- `.cache/f/cache-facts.json` (`fleetCacheLocalPathV1`): `🌐️remote-cache/🛰️fleet/🧪️tests:103,160,203,305`, `🌐️remote-cache/🔐️sealed/🧪️tests/🖥️group.ts:53`, `🌐️remote-execution/🧭️endpoint/🧪️tests:20,60-62` (removes it), `⌨️command/🧪️tests/🧭️fleet-endpoint:18`, `🔧️bazel/🧭️flags:37`, `🛰️remote-operation/🧪️tests:425`, `🕰️generations/🌐️remote-exchange/🧪️tests/📇️evidence:49`, `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client:15-16`, `📤️uploader:315-316`.
- `.cache/f/serve`: `🛰️serve/🧪️tests/{🟦️.ts:52-56,167(rm), logs-journal.test.ts:18-60}`.
- `.cache/b/g`: `👁️observation/🧪️tests/{📥️reuse:57, 🪪️presence/👷️child:48-55}`, `🔏️seal/…/📥️scope:46-54` (private graph), `🗄️cas/🧪️tests:193-252`.
- others: `🔒️leases/🎫️ticket-build/🧪️tests:90-96` (`.cache/ticket-build-leases`), `🙋️wanted/💰️cost:87-90`, `📍️cursor:171,222`, `🗂️task-views:30,42`, `⚙️operations:108` (`.nx/cache`).
Most of these take a private repository or a `tmpdir()` root; I did not check each root, so read them as candidates, not proven hits.

**`.cache/f/claims` and `.cache/f/land-baseline`:** no test file was found that writes there directly. Product paths exist (`claimStoreV1`; `landBaselineLedgerPathV1`, `landBaselineV1`, `L/🏗️build/🚉️land/📒️baseline/🟦️.ts:50,174,234`); the baseline tests reach them through `machinePathV1` with temp roots (B only). I did not follow each. `.cache/f` is never reachable through A.

**Capacity ledger:** not under this mechanism; the scratch preload sets `SEMIO_HOST_CAPACITY_DIRECTORY ??=` a private one. Whether a capacity grant sets it first (`🏃️run/🟦️.ts:295`) was not checked.

## 3. Suites that keep the state directory (`opensMachineState`)
All four tables of `test-file` were parsed. **Exactly one suite** has a `run` launch: `os-dev:cad-managed-browser` (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🗂️suites/🔣️.json`). Its file writes only artifacts; its launches build and serve the CAD prototype, so it does need live parts: tools/runtimes `.cache/b/t`, rust units `.cache/b/r`, dependencies `b/d`, products `b/p`, leases `b/l`, the nx cache, and capacity. It needs no `.cache/f/claims`, `sidecars` or `land-baseline` of its own (nested builds may use fleet facts in `.cache/f`; not traced).
Also keeping it, not suites: mode `cargo` (Rust files: needs b/r, b/t, b/l), mode `case` (`repo run <project>:test`, same), mode `oracle` (Python, unscrubbed; nothing suggests it needs it).

## 4. Recommendation: both, the test start first
1. **Test start:** every run declares its own state directory; live parts only by name (e.g. suite field `machineState: ["tools","units","dependencies","products","leases"]`). A declared own directory also defeats A for `machinePathV1` (the redirected live root is then moved into the own directory), but delete LIVE_ROOT and `SEMIO_RUST_PARTITION_DIRECTORY` anyway for the short-root and rust routes. The directory must be **at most 120 characters** or it is silently ignored; refuse, do not fall back. Put scratch inside it (the preload already does).
2. **Resolver:** apply the "foreign root keeps its own state" rule in `machineResolvedPathV1` **before** `machineSharedRootV1`, without requiring `SEMIO_SOURCE_SNAPSHOT`. The stage `foreign-root-stage` as described (needs `SEMIO_SOURCE_SNAPSHOT` + `SEMIO_WORKSPACE_ROOT`) does not cover overlays; I did not read that stage. It must still let real overlays and lanes reach live, so it is the second net, not the first.

### Places to change
- `L/🏗️build/🔬️test-file/🏃️run/🟦️.ts:43-45` `testFileChildEnvironmentV1` (declare own directory instead of keeping/dropping); `:38-40` (replace the launch heuristic by the declaration); `:118` `runOracleV1` (bypasses it); `:307,311,312,315` (callers).
- `L/🏗️build/🔬️test-file/🔣️.json:223` `childScrub`.
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🏃️run/🟦️.ts` `runProcessTestSuiteV1` (environment composition, about line 78): covers `repo run <project>:test`; suite schema and `🗂️suites/🟦️.ts` for the new field.
- `M:36-39` and `M:105-113`; `📂️paths/🏠️short-root.ts:9-12`; `📂️paths/📍️placement.ts`.
- `L/🏗️build/📸️snapshot/🧷️origin/🟨️.mjs` needs no change; `🚉️land/🔬️gates` `holdEnvironmentV1` may stay for the parent.

### What breaks if tests get an own, empty state directory
- `cad-managed-browser`, `cargo` and `case` mode files: need the named live parts.
- **Every test that runs a registered tool** against the checkout (`resolveToolV1` -> `.cache/b/t`): about 180 test files reach it statically, e.g. all of `🏃️process/🎛️owned-execution/🧪️tests`, `📦️artifacts/🏗️native-build/**/🧪️tests`, `📸️checkout-snapshot/🧪️tests/🟦️.ts`. So `tools` must be provided by default, read-only (link or `adoptMaterializedReadOnlyDirectoriesV1`, `🔒️leases/🎛️control/🟦️.ts:48`), or resolved in the parent and passed down.
- `fleet-status` guard refuses when a state directory is declared and `tmpdir()` is not inside it: keep scratch inside the own directory.
- Tests that set the variables themselves (`machine-state`, `state-directory`, `snapshot`, `slice-lab`) should be unaffected.

## Not checked
- Product functions that write below `.cache/b/{l,c,r,t,d,p}` themselves when a test calls them on a temp root (kind "no `fs` call in the test"). The static call graph names hundreds of test files; only explicit test writes were traced. This list is therefore **not complete**.
- The taint search follows only `name = resolver(...)` within one file and a fixed list of resolvers; `.mjs` tests, helpers outside `🧰️framework`, Rust, Go and Python tests were not examined.
- Whether stage/land overlays link parts of `.cache` to live (then plain `join(overlay,".cache",…)` would reach live too). Check this before changing anything.
- That no spawn helper re-merges `process.env` after the scrub (only `runOwnedCommand`'s outer code was read).
- Who sets `SEMIO_RUST_PARTITION_DIRECTORY`; the fleet worker's own environment; rows 1-3 of section 2 were not executed.

## 5. The guard built afterwards: `test-state-guard-stage`
Built by `test-state-guard-stage.py`, proven by `test-state-guard-proof.py`. A second reach was found while proving it: the second test of `🔐️custody/🟦️.test.ts` also wrote into live `.cache/b/r`; both are repaired.
Half-built guard already in the tree, not used here: `🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛡️guard` (mode `off` by default, rewrites imports on load). One of the two should go.

## 6. Second step, not built: an own state directory per test run
- A directory per run of at most 120 characters (`maximumDirectoryCharacters`), refused when longer; scratch and `TMPDIR` inside it.
- The harness (`testFileChildEnvironmentV1`, `runProcessTestSuiteV1`, `runOracleV1`) declares it and removes `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` and `SEMIO_RUST_PARTITION_DIRECTORY`.
- Live tools and runtimes (`.cache/b/t`) shared read-only, resolved in the parent or linked and adopted (`adoptMaterializedReadOnlyDirectoriesV1`); without this about 180 test files lose their tools.
- A suite field naming further live parts (`tools`, `units` = `b/r`, `dependencies`, `products`, `leases` = `b/l`), which also replaces the exception list of the guard.
- The guard must then protect the live directories handed to it by the harness, not whatever `SEMIO_MACHINE_STATE_DIRECTORY` names at start, else it would refuse the run's own state.
- Images: a fresh state has none; decide between birth per run (too slow, too large) and read-only attach of live's.

## 7. Tests that start real `repo`, build, cargo, nx or lease paths against the checkout
Read, not run. Scan: 15958 test files, 127 with a literal real program in a spawn call (89 in the repo product, 14 in the process module); I read about 25 of those, so the verdicts for the rest are by kind.

**The rule that replaces the exception list** (`F/🟨️.mjs`): test code is guarded; a **product program** a test starts (a file of the checkout or live root outside `.cache`, `.🧬semio`, `🧪️tests`, `🧪️testing`, `🧫️fixtures`, not `*.test.*`) keeps its own rights, and so do its children. Leases (`b/l`, `b/c`) may also be written by the lease module itself from test-authored children. In the test process the older fence still refuses live lease paths.

| Kind | Examples | Bun/Node child refused? |
|---|---|---|
| Plain `cargo` on a temporary manifest (most of the list) | `🗂️workspaces/🦀️cargo/🧪️tests/**`, `🧪️cargo-provenance`, `🔒️trunk-lockfile` | No Bun child. Default `rustc` of the checkout refuses by design. |
| `repo cargo …` | `zz-parent-grant.test.ts`, `testkit-feature-gate`, `🧶️feature-unification`, registry `📥️runtime` | No: the Bun programs are product scripts. |
| `repo run`/door/nx | `🔌️nx-plugin/📤️arguments`, `🔗️process-chain`, `🚪️door`, `⚙️operations`, `shared-fixtures`, `🧷️format-stamps` | No, same reason. Without the rule every one needed `b` (graph `b/g`, leases, tools). |
| `repo tools exec`/`list` | sparse, stage-quiet, history syntax, files | No (read). |
| Product script started directly | daemon journal, bundle compile leaf, `📋️owner-cmd-policy`, unit-cache wrappers | No. |
| Test-authored child (`-e`, a script under a test folder or in a temporary folder) | `👷️child/📜️script.ts`, `👷️graph-purpose/📜️script.ts`, captured loader of `🔗️process-chain` | Only if it writes live state itself: then refused, which is intended. `👷️graph-purpose` is the one I could not decide. |
| Product function **in the test process** against the checkout | `⚡️caching/🧪️tests/🏗️web-build` | Possible: the rule does not cover it. Run it. |

**Ten files to run before landing:**
1. `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/zz-parent-grant.test.ts` (`repo cargo metadata`)
2. `L/🕸️dependencies/🧪️tests/🔬️testkit-feature-gate/🟦️.ts`
3. `L/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/🟦️.ts`
4. `L/🏗️build/🧭️invocation/🧪️tests/🔗️process-chain/🟦️.ts`
5. `L/⚡️caching/🧪️tests/🏗️web-build/🟦️.ts`
6. `L/⚡️caching/🧪️tests/🕸️daemon/📥️journal/🟦️.ts`
7. `L/⚡️caching/🦀️cargo/🗃️unit-cache/🏗️buildscript/🧪️tests/🗺️roots/🟦️.ts`
8. `L/🏗️build/🚪️door/🧪️tests/🟦️.ts`
9. `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🧶️feature-unification/🟦️.ts`
10. `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/🟦️.ts` (drives `👷️graph-purpose`)

## Tests that act on the real machine (27 Dec, by reading; nothing was started)

`R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `M` = `R/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh`. Worst first.

**Banned by the main session, every way of starting:** `M/🧪️tests/🟦️.ts`, `M/🚨️emergency/🧪️tests/🟦️.ts`, `M/🧹️build-outputs/🧪️tests/🟦️.ts`.

### A. Destroys data, in the committed text (HEAD `d9a463a0f42` and older); repaired in the shared tree today

All reach `tmutil thinlocalsnapshots /` by `meshCollectV1` → `reclaimSnapshotsV1` → `reclaimPortsV1.thin` (`M/🚨️emergency/🧽️reclaim/🟨️.mjs:42`): a test fakes `free` below the floor and names no `reclaim` port. It can delete the Mac's local Time Machine snapshots. **Port:** `meshCollectV1(…, {reclaim:{dates,thin}})`.

| test (lines of the committed text) | certainty | also |
|---|---|---|
| `M/🚨️emergency/🧪️tests/🟦️.ts:181, 199, 276` (free 2 or 10 GiB) | certain | `umount` and signals by the real emergency ports |
| `M/🧹️build-outputs/🧪️tests/🟦️.ts:184, 192, 197` (10 GiB) | certain | image release by the real ports |
| `M/🧪️tests/🟦️.ts:404, 431, 457, 471` | certain | `:404` uses the real free space below a floor of MAX. `:484, 488, 543, 563, 577, 593-601` fake free space below the floor too; whether each gets as far as the thinning was not traced |
| `M/🧪️tests/🟦️.ts:843` `meshEndOrphansV1` without `kill` | possible | ends processes of the real process table that match the orphan rules |

Shared tree now: every such call passes replaced ports (`noRealCommands`, `unreal`). **These stages still hold the old text and must not land it:** `rebaseline-fix`, `emergency-ends-fleet-jobs-only-stage`, `partition-use-mesh-stage`, `check-lb-retained-stage` (list by `noRealCommands`), and `m08-unpublished-rest-2026-12-27` (named by the coordinator).

`M/🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts`: does **not** thin. `:131` replaces `reclaim.dates/thin`; `:139` and `:269` report free space above the floor; `:44-56` pass their own ports to `reclaimSnapshotsV1`. It runs read-only `mount` and `lsof`.

### B. Changes the machine, in the current text

| test | command, by | what it can do | certainty | port |
|---|---|---|---|---|
| `R/🤝️shared-worktree/🗺️topology/🧪️tests/🛠️service/🟦️.ts:218-259` | `launchctl bootstrap`, `bootout` (`reloadScriptV1`, direct) | loads two LaunchAgents into the user's session and writes below `~/Library/Application Support/semio/launchd-probe`; only its own labels `tech.semio.e27probe.*`; a killed run leaves a `KeepAlive` job | certain on macOS with a gui domain | no; `SEMIO_REAL_LAUNCHD_TESTS=0` skips |
| `R/🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/` `🟦️.ts:123…`, `🐕️liveness.ts:15…`, `🧬️native.ts:24…`, `🔬️real-module.ts:47,69` (by `🧰️support.ts:81`) | `tmutil addexclusion` in `🥾️entry/🐚️.sh:217-227,240` | sticky Time Machine exclusion and `.metadata_never_index` on the scratch folders and on the real `~/.cache/semio`, `~/Library/Caches/semio` (HOME is inherited) | certain on macOS (only what is not yet excluded) | no; a test could set `HOME`, as `🍎️launcher-first` does |
| `R/…/🥾️entry/🧪️tests/🔬️real-module.ts:47,69` | the real supervisor, which may start its sidecars (mesh disk collector: `tmutil thin`; service install: `launchctl`) | as A | possible; not traced, the sidecar entry programs were not followed | — |

### C. Looked at, no change to the machine

- `hdiutil` / `diskutil` / `umount` on images of the test's own sandbox: **33 test files** (native-build image, cleanup, teardown, image-slack, launcher tests). Not read one by one.
- Replaced ports or a stub on `PATH`: launchd and consent tests, `🩹️replica-agent`, worker-status lifecycle, orphan-image sweep (`:71`), mesh restart-replica, service-definition and reload-helper tests; every `meshProvisionV1` passes `service:false`.
- Only own child processes are signalled: `🛟️paused.test.ts` (`meshResumeV1` with the real kill), sidecar and shard tests, `taskkill` in Python and lockfile tests.
- Read-only: `sysctl -n`, `mount`, `ps`, PowerShell queries, gate verb `service`. `sysctl -w kern.boottime=0` in `🔭️witness/🧪️tests/🟦️.ts:183` is run without root and fails.
- `sudo`, `systemctl`, `schtasks`, `reg`, `defaults` in tests: strings that are compared.
- `git commit` / `config` in workspace-contract tests: in temporary repositories. No `rm` below the home folder found.

**Limits of the search:** command names in quotes and calls of a list of program functions. Not followed: programs a test starts that then call such a function themselves (CLI entry programs, resident, supervisor), Rust tests calling Rust program functions, and `rm` with computed paths outside temporary folders.

### Could the test guard refuse such calls?

Yes for most, cheaply. The guard already wraps `node:child_process` and `Bun.spawn` in the test process (the store part of `test-state-guard-stage`); a list of program names with the changing verbs (`tmutil thinlocalsnapshots|addexclusion|delete`, `launchctl bootstrap|bootout|kickstart|enable`, `systemctl`, `schtasks`, `sudo`, `umount`, `diskutil eraseVolume`, `hdiutil detach` of a path outside the temporary folder, `pmset`, `defaults write`, `reg add`) and an exception list of test files could refuse them with the command in the message, and `process.kill` could refuse a pid the process did not start. It would have stopped A, because those calls are made in the test process. It does not see: shell scripts and native programs the test starts (B's `boot.sh`; a `PATH` of refusing stubs would catch those that call by name, not by absolute path), product programs started by a test, which keep their rights by design, and `Bun.$` or workers.

## Built: `launchd-test-switch-stage` and `machine-command-guard-stage` (27 Dec)

- **Launchd switch** (on live, `launchd-test-switch-stage.py`): the real cases run only with `SEMIO_REAL_LAUNCHD_TESTS=1`; then the `tech.semio.e27probe.<pid>.*` jobs of processes that are gone are removed first. Nothing else in the repository named the variable (no CI, suite or document relied on the old default).
- **Command guard** (`machine-command-guard-stage.py`, files in `machine-command-guard/`; after `test-state-guard-stage` and `fleet-absent-stage`): policy and schema in `🚧️fence/🧯️machine-commands/`. Exceptions: the service test (switched on, `launchctl`), the mesh main test (an invented `launchctl` below the temporary folder only).
- **Not covered, by name:** product programs a test starts; shell script files and text given on stdin; native programs; `Bun.$`; workers; `process.kill` and `kill <pid>` (whether a process descends from the test cannot be known cheaply, so only `pkill`, `killall`, `taskkill /IM` are listed); PowerShell beyond the listed cmdlets; a program under another name (a link or a copy).
- **Possible false refusals, not run:** the disk-image tests. A `hdiutil`/`diskutil` change passes only when every path or device operand is the test's own: below the temporary folder or `.cache/scratch`, `.cache/test-sandbox`, or a device that `hdiutil info` shows for such an image. An image a test keeps elsewhere (below the home folder) is refused until it has an exception.
