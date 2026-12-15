# CLN: leaf-workspace checks that share work and run on the fleet

Status: DRAFT-ONLY (freeze of flight 86). Nothing is applied to the live tree. Patches: `cln-drafts/kin-lanes.patch`, `cln-drafts/fleet-cargo-check.patch` (apply from the checkout root with `patch -p1 < file` after the LANDED line; `cln-drafts/make-patches.py` regenerates them).

## 1. Cause (measured)
- `repo cargo` runs through the native Rust session. Its compiler wrapper is the memory scheduler only: the cargo environment of a running leaf check has no `SEMIO_UNIT_CACHE_*`, and `.cache/f/unit-counters` (localHit/remoteHit/miss) does not move during the leaf pass. So dependency units are never served from a cache across lanes; the unit cache (TS wrapper chain) is not in this path. I did not duplicate the RCU key-normalisation work; it is not reachable from here.
- Lane placement (`plan_acquire`, Rust `lanes` and TS `planPoolAcquireV1`) gives each (workspace, crateKey) its own lane. A leaf has its own crate set, so each leaf gets a new, empty target dir (or evicts one: `maximumLanesPerWorkspace` is 4, the pool holds 16, lanes of earlier leaves vanished during my session). Affinity is only worth something for incremental state, and the policy sets `CARGO_INCREMENTAL=0` for every subcommand except `run` (verify=off), so for check/test the affinity keeps nothing warm.
- Cargo reuses a dependency unit when its metadata hash is equal; registry crates and path crates reached through the same relative path give equal hashes in any workspace of the checkout. Measured on lanes alive now (equal `debug/build/<crate>/<hash>` directories): 7-43 % of a lane's units exist identically in another lane (equation vs plugin 27 %, plugin vs builder 43 %, dag vs layout 31 %); estimated compile time saved from the unit telemetry medians 32-265 s of 127-522 s per workspace. Same-depth leaves (earlier writer/equation pair) shared 70 %. Path crates reached by another relative path (other depth) cannot share without the canonical unit identity of the unit cache.

## 2. Fix: `kin` lane choice (draft, test-first)
A request that keeps no incremental session (`share`, set from `incremental_environment(subcommand)=="0"` in Rust `place()` and from `laneIncrementalModeV1(purpose)==="off"` in TS) takes, after warm and twin, the newest free lane of the same workspace and flavour whatever crate set it was built for (`kin`), before growing the pool or reusing the least recently used one. Cargo's fingerprints keep every shared dependency unit fresh in that lane, so a pass over the leaves keeps working in one or two lanes instead of 84 cold ones.
- Schema/vectors first: 6 new cases in `unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🔣️.json` (kin takes newest, no share = new, never other workspace/flavour/claimed/held/unknown crate set, warm wins, twin still waits, kin beats LRU at the bounds and ties go to the smaller id); expected values are the answer of the independent Python oracle `🐍️.py` (extended with the kin rule), 17/17 agree.
- TS: RED first (stage run: 12 pass, 1 fail, `kind: new` instead of `kin`), then GREEN after `planPoolAcquireV1`/`acquirePooledLaneV1` change: admission test 13 pass 0 fail (`repo stage test`).
- Rust twin: `Choice::Kin`, `Request.share`, `Acquire.share`, `plan_acquire` rule, session `place()`, the Rust pool test reads the same corpus (kin id checked) plus a real-acquisition test (`a_request_without_incremental_state_continues_in_the_lane_of_another_crate_set`). Compile/test result: see the end of this file.
- Not changed on purpose: the twin wait (a second identical command still waits for the first), `--fresh-lane`, product lanes, lanes of another checkout root (different workspace key/origin).

## 3. Fleet operation `cargo check` (draft, schema-first)
- Catalogue `⚙️operations/🔣️catalog.json`: operation `cargo` gets `remote` {verb `check`, capability `cargo`, 8192 MB, 3600 s, arguments configuration (choice), lib/bins/tests (flags), workspace (paths, exactly 1)}; flags `--lib --bins --tests` registered; synopsis extended. MCP projection yields `fleet_run_cargo_check` (route added in `🔌️mcp/🖼️assets/🏗️build-surface.json`, 3 vectors in the mcp fixture: valid argv, two workspaces refused, path outside the checkout refused). CLI: `repo fleet run --on=any cargo check [--configuration=..] [--lib] [--bins] [--tests] <workspace-dir>`.
- Worker side: capability `cargo` added to the remote-operation schema (`capabilities`); a worker runs `repo cargo check ...`, which the Cargo ingress now expands (new `📥️request/🧭️check-route`, schema `check-route.json`) to `--store=shared --configuration=<c> -- check --keep-going <switches> --manifest-path <ws>/Cargo.toml`. 20 vectors (`check-route.json`), independent argparse oracle `check-route-oracle.py`, bun test `check-route.test.ts`, Rust test in the module. Not yet run (see below).
- Rollout note: workers advertise `cargo` only after they run the installed binary of the flight that carries this; until then `fleet run` answers `no-capability`.
- Ripples I did not regenerate (all closure/help fixtures): help fixture `🧪️tests/🧫️fixtures/📖️help/🔣️.json` (cargo flags/synopsis text), fleet-surface tool list fixtures elsewhere; run the mcp, operations and help tests after applying.

## 4. Before / after
- Before (CRT): 8-9 min compute per cold leaf, 700-880 units re-checked, 300-1477 s admission waits; 84 leaves = 7-12 h on one machine; unit counters flat during the pass (0 hits from cache).
- After (model, not yet measured live): 10-40 % of the units fresh for each leaf after the first (est. 30-265 s saved per leaf), plus fan-out: with N idle workers the pass is about 84/N x per-leaf time. Real after-numbers need the patch installed (post LANDED); the cache-hit counters are not the right metric for this path, use the Cargo `Fresh`/`Checking` ratio per leaf log and the lane `choice` line (`kin`) that `repo cargo` prints.

## 5. Tell CRT
No faster path exists before LANDED + reinstall. After that: run the leaves sequentially in the same lane pool (kin) or with `fleet run cargo check`.

## Rust result (stage cargo test -p semio-framework-repo-cargo-lanes)
Production code compiled; 34 passed, 1 failed: the corpus test (pool vectors incl. the 6 kin cases) is green; the failure was my own new real-acquisition test, whose last step asked for crate set `a` again and so correctly got `warm`, not `kin`. Fixed in the patch (asks for a fourth crate set `d`); NOT re-run because of the quiet window (load 110+). Re-run after LANDED: `repo cargo test -p semio-framework-repo-cargo-lanes`.
Unrun drafts: check-route (Rust module test + bun oracle test), mcp surface fixture, catalog/help fixtures, session `place()` compile (the lanes crate compiled; the session file is in the repo-cli crate).
Ownership note: the 03:49 edit of `unit-hashes/apply` is not CLN; I touched no live file.

## Round 2: the unit cache in the native session (draft, TS green, cargo pending LANDED)
Design and open points: `design-cln-unit-cache-native.md`. Patch: `cln-drafts/unit-cache-native.patch` (apply after `kin-lanes.patch`; `kin-lanes.patch` and `fleet-cargo-check.patch` were regenerated so the session file hunks no longer overlap).
- TS single-file stage test `unit-cache/🔗️native-chain/🧪️tests/🟦️.ts`: 4 pass, 0 fail (Python oracle agrees with production on 5 corpus cases, refusal keeps the session uncached, two leaves differ only in the lane, and the real wrapper with real rustc serves the second leaf's shared units: first leaf miss/miss/miss, second leaf local-hit/local-hit/miss with different Cargo hashes and lanes).
- Rust: `session/🔗️unit-cache/🦀️.rs` and `Launch::unit_cache` in `attach` (focus empty, lane from `CARGO_TARGET_DIR`); corpus-driven Rust tests written, not compiled.
- After LANDED: apply the three patches in order, `repo cargo test` for lanes and repo-cli, then 3-leaf before/after seconds and lookup outcomes.

## Landing status (after FLY83 LANDED 05:11)
All three patches (`kin-lanes`, `fleet-cargo-check`, `unit-cache-native`) are applied to the live tree and compiled. Green: lanes 35/0, js-runtime 1/0, sidecars 15/0, daemon 48/0, repo-cli check and lib 227/1 (the one red is the known doctor storage-receipts df flake), mcp crate, build-catalogue, TS native-chain 4/0 (two-leaf hit with the real wrapper), admission 13/0, check-route 1/0, help runtime and snapshot.
Fixed on landing: the compact catalogue copies (`⚙️operations/🗜️runtime`, `⚙️operations/📖️help/🗜️runtime`) and the help snapshot fixture were regenerated with their own scripts (they were missing from the patch; the MCP crate tests found it).
Open, not caused by these patches: cargo-request test `a_component_build_selects_the_component_profile_the_typescript_driver_selected` (profile policy now names `semio-framework-value-retirement-frontier` and `semio-hub-stdio-pdf-component`), and the mcp `build-surface.feature` case dying in the harness (`Native storage root identity changed`).
Leaf timing: the installed `repo` still embeds the old contract (it does not know `cargo check` fleet routing, kin lanes or the unit-cache chain), so an after-measurement is only possible once a flight installs the new binary. Baseline to beat: 8-9 min per leaf (CRT), 15.7 compiles per distinct unit, 0 unit-cache lookups from the native session.

## Round 3 (CLN)
- Profile test: Rust profile fixture was stale against the TS policy (value-retirement-frontier, hub-stdio-pdf-component); re-recorded from the policy with cln-rerecord-profile-fixture.ts; cargo-request 10/0.
- Native storage root identity: cause is the snapshot-lane symlink at .cache/b/r/m; the held record reported the lane-spelled store and requireNativeStoragePathV1 refuses a symlink root. Fixed at the producer (session held_record, canonical store; test first, 1/0). Consumer unchanged.
- Fleet oracle fleetSchemas honours remote.verb (feature was 14/14 with the earlier consumer fix).
- writeRetirementV1 takes an injected code probe (real default), Rust twin write_retirement_with; attest TS 192/0, relay 94/0, Rust 1/0.
- Job 302: shared stand-in rewritten with a lane-symlink spelling; fix is canonicalCacheRootV1 in the seal and launch, plus live repair of the stand-in; seal tests 19/0.
- Open: build-surface.feature red with the installed (old) repo cargo until flight 87; leaf timing after flight 87.

## Store spelling sweep (CLN)
Finding: the rebuilt binary run from a snapshot lane still held a lane-spelled store, because `hooks::drive` built its own `context.root.join(STORE)` (the record, the lane placement and the registry all came from it); only `Launch::begin_at` was canonical. All sites now go through `session::store_of(root)` (the canonical machine store of a root), and `STORE` is private to `session`.

Sites in `🏗️build/⌨️command/🦀️cargo/` (Rust, the only producer twin; the TS side only consumes the record):
- `🛤️session/🦀️.rs` `Launch::begin_at`: store of the launch (was canonical already, now `store_of`).
- `🛤️session/🦀️.rs` `cargo_home`: now `store_of(root)/cargo/home`.
- `🛤️session/🪝️hooks/🦀️.rs` `drive`: `store_of(context.root)` (the missed site: held record and lane placement).
- `🦀️.rs` isolated-store base: `store_of(root)/u`.
- `🎚️test/🦀️.rs` (two sites): `place` and `ensure_registry` use `store_of(root)`.
- Left literal on purpose: the mount gate in `begin_at` (`root.join(STORE).parent()`), which checks the mount point of the link's own spelling, and the test that builds the link.
Not routed (not the held cargo store): `🚢️fleet-status/📥️readers/🚀️offload` reads `SEMIO_UNIT_CACHE_ROOT`; the TS resolvers use `machinePathV1`, which the held record never feeds.

## Flight 88 preparation: background class for builds (CLN, not started; waits for flight 87 LANDED)
Existing pieces to reuse, not duplicate:
- `🌐️remote-execution/🛰️sidecar/🪜️priority/` already declares scheduling classes `interactive` (nice -5), `standard` (0) and `background` (nice 10, darwin processType, linux cpuScheduler/ioClass, windows) in its schema, with `applyServicePriorityV1` and launchd/systemd renderers.
- `🚉️land/🎭️stage-run/` lowers stage runs with `setPriority(process.pid, niceness 10)` from its own schema (a second spelling of the same fact to fold into the class).
- Today only rustc is lowered (nice 5, SSH finding); bun, ugrep, git run at 0.
Plan once flight 87 has landed: (1) find the single spawner every build tool goes through (candidates: `holdNativeCargoWordsV1`/`runNativeCargoWordsV1` TS twin and the Rust `run_admitted`/tools exec spawner), (2) schema: a `build` role mapped to class `background` in the priority schema, read by both twins, (3) test first in both twins with a fake process port asserting nice 10 / Background QoS (macOS `setpriority` PRIO_DARWIN_BG) / ioprio idle-or-best-effort class 3 on Linux, and an interactive verb (gate, status) staying at class `standard`, (4) independent oracle in Python for the class table.

## Flight 88: build background class (CLN, done)
Declaration: `🧰️framework/🔨️modules/🏃️process/🪜️priority/🧬️schema/🔣️.json` (Class, Classes, Roles.build = background; the sidecar schema keeps roles, services, texts and reads the classes from here). TS: `🪜️priority/🟦️.ts` (`lowerBuildChildV1`, ports), `🪓️termination/🪢️adopt/🟦️.ts` (`adoptOwnedChildV1`, the one adoption point; the four spawn sites call it instead of `reapWithParentV1`). Rust: `🪜️priority/🦀️.rs` included by the termination crate, called in `drive_tool` before `setsid`; Windows through `configure_console`. Folded: stage-run `niceness`. Tests: `🪜️priority/🧪️tests/{🟦️.ts,🐍️.py,🦀️.rs}`; results and the two reds that are not from this change are in coordination.md.

## Fleet-upload worker (CLN, done)
See coordination.md (cause, fix, tests). Files: uploader `🟦️.ts` (`DrainOptionsV1`, `DrainClockV1`, `uploaderArgumentsV1`, down window), fleet schema `uploader.downMilliseconds`, `📜️script.ts` (`--parent`), sidecar `📮️spool/🟦️.ts` (parent pid, skip while down), mesh `🟨️.mjs`, its schema (`orphans.uploader`) and `.d.mts`.
