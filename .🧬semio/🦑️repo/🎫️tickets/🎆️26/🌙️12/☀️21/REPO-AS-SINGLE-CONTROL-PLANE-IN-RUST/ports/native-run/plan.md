> Patch 5 order: native-run-row.patch any time (testable, harmless to the installed repo); native-run-hold.patch (one policy line) after the install.

> **read-stamp.patch stays out.** It would be code without a user: 0 of 5070 tasks qualify (read-check-status.md). It becomes worthwhile when at least one `cache: false` task qualifies, that is a read-only check that runs one script command, declares `metadata.semio.cache.class: "diagnostic"` and has inputs that resolve without `^`. Until then no run joins another.

# Native `repo run`

## What a run needs from planning
| Fact | Needed by an uncached task | Needed by a cached task |
| --- | --- | --- |
| Dependency closure and order | yes (`dependsOn` of the closure's own targets) | yes |
| Command, cwd, env, configuration | yes (target + `project.json` + script presence) | yes |
| Inputs, cache key, outputs | no | yes (source snapshot, TS only today) |
| Admission | one scheduled job in the serial lane of the command | same |

## The sealed generation
It holds one project frame per owner, the edges and a receipt (implementation, registry source). Any change of the
implementation digest or the registry text marks it stale, and `serve` never executes a stale answer. It is whole-graph:
publishing it needs every owner, and today this machine has none (the graph partition was born at 08:19, and
`show projects` refuses with a missing `rust` partition image).

## Part 1 (in the tree): no sealed generation needed
For an uncached closure of `repo:script`/`repo:noop` targets the live declarations of the closure's own projects decide
the plan. Reading and hashing them is cheaper than finding out whether a sealed entry is stale, so nothing can be stale.
`selected_source::execution` reads registry, taxonomy and the closure's manifests, plans them with the native producer and
renders the ordinary execute plan; `current_plan::direct` runs the steps as one scheduled job. It declines (and the old routes take over) for
Cargo projects, `package.json` with `nx`, `.env` files, generator owners, `^`/object dependencies, forwarded arguments,
cached tasks, any executor `step` refuses, an explicit `--tool` other than semio, or a binary whose planner rules differ
from the tree.

## How `repo run repo-mcp:install` really runs (no Nx)
Route: the native launcher starts the TypeScript door (`📚️library/🏗️build/📜️script.ts`). `invocationPlanRequestV1` asks
`readNativeRepoRecoveryPlanV1` (`🚀️bootstrap/⌨️cli`) first and returns no plan request for its commands, so no graph is
planned and no other build tool is resolved: the bootstrap grant lists only `repo run repo-mcp:install` and
`repo run repo-mcp:build`. The owner then runs the build child and the installer.

**When:** `run` with `repo-mcp:build|install` (optionally `:release`/`:prototype`), the `workspace` dependency and
devcontainer targets, cache reset and retirement targets; only the options `--skip-cache`, `--skip-remote-cache`,
`--output=stream` and, for build/install, `--exclude-dependencies` (`--language` and `--tool` are removed before).
**Any other flag leaves this route: `repo run repo-mcp:install --verbose` is planned under Nx, whose closure is absent
on this Mac and would be downloaded.** Run the next install exactly as `repo run repo-mcp:install`.

| Concern | What the recovery route does |
| --- | --- |
| Exclusion | no scheduler ticket, no serial lane, no single flight; cargo's own locks, the artifact lease, and the installer's publication lock |
| Admission | one host-capacity grant at the door (`install: true`: top priority, install memory floor), disk admission; the Cargo steps take their own grants |
| Gates | none of the manifest gate, import gate or release advisory (all inside the planned branch); no ticket build lease |

## The direct route and the recovery route
The direct route declines every recovery command before it reads anything (`recovery`, protocol of the bootstrap schema;
`recovery-route.json`, checked in Rust and TypeScript; the TypeScript test asserts that install plans no graph and that
its launches name no other tool). The install therefore takes the same route as this morning.

**Policy (`build/🔣️policy.json` → `directRun`):** `keptOnScriptRoute: ["recovery","machine-wide"]`. `repo-mcp:install`
stays off the native route until one harmless real run has been seen.

**First real run:** `repo run @semio-tech/cargo-workspaces:members-verify --tool=semio`. It only reads manifests (it
exits 1 and lists findings if membership drifted). `--tool=semio` matters: if the direct route declines, the semio route
takes over instead of the Nx default. Preflight without running anything: the repo-cli test
`the_named_first_run_target_is_planned_directly_on_this_tree`. Success shows the `[repo-tool] semio: …` line.
**Without a named tool, every target the direct route declines still goes to the Nx default and would download it.**

## Parity of the direct route with a planned TypeScript run (all targets except recovery commands)
The closure runs as one scheduled job (`🗂️queries/direct_lane.rs`); steps are started directly.

| Item | Planned TypeScript run | Direct route | Covered by | State |
| --- | --- | --- | --- | --- |
| Exclusion | serial lane of the command | the same lane (`serial_lane`) | `serial-lane.json` (Rust, TS, noble), `direct_lane` tests | tests not yet compiled |
| Waiting | queue position | holder's name and position, EN/DE | `direct_lane` | same |
| Cancel while waiting / dead holder | ticket cancelled / reaped | the same scheduler | `direct_lane` | same |
| Identical concurrent run | joins it and shares the result | waits, then runs again | `direct_lane` two runs | **differs** (never overlaps) |
| Memory estimate and job class | learned, script or compile | the same classes and floors | `direct-lane.json` classes | same |
| Host-capacity grant | one grant at the door | **none**: the scheduler reservation only; compile commands inside a task take their own | none | **gap** |
| Nested `repo capacity run` | native, inside the grant | falls back to the TypeScript door (no grant to inherit): correct, slower | none | **gap** |
| Tasks calling `repo run` | run inside the job | the same (`SEMIO_SCHEDULED_JOB`) | none | same |
| JavaScript dependencies | waits for the dependency image only under a quiet grant | no grant, so no wait; every step is a `repo` launcher run that classifies and prepares the workspace | none | by construction |
| Cargo manifest gate | validates before the whole-graph read | not applicable: Cargo projects decline, no whole graph is read | `direct-run.json` cargoProject | n/a |
| Import gate | protects the TypeScript planner's modules | not applicable: they are not loaded | none | n/a |
| Capacity advisory | install only | never native | `recovery-route.json` | n/a |
| Cancellation to children | signals | process-group kill per step, supervised last step | `direct_lane` (waiting only) | running case not observed |
| Run record, exit code | recorded | recorded; the step's code, 130 when cancelled | run-record tests | not observed |
| Environment, cwd, `SEMIO_BUILD_MODE` | planned | planned; `.env` files decline | `direct-route.json`, `direct-run.json` | same |

## Broken file in one project (left as is)
The TypeScript read names the owner (`host-graph-owner-source`) but fails as a whole. Scoping it to closures that contain
the owner changes the resident graph service. The direct route reads only its closure, so it is unaffected.

## Next parts
1. Start the direct route before the mesh is ensured, once measured (front costs 0.9-1.3 s).
2. Cargo-owning projects: the producer's `Stage` wraps owner commands; load the stage for that one project.
3. Cached tasks (last: a wrong cache hit is worse than a slow start): needs a native cache key and input snapshot of the closure only (source snapshot is another agent's).

## Open
Lane, recovery and preflight Rust tests not compiled yet. Bun: `direct-run`, `recovery-route`, `serial-lane`, policy files pass.

## Grant and single flight on the native route

- One host-capacity grant per planned run, taken before the serial lane, as on the TypeScript route (`direct_grant.rs`). Sized from the authored policy rows and the target class; the learned estimates of the TypeScript route are not used.
- Identical native runs join only on complete declared inputs (`direct_inputs.rs`): every declared entry of every non-noop task in the closure, named inputs resolved, plus nx.json, the closure's project.json files, the planner rule files, the plan assembly digest, the launched steps and `SEMIO_BUILD_*`. No declared inputs, a runtime, `^`, external-dependency or dependent-output entry, an extended glob or too large a tree means no fingerprint: the run waits in the lane, says why and runs.
- Native and TypeScript runs cannot join each other: TypeScript fingerprints with planner task keys or the generation key, which a source-only plan does not have. They share the serial lane.
- Followers replay the task log; only what the leader's last step prints through its run record is in it.
- Open: cancellation test with a process tree, extra flags on recovery commands, Cargo-owning projects, cached tasks.

## Script process envelope (in the tree)

- Every directly started step now receives the envelope the TypeScript issuer makes for tool `semio` (`direct_envelope.rs`, values in `directRun.envelope`). The last reader is unchanged.
- Kept: a nested run keeps the parent's envelope. Steps aside before starting: authored capabilities or policy, a source snapshot, an unreadable offline flag or budget, a workspace path over 256, and dashboard or storybook tasks (they need further authorized launches).
- Observed: `members-verify` runs to its own verdict (17 drift findings in the tree). 40.5 s without a capacity wait; execution starts after about 1.4 s.
- The earlier 36.6 s run failed at the envelope check, which alone takes 0.5 s; the rest was waiting for capacity.

## Patches waiting for the install

`3-cancellation-tree.patch`, `4-recovery-flags.patch`, `steps-aside.patch`: `git apply --check` passes for all three together. The two Rust patches are not compiled.
`4-recovery-flags.patch` bun tests on a scratch copy match the unpatched baseline (one capacity test times out in both, and the locked Python environment is missing in both). The argument cases were run with the system Python (standard library oracle): 4 pass.

## Item 5: Cargo-owning tasks (prepared by reading, to build after "install done")

Order of the goal: time to execution is about 1.4 s, above 1 s. Item 4 added the profile phases (learned-estimate.patch). Cached tasks stay refused.

### What refuses them today

`selected_source::execution` lists the owner's `nativeManifests` (`Cargo.toml` and others) as must-be-absent, so every Cargo owner is declined as `sidecar` (case `cargoProject` in direct-run.json). `normalized` passes `native: false, stage: None`. Behind that, `current_plan::step` refuses `rustUnit`, `nativeOwnerCommand`, `ownerArguments` and the Cargo directory environment.

### Producer stage for a single owner

The crate is already a dependency (`semio_framework_repo_graph_producer`). As `assemble` does it, per demanded owner:

- `native::Native::new(workspace, root→name of all registered members)` once per run. `DeclaredRegistry` needs a read accessor for that map.
- `native::Session::default()` per owner; `native_root` from the manifest key `nativeRoot`, else the owner root.
- `targets::Owner { native: <Cargo.toml of native_root has a package name>, stage: Some(Stage { native, session, native_root }) }`.
- `assembly::project_document`, then `assembly::expand_locks` with `session.locks`.

The stage changes more than the wrap: `cache` stays true where `stage: None` withdraws it, inputs gain the interned source groups, `dependsOn` gains preparation tasks, and `staged_lock` adds lock inputs. So a Cargo owner's plan must equal the sealed plan field by field before it may run. Sources to hold besides today's: the owner's `Cargo.toml`, every manifest `Native` read for the closure, the nextest config and the lock. `Native` keeps the read manifests private: add an accessor that lists the paths, and put them in the sources digest.

### Two tranches

Counted by reading the project files (ticket copies included, so upper bounds): about 510 `verify`, `check` and `build` targets of crates are not wrapped, about 1170 `test*` targets are.

**A. Not wrapped** (no new capability). Allow the owner's `Cargo.toml` when the target is not wrapped, has no `rustBuildIntent` and no `rustUnitAggregate`, and its command is not `native cargo build --manifest` (the TypeScript route grafts compiler units into the graph for those: `selectedCargoBuildOwnerV1`). Those three keep a decline named `compiler-units`. The envelope is today's.

**B. Wrapped** (`options.nativeOwnerCommand`). The envelope's `capabilities` become `NativeOwnerCapabilities`, as `buildTaskEnvironmentV1` issues them:

| field | value |
| --- | --- |
| `version` | 1 |
| `buildMode` | of the step |
| `repositoryRoot`, `codeRoot` | workspace root (`originalRoot` only for a frozen copy, which stays declined) |
| `artifactDirectory` | the one `Caller` already computes |
| `command` | the target's `nativeOwnerCommand`, its `arguments` followed by the execution arguments (`forwardAllArgs`, `args`, run arguments) |
| `transport`, `child` | native-orchestration policy.json, already embedded |
| `network` | `{offline}` as today |
| `cargoExecutionBackend` | only for crates whose `package.metadata.semio.cargo-execution` names a declaration (7 manifests): decline them as `cargo-execution` |

Also needed: `SEMIO_OWNER_ARGUMENTS={"version":1,"arguments":[…]}` because wrapping sets `ownerArguments`; `SEMIO_BUILD_TOOL`, `SEMIO_WORKSPACE_ROOT`; `SEMIO_BUILD_GENERATION_PIN` removed. `step()` then accepts `nativeOwnerCommand` and `ownerArguments` only together and only in this form. The variant is validated by the invocation schema (`📥️invocation/🧬️schema/🔣️.json`). Lane class and estimate must come out as the planned run's: check `direct_lane::work_class` against a wrapped command.

### Cases that cover it, and what is missing

- `direct-run.json`: `cargoProject` turns from declined `sidecar` into a planned case; add `compiler-units`, `cargo-execution` and a wrapped test case. The parity test compares with the official planner: it is the oracle for the stage.
- `direct-envelope.json` and its two tests: add the native-owner variant; the TypeScript side issues it through `buildTaskEnvironmentV1` and validates it with `readNativeOwnerCapabilities`, the Rust side must produce the same JSON.
- Producer: `assembly-targets.json` and `cases.json` hold no wrapped target; wrapping is covered by the graph fixtures (`🧪️tests/🧫️fixtures/🕸️graph/🔣️.json`) and the `portable-model` and `portable-cli` tests. The new direct-run case is the first one for a single owner.
- `📥️caller/🧪️tests/🧊️original-root` covers `originalRoot`, which stays out.

Build A first: it is one decline and the stage. B only after A shows parity on real crates.

## Undeclared reads and joining (recommendation, for a decision)

A file a task reads but does not declare does not change the fingerprint, so a follower can share an outdated result.

A tracer already exists: `build/📥️inputs/🔭️read-oracle` (`runReadOracleV1`). Backends: `seatbelt` on macOS and `landlock` on Linux enforce the declared set in the kernel and report the denied reads; `mirror` compares outputs and works everywhere; Windows has no kernel backend.

Recommendation:
1. Check each `cache:false` task the direct route may join with the oracle, on a kernel-enforced backend, with its declared inputs as the allowed set.
2. On a clean report store a stamp: digest of the declaration, the command and the rule files.
3. Join only when every task of the closure has a current stamp; otherwise wait in the lane and say why.

Limits: a clean run proves the reads of that run only. A stamp bound to the declaration and the tool version stays valid when a script changes and starts reading another file: the script change alters the fingerprint, not the stamp. To close this, the stamp would also record a digest of the code files the run read. Branches not taken stay unproven. Until this is built, the strict choice is to join nothing; the present rule (complete declarations) trusts the declarations.

## Joining needs a stamp (in the tree)

No run joins: `direct_inputs::stamped` answers no until a writer exists, and the second run waits and runs itself (`unchecked`, EN and DE).

## Between planning and execution (item 4)

One stack sample of a `members-verify` start (`sample`, 1 ms requested; read as proportions, not milliseconds). Without the capacity wait that run happened to have:

1. Planning in the closure `selected_source::execution` (registry capture, declared registry, generator contracts): about 38 %.
2. `direct_lane::estimate` → `learned_estimate`: about 36 %. It parses the whole scheduler history to learn one reservation. This is most of the unprofiled 0.7 s.
3. Grant: host sampling, where `busy_cores` sleeps to measure an interval, about 12 %; capacity policy validation about 4 %.

Next: profile phases around estimate, session, policy and sampling; then read a learned estimate kept beside the history, or compute it while the closure is planned.
