# Item 5, tranche A: Cargo-owned verify, check and build targets on the direct route

Counts: `python3 -I tranche-a.py` (project files tracked or untracked outside `.🧬semio`; an owner counts when it or its `nativeRoot` has a `Cargo.toml` with `[package]`). Cache classes below come from reading the producer rules, not from a sealed graph.

## What the 510 targets share

- 195 owners; all `repo:script`; none wrapped, none with `rustBuildIntent`, `rustUnitAggregate`, a `native cargo build --manifest` command or a `cargo-execution` declaration.
- 181 `verify`, 174 `check`, 155 `build`. 477 have no own `dependsOn`, 18 depend on `graph-generate`.
- Commands: `repo ./📜️script.ts build|check|verify …`.
- Declared cache: true 396, false 3, absent 111. `nx.json` has no `targetDefaults`; the caching policy gives `check`, `build`, `verify` the default `cache: true`.

## The finding that changes the order

The direct route refuses every task whose sealed `cache` is not `false` (`current_plan.rs`, `step`, reason `cached`). Today Cargo owners are refused earlier (`sidecar`), and without a stage the producer withdraws `cache` from command targets (`targets.rs`, `normalize`). With the stage, which parity needs, the sealed classes apply:

| Targets | Class by the rules | Direct route |
| --- | --- | --- |
| 174 `check`, 181 `verify` | deterministic, `check-without-outputs`: cached | refused `cached` |
| 126 `build` declaring outputs | cached | refused `cached` |
| 29 `build` without outputs | side effecting, `mutates-workspace` (`admitted_outputs`): uncached | possible |

So there is no group of simple checks that the stage alone brings onto the route. It brings at most 29 build targets.

## What the direct route lacks

1. Producer stage for one owner (all 510): `native::Native`, one `native::Session` per owner, `targets::Owner { native, stage }`, `assembly::project_document`, `assembly::expand_locks`. `DeclaredRegistry` needs a read accessor for the root-to-name map.
2. Sources to hold (all 510): the owner's `Cargo.toml`, every manifest `Native` read (needs an accessor), the nextest config, the lock, added to the sources digest.
3. Preparation tasks (the stage adds `dependsOn`): each must itself be admissible, else the run is declined with that task's reason.
4. Cached tasks (481 of 510): a decision, see below.

## Cached tasks: the decision needed

- (a) Run them uncached on the direct route. Small change, but an unchanged check that the present route replays at once would run again. Not recommended.
- (b) Replay and store on the direct route: the task key of the present route, lookup before the grant, store after success. Right result, larger work: the key needs every input the sealed plan names, which `direct_inputs.rs` computes for joining only and without `^`, external or dependent-output entries.
- (c) Ask the cache only: compute the key, on a hit leave the run to the present route, on a miss run directly and do not store. Loses the store, so the next run misses again. Not useful alone.

Recommendation: (b), after the stage.

## How results are proven equal

1. Plan parity: for each admitted target the direct plan equals the official planner's, field by field (`direct-run.json` with its parity test). One case per refusal reason (`cached`, preparation task) and one per planned shape.
2. Sweep: the same comparison over every owner of the group, run once, result in this folder. An owner that differs is declined by name.
3. Envelope: `direct-envelope.json` is unchanged for unwrapped targets.
4. Outcome: exit status and verdict text of both routes for one owner per command shape, when nothing else changes the tree.

No step needs a download or starts Nx: the planner used by the parity test is the in-tree TypeScript.

## Cannot be done yet

- Cached targets (481), until (b).
- Wrapped targets (tranche B), `compiler-units`, `cargo-execution`, frozen copies.
- Tasks whose preparation tasks are not admissible, `graph-generate` (18) to be checked first.

## Order

1. Stage and sources, admitting the 29 uncached builds; parity sweep over them.
2. Decision on cached tasks, then the key, lookup and store, proven on one `check` owner before the sweep.

## Design: replay and store (decided: (b))

### The cache that exists

The default build tool is already `semio` (build policy `"tool": "semio"`), and it has its own action cache, not Nx's: `SemioStoreV1` (`🔧️tools/🐙️semio/🗄️store`), area `semio/actions` in the products partition, `ac/<key>.json` + `cas/<sha>` + `locks/<key>.lock`, atomic rename, digests, a collector the cache ledger sizes. The key is computed in `🏁️scheduler` (the Rust hasher exists: `🔑️action-key/🦀️.rs`). The direct route uses this store. No third cache: `verdict-reuse` is for single test files, `remote-cache` is the transport behind the same entries.

### Key

`sha256(canonical{v, task, execution, args, outputs, files:[path, sha256], environment:[name, value], dependencies:[task, output digest]})`, byte for byte as today, so both routes hit each other's entries.

- Declared inputs: the sealed task's inputs expanded as `buildTaskInputsV1` does (named groups, `^`, external packages).
- Command: `execution` and the forwarded `args`.
- Platform, tool versions, environment: the declared `sharedGlobals` (platform+arch and bun version as `runtime` inputs, `SEMIO_BUILD_MODE`) and `env` inputs. A task whose inputs lack `sharedGlobals` is not cached by the direct route.
- Not cached (the run goes the present way, with the reason): a `runtime` input other than the two policy ones, an unsupported input kind, a file that cannot be read or vanishes, a preparation task without a key, a remote cache configured (the direct route does not speak it yet).
- Never a guess: see "Soundness" below.

### Stored

Today an entry holds `files` (outputs: path, kind, mode, sha256) and their digest; a `check` leaves an entry with no files. New, for both routes: optional `text: {sha256, size}`, the captured output as a blob, verified on read. `collect()` must count it as a reference, or it deletes it as an orphan. Only successes are stored, so the exit code of a replay is 0 by construction; no field.

### Replay, concurrency, cancellation

- Order: key, lookup, on a hit restore and print (no grant, no build lease), else the flight lock of the key, grant, run, capture, publish.
- On replay: entry validated against the schema, `entry.key` and the output digest checked, every restored blob hashed (today `restore` copies without hashing: fix in both routes), outputs authorised against the declared patterns.
- Same key twice at once: `withFlight`'s lock file (pid, start time, nonce, heartbeat) in the same format, so routes wait for each other; a dead owner's lock is taken over; if both run, the publishes are atomic and equivalent.
- Cancelled or failed: nothing is published.
- The inputs are read again after the run; a changed digest means nothing is stored.

### Under one second

| Cost per unchanged run | Now | Direct route |
| --- | --- | --- |
| file list | `git ls-files` of the whole tree: 22 s at load 10 (387,726 files) | same git rules, limited to the pathspecs of the inputs: 0.5 s for 4,679 files |
| file digests | every file read | memo by (size, mtime, ctime, inode), local only; read only what changed |
| platform and bun version | two `repo tools exec` processes | memo by the stamp of the tool's executable |
| first line | after planning | printed before the file list: "checking cache: N inputs" |

The 0.5 s is one measurement; the rest is not measured yet.

### Soundness

No stale replay has been shown. An earlier version of this file claimed one for `@semio-tech/stdio-avi:check`; it was wrong: it reasoned from the authored inputs and ignored what the producer adds (`📥️inputs/🟨️.mjs` `inferProjectInputs`: the owner folder, `artifactSources`, `artifactCommandSources`, the Cargo source groups). Declarations are still not proven complete.

So the direct route replays a task only if its declaration is **stamped**: a read check (mirror: the command passes with only the declared files present) wrote a stamp for exactly this declaration (`direct_inputs::stamped`, the existing slot, answers no today). The declaration is part of the stamp; editing it removes the right to replay. Without a stamp the task runs. Limit, stated honestly: the mirror cannot see a read the command tolerates silently.

### Proof for the first `check` group

Per target: (1) read check clean, stamp; (2) fresh run, store; (3) second run replays with the same exit status and text; (4) one change per input kind — a declared file, a file added under a pattern, a dependency project's file, an `env` value, the bun version (injected), the command, the arguments — each gives a new key; (5) a failing and a cancelled run leave no entry; (6) the TypeScript `semioActionKeyV1` gives the same key for the same case file.

### Order

Stage and sources with the 29 uncached builds; then key (case file shared with TypeScript), lookup and store; then stamps and the first `check` targets.

## Withdrawn: stale replay of `check`, `build`, `test`, `verify`

The claim rested on a fixture with hand written inputs `["default","^default"]`. It does not describe the sealed inputs, for `check` or for any other kind. The counts of "sources outside the project folder" say nothing about staleness. The family table that was here (inferred inputs missing) is withdrawn with it; only a comparison of producer inputs with what a tool reads can show a gap.

## File list and budget

`📇️tree-index`, one store per input scope (folders of the task only). Asked from its owner: ctime and inode in `File`, symlinks listed, a settable journal wait. Only two tracked files match an ignore rule, so the `hidden` flag is enough for Git parity.

Targets for an unchanged, stamped check, none measured: process start and sealed plan (start-up work, agent ab58e21b510899070) 300 ms; listing of the scope 150 ms; memo comparison 50 ms; platform and bun version from the memo 0; lookup, blob check, print 50 ms. Sum 550 ms. Where it would go over: a first run or a journal older than an hour walks and stats the scope; a changed file is hashed; a platform or bun change starts the two commands; a scope that takes in the framework closure has thousands of files.

## Tree index interface (agreed with a45311d2f8ca712a1; they implement after "install captured")

- `File { changed: u64 (ctime ns), inode: u64 }`, 0 where `std` has none (Windows); part of the reuse comparison. Store format `semio-tree-index-3`.
- `File.link: bool`: symlinks are listed, never followed or read; size and mtime are the link's own; the key hashes the `read_link` target, as git does. `Source::lists` filters them too.
- `Index::with_patience(Duration)` (default 10 s), then stamps.
- On my side: `walks` is true for every ancestor of an input folder (their direct files are listed and filtered out); the scope is part of `fingerprint()`; `modified == 0` is a memo miss; `Item = ()`, `reads` false.

## Input completeness measured (producer against `tsc --listFilesOnly`)

`stale-check/producer-inputs.ts` + `measure.sh` + `compare.py`; `sweep.ts` for all artifact packages.

| Check | Read by tsc, not among the inputs | State |
| --- | --- | --- |
| TypeScript artifact (`stdio-las`), source | 17 of 41: modules reached only through `import type` / `export type` | repaired (`🧭️script-inputs` `typedScriptInputsV1`), 0 missing |
| same, with its suites | 3 of 50: imports of the registered suites | repaired (`📥️inputs` `artifactSuitesV1`), 0 missing |
| router (`note`), explicit `tsc` files | 28 of 43 | open; measured with authored inputs + named groups, without the producer's precision stage (the whole producer was terminated by SIGTERM twice) |
| Rust artifact, script with crate | not measured: dep-info needs a compile, held until "install done" | open |

All 74 TypeScript artifact packages infer without error after the two repairs (block 3d: 4804 source entries).

## Query commands never install

`ensureTaskDependenciesV1` hands `graph`, `show` and `inputs` an installer that refuses (`command.query-never-installs`); case in `⚙️operations/🧪️tests/🛗️requires`. Not covered: the `cache` ledger command (`⌨️command/💾️cache/📋️ledger`) still calls `ensureBuildEnvironmentV1` with the default installer.

## Turn 3, still to do (waits for "install done")

Order: producer stage for Cargo owners, item 8. With the round: `run-direct` in `⚙️operations/🔣️catalog.json`, `ports/tree-index/three-additions.patch` (`ntc.sh` for `repo-tree-index repo-statutes`), then the full producer for the `note` router through `repo capacity run`. The native producer infers no `artifactSources`, `artifactCommandSources` or artifact owner folder: parity needs them before its graph is used for artifact packages.
