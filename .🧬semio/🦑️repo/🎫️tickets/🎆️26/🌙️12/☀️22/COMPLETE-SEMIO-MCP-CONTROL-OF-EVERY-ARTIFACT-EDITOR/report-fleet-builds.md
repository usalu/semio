# 🧳️ Builds of the frozen copy on fleet workers (2026-12-23)

State 20:00. **Proven:** complete remote `check` runs from an uploaded source, and all 813 dependency units of the `wfc` component for wasm32-wasip2 on a worker. **Not proven:** a finished plugin component, a model in the gateway, remote tests, builds on several workers at once. **The final step of a component has not run on a worker yet; build the 46 plugins of tonight locally.**

## The operation

```sh
repo fleet run --on=<worker|any> cargo carried --source=<folder|manifest digest> --action=check|build|test --configuration=prototype|release [--target=wasm32-wasip2|wasm32-unknown-unknown] --packages=<crate>[,<crate>…] [--lib] [--tests] [--filter=<path>] [--output=<folder>] <workspace in the source, or .>
```

- The folder is described by a manifest (path, sha256, size, executable) and packed into content-addressed packs; only packs the content store lacks are sent. `.git`, `.cache`, `node_modules`, `target` and the ticket folder are left out; links are refused.
- After sending, the source has a digest. Naming the digest instead of the folder skips the scan and gives every build the same source state.
- The worker keeps one lane (`.cache/f/w/0`), one request at a time. Files it holds in its own checkout are cloned, the rest comes from the packs, and every written file is hashed. It then runs `repo cargo` from its own checkout with the lane's manifest path, under its normal capability check (`cargo`), headroom check and capacity grant.
- Components and `cargo.log` come back by sha256; the log also after a failed build.
- Code: `🛰️remote-operation/🧳️carried-source` (schema, texts, send, receive, tests, Python oracle). It is registered in its own schema like `dev process-matrix`, not in the operations catalogue: the catalogue is compiled into the native binaries and a difference makes workers withhold `cargo`.

## Measured on this Mac

| What | Value |
|---|---|
| Copy | 197,645 files, 2.04 GB, 339 packs, 456 MB compressed |
| Hash and pack everything | 42 s; again unchanged 23 s, 0 blobs |
| First upload | about 6 min (server at 95 % CPU) |
| Rebuild the copy in a lane, clones from a checkout plus 218 packs | 40 s; again unchanged 20 s |

## Which workers can build

Only a worker that offers the capability `cargo` is asked. At 14:51 these were 6 of 23: g1-m02, g1-m07, g1-m11, g1-m13, g1-m15, g1-m21. The others withhold it because their stage `native` fails, or are offline. Free cores alone (108 of 184) overstate what is available.

The refusals of a pinned worker, unexplained in `report-fleet.md`, are named in the scheduler's answer: `not-serving` (the worker promotes changed `repo` code, 2 to 5 minutes after each published change) and `headroom` (memory).

## Proven: remote check

`semio-os-mcp-wire --lib` from the exact source of set 1 (`.cache/native-mcp/sets/1/src`, digest `5b6eb5af…`) on g1-m15, 15:56 to 16:35:

| Part | Time |
|---|---|
| Whole request | 38 min 54 s, exit 0 |
| On the worker, with its waits for memory | 1,422.9 s |
| Cargo itself | 9 min 11 s, 623 compiler artifacts, 0 errors, nothing taken from an earlier build of the lane |

`cargo.log` (8.1 MB) came back by sha256. The first run found and fixed a fault of the operation: its Cargo queued behind the 2,048 MB its own request had reserved. It now runs inside that reservation, as the retained Rust worker does.

## What limits the fleet

- Memory, not cores. The six Cargo workers have 16 GB and are in use by other sessions, whose grants held 1.7 to 5.8 GB (15:57). About 4 GB can be given out per machine above the 3.3 GB floor.
- Each published change of `repo` code stops all workers from taking new work until they have promoted it (2 to 5 minutes; running work continues). From about 15:18 to 15:41 no worker served, because another machine published a file before the schema it imports.
- The store reader has 8 s; while the server is busy (load 35 to 44) most requests with `--on any` end there. Retrying is enough.

## Not reached: the `note` component

No worker started it between 17:02 and 18:22.

| Request | Requests | Result |
|---|---|---|
| any worker, 2,600 MB | 34 or more | ended in the 8 s store reader, never reached the scheduler |
| named worker with visible room, 2,600 MB | 107 counted at 17:44 | none started; no refusal named more than 2,047 MB of room |
| named worker with visible room, 2,048 MB (the normal size) | 192 at 18:22 | none started; g1-m02 accepted one and refused it in its own memory check |

Also open for `note`: through `repo cargo` its last unit was seen at 6,021 MB on this Mac (another session's build). A 16 GB worker can hardly give that. `--parallelism` is meant to lower it; its effect is not measured.

## `wfc` on g1-m21, 18:26 to 19:56

| Step | Result |
|---|---|
| Accepted by a worker | after 2.5 min, unpinned request |
| 813 dependency units, cold lane, 2 jobs | about 34 min, 0 errors; wasm target and `🌎️hub/Cargo.lock` with `--locked` accepted |
| Last unit `semio-hub-wfc-component` with the link | not started from about 19:04 to 19:56, then cancelled |

Why the last unit did not start (corrected 20:15; an earlier version named 9,400 MB, taken over from `note`, which was wrong for `wfc`): the link of a component starts only when free memory covers its predicted peak; running alone or after a wait is switched off for it. For a component without a record the rule predicts 3,072 MB with `lto=off` (`wfc`) and 6,144 MB with thin LTO (`note`). The request had reserved 2,048 MB, and Cargo ran inside that reservation, so the unit needed more than its enclosing grant. g1-m21 had enough free memory at times. Not confirmed by a message: Cargo holds back the output of a unit until it ends. Remedy under test: declare the link's memory with the request (4,300 MB for `wfc`, since units get 75 % of a grant).

Profile flags: set 1 and the live tree select the same ones for `wfc` and `note`; the worker applies them under the name `dev` instead of `prototype`.

`sets/1/src` is not frozen: local packing rewrote the two descriptor files of `draw`, so the digest changed (1 of 339 packs).

What would make components possible: a machine with 32 GB or more that is not in use, or a smaller final unit (the policy's own `split-component` and `serial-backend` actions).

## Reported by the live-tree session (not checked by me)

- `--action=check --target=wasm32-wasip2` works: `semio-hub-sourcing-component` on g1-m15 (19:08, exit 0, 706 crates, 616 s with the search for a worker) and `semio-s-plugin-playbook-procedural-component` (19:38, exit 0). Real compile errors came back from g1-m15 and g1-m13.
- g1-m02: two checks of eight packages each stopped producing compiler output while "running on g1-m02" went on (the second: output only in minutes 3 to 6, nothing until minute 25; withdrawn). The same source runs through on g1-m13, g1-m15 and g1-m21. Possible cause, not confirmed: as with `wfc`, a unit that needs more than the 2,048 MB reserved by the request. Workaround to try: `--memory=<MB>` on the request.
- Wanted: a limit on the time without compiler output, so that such a request ends by itself, and the waiting unit named in the progress line. Not written yet; it changes `repo`, so not during tonight's wave.
- The source must hold `📋️build-owners.json` and `📋️project.json` at its root. Without them the MutationLeaf macro climbs out of the lane into the worker's own checkout, and every crate with mutations fails with "descriptor owner does not exactly match source owner".
- The lock files of the build copy have lacked `semio-framework-trace` in `semio-plugin-instance-docs-envelope` since 18:09, so `--locked` refuses a newer source until they are corrected.

## Command for the wave

Freeze the source first (a set's `src`), then:

```sh
~/Library/Caches/semio/runtimes/bun/*/bun "$T/fleet-wave.mjs" --workers=g1-m02,g1-m07,g1-m11,g1-m13,g1-m15,g1-m21 --folder=.cache/native-mcp/sets/<n>/src <plugin …>
```

- One build per worker, one source digest for all, status and times in `.cache/f/remote-operations/wave/wave.json`.
- Tested only with a stand-in for `repo`: refusal, failed build, evicted packs and one digest work. All 50 editor plugins resolve to 50 components. It has not built a real plugin.
- Packing runs afterwards on this Mac through `native-models.mjs` and its `MODEL_CARGO` hook (`fleet-model-cargo.sh`); it writes descriptors into the source folder and mirrors them to the live tree. `--jobs-only` leaves it out. This step was not run. It needs 1,536 MB per plugin here; a trial of `fleet-pack.mjs` got no grant within 170 s.
- Try one plugin first. Under today's load the wave would mostly wait; keep the local wave as the plan.

## What would help

1. Memory: workers that no session uses, or a machine with more of it. g1-m05 (Windows, 16 cores, 64 GB) was last seen in the morning and its setup was not finished.
2. The scheduler does not offer a queued request again to a worker that refused it twice, so a long wait in the queue can end up without any worker.
3. The store reader for `--on any` needs a longer limit or parallel reads (81 small files: 2.5 s with 16 readers, 4.7 to 33 s one after another).

## Other observations

- Since about 18:25 this Mac runs the new code (`--parallelism`, shared pack index). Written here at 18:28 and tested, but **not on any other machine** at 20:05: `--keep-going` for every check, leases renewed while a request waits, dropped packs sent again when a digest is named. This Mac's replica has not sent the seven changed files of `🧳️carried-source` and `🔌️client`; the other machines hold the complete set of 16:47. `--keep-going` acts on the worker, so it has no effect until then; the other two act here.
- The whole `cargo.log` comes back after a failed run too, but only with `--output=<folder>`.
- The store evicts packs about 30 minutes after their last use; send the folder again, only missing packs travel.
- Existing red tests that my change did not cause (same on the original code): `placement-budget`, two in `🎯️target-platform`, and those in eight files of `🛰️remote-operation`. One deserves a look: `dedicated-policy` shows that a subcommand named `test-rust` gets past the exclusion of dedicated commands.
- The TypeScript check could not run (`vitest` missing in the live `node_modules` at 14:49; no memory for a local run).
- Each worker that took a request keeps the lane `.cache/f/w/0` (g1-m15, g1-m13), mostly clones of its checkout.
- My agent's search over the fleet store (14:31 to 14:35) slowed the store; I ended it.
- `.cache/fleet-carried`, my work folder with the returned `cargo.log`, disappeared before 18:25; I did not delete it, probably the clean-up of undeclared cache folders did. The record of the proven run is kept: `🗑️generated/fleet/wire-run-output.log`. Results of a wave therefore go below `.cache/f/remote-operations`.
