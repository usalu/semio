# 🧳️ Builds of the frozen copy on fleet workers (2026-12-23)

**State 24 December 15:30: plugins 32 of 50 green.** Group A 17 of 32 (copy of 15:11), group B 14 of 16 (copy of 15:02), `sourcing` (copy of 14:00). `semio-os-mcp` (15:02) and the note component (15:11) green.

- Errors of group A: `report-plugins-errors-7.txt`, written by `fleet-blocks.py`. One line per package: `plugin-checks.tsv`.
- g1-m16 offers Cargo again and takes the frozen line first, then g1-m21. g1-m07 and g1-m11 still withhold it (`nest` lock file).
- `component-draw` is offered to g1-m02 and g1-m07 as soon as one shows about 7,280 MB available (`FLEET_NEED`).
- Next: round 8 (new `bim` of g1-m15, `fem`, `forms`; list `r8-crates.txt`), then `fleet-note-tests.sh`: 342 external crates needed, all named in the hub or root lock.

**State 24 December 14:54: round 5 runs, the gateway is green.** Copy of `live-next` of 14:42, digest `48d33a40…`.

- 38 of 44 named crates green, `semio-os-infinite` and `semio-plugin-instance-ladders` among them; `semio-os-mcp` and `semio-os-store-initialization-replay` green. Red: forms-archive-codecs, norm iso16757 and din4108 editors, puzzle-3d-editor-modes, raster-io-formats, remodel-images.
- Round 4 (copy of 14:31) was stopped: half of a change in the plugin module and one lost `cfg` line in `♾️infinite` blocked nearly everything.
- `fleet-plugins.sh <round> <file with crates>`: one copy, named crates in requests of 24, `GATEWAY=1`, both plugin groups, `sourcing`, `playbook-procedural`, `HUB=1` for the hub server.
- g1-m11 and g1-m07 withhold Cargo since about 14:20 because of the half-published `nest` plugin (lock file of `♻️mit-bestand`).
- `codec-image` is on hold (`fleet-hold.txt`): its nested link took 9,985 MB.
- After round 5: three lock samples, `flow-mesh`, then the component of `draw` with 4,300 MB.

**State 24 December 14:22: the fleet works again, round 3 is through.** The promotion passed after `🦀️profile/🟦️.ts` had been placed at 13:56:46.

- Round 3 (copy of 14:00, digest `a099edb9…`): all 12 corrected crates green; plugins 19 of 48 green, `sourcing` green too. Errors by artifact: `report-plugins-errors-3.txt`, one line per package: `🗑️generated/editors/plugin-checks.tsv`.
- `semio-os-infinite` stops 9 plugins: its manifest names the seven `world` crates only for targets other than wasm32-wasip2.
- `replay-law-fleet` from `retire-src`: 13 passed, 1 failed (14:19).
- g1-m17 and g1-m22 serve, but their Cargo stage is on hold; the frozen line uses g1-m21 and g1-m11. After a refusal `fleet-try.py` asks the next worker of the line.
- Scheduled: lock samples and `flow-mesh`, then the component of `draw` with 4,300 MB.

**State 24 December 13:56: the fleet waits for one file from g1-m01.** `compiler/🚪️ingress/⚙️configuration/🟦️.ts` was published at 13:42 and imports `cargoWorkspaceComputePackagesV1` from `🏗️build/🎚️mode/🦀️profile/🟦️.ts`; the new state of that second file (sha256 `a735278b…`) exists only on g1-m01. Every promotion fails until it is published. Blocker `g1-m14-667`.

- Round `r3` (`fleet-plugins.sh r3`) waits for a worker, then copies `live-next` and checks all corrected crates and all 50 plugins. It marks the tree only while it copies.
- `fleet-queue.py 120` waits too; first row `replay-law-fleet` from `retire-bt`.
- `plugin-step.mjs` cannot run on a worker: the carried command runs one Cargo action and returns components, no scripts and no native binaries.

**State 24 December 13:50: round 2 of the plugins is waiting for the workers.** Promotions fail on nearly all machines since 13:43, cause not found, blocker `g1-m14-667`.

- Copy of `live-next` of 13:40, digest `e3d7902e…`: 11 of 12 named crates green, the dag model included; red is `raster-raster-io-formats` (one E0277). `sourcing` green from the copy of 13:37.
- `bash fleet-plugins.sh <round> [crates first,…]` runs a whole round: one copy, named crates, both plugin groups (`fleet-groups.json`), `sourcing` and `playbook-procedural`. `fleet-crates.sh` checks single crates and puts the status line of `live-next` back.
- Round `r2`: groups `r2-a` and `r2-b` are offered for 60 minutes each and start by themselves once g1-m02 and g1-m07 serve.

**State 24 December 13:22: gateway and note green, plugins 16 of 48.** Copy of `live-next` of 13:08, digest `964a5ad1…`.

- `semio-os-mcp`: g1-m02, new build folder, 1,129 artifacts all compiled, 0 errors. `semio-hub-note-component`: g1-m07, 0 errors, 395 of 1,102 artifacts reused.
- 48 plugin components of `🌎️hub` in two requests (32 on g1-m07, 16 on g1-m02), about 5 and 7 minutes: 16 green, 32 stopped by 21 crates. Errors: `report-plugins-errors-1.txt`. Outside the hub: `playbook-procedural` and `sourcing`, see their `cargo.log`.
- Next round: `bash fleet-round.sh <number>` (gateway and note, marks `live-next` while it copies), then the two plugin requests with the new digest, then `fleet-errors.py <source> <packages> <logs>`.
- Test rows: `fleet-queue.py 60 codec-image` takes them from `batch-3.json` by itself. A clone that changed is copied again.
- A test that starts its own Cargo build (`codec-image`) cannot run on a worker.

**State 24 December 12:57: checks and tests run on workers.**

| Run | Worker, build folder | Result |
|---|---|---|
| gateway, `live-next` of 12:12 | g1-m18, new | passed, 0 errors |
| gateway, `live-next` of 12:42 | g1-m02, reused | 2 real errors, checked against the source |
| note component, same copy | g1-m07, reused | the same 2 errors |
| `replay-law-next` | g1-m02, new | 5 passed, 9 failed |
| `window-refusal` | g1-m11, new | 1 passed |
| `codec-image` | g1-m07, reused | does not count: a macro crate of a newer source was mixed in |

- **Build folders:** a worker reuses the folder of an earlier build (`kin`, `warm`), and that has mixed crates of two sources. Blocker `g1-m14-677`. Therefore every clone has a worker of its own (`HOME` in `fleet-row.py`): `live-next` g1-m18, m02, m07; `retire-src` g1-m21, m20; `gateway-src` g1-m15; `turn-src` g1-m22, m11; `store-b` g1-m11. An error is checked against the uploaded source before it is passed on.
- **Workers that take Cargo at 12:54:** g1-m02, m07, m11, m15, m21. g1-m16, m18 and m20 withhold `cargo` (stage `native`), m17 and m22 wait in that stage, m13 is not registered.
- **Test lines:** complete in the returned `cargo.log`, shortened in the stream.
- **`--locked`:** `store-b3` is refused until its `Cargo.lock` matches its manifests.

**State 24 December 12:35: the gateway check passed on a worker.** `semio-os-mcp` from `live-next` (copy of 12:12, digest `5a04632a…`), g1-m18: exit 0, 0 errors, 1,129 compiler artifacts, library and binary, Cargo 2 min 37 s, about 4 min on the fleet. Check only: nothing linked, no test code compiled. Log `.cache/f/remote-operations/day/gateway/cargo.log`.

- Eleven Cargo workers are compatible since both missing files arrived. `--on any` got the first request accepted (it asks the ranked workers in turn, then queues); naming a worker did not.
- The brake is this Mac: while it has not promoted the new `repo` files (2,048 MB), every sending command waits up to 300 s for that and then runs the old version.
- `fleet-try.py <log> <minutes> <words>` sends one request until a worker runs it. `fleet-row.py <row> [filter]` runs one row of `batch-3.json` on a worker, with the log, closing line and `night-checks.txt` line of `batch-tests.py`. One name filter per run, no `--nocapture`, no `--no-fail-fast`, no `--features`.

### Splitting the plugins as checks

Crate names per plugin from `🌎️hub/Cargo.lock` of `live-next` (52 components; an upper bound, the lock also lists crates of other targets and test dependencies):

| Workers | Longest share | Compiled in total |
|---|---|---|
| 1 | 4,833 | 4,833 |
| 2 | 3,258 | 6,498 |
| 4 | 2,412 | 9,631 |
| 8 | 1,923 | 15,050 |
| each plugin alone | 1,835 | 61,679 |

One request with all packages compiles every shared crate once. More than four workers hardly shorten it, because `puzzle` alone needs 1,835. Plan: one request per group with `--packages=<a>,<b>,…`, two to four groups by the table. One Cargo run with several packages can unite their features, so an error that shows only in a single build can stay hidden.

**State 24 December 10:40: nothing of mine is running; no check ran on a worker today.** The sender for `semio-os-mcp` ended at 10:37 after 90 minutes with 0 requests, because no Cargo worker was serving with enough room when it looked (every 20 s). Now a second module is missing: `remote-cache/🛰️fleet/🟦️.ts` imports `../🛜️store-reach/🟦️.ts`. At 10:37 none of the eleven workers with a current record served, g1-m01 and g1-m17 included. Blocker `g1-m14-667`. The two short laws were not sent, they have local results in `night-checks.txt`. Resume with the command below once `serving.json` of a Cargo worker says `serves: true`.

**State 24 December 09:15: no check has started on a worker today.** Reported to the fleet as a blocker ("Fleet serves almost no Cargo").

- 08:31: a published `runtime-exec/🟦️.ts` imports `runtime-exec/🔗️binding/🟦️.ts`, which is missing on 11 machines read, among them m02, m07, m11, m15 and m21. Present on g1-m01 and, since 09:04, g1-m17. The promotion here fails on exactly this file; on the workers that is inferred. m11 was already failing at 08:23 at its time limit.
- `live-next` (197,128 files, 1,870 MB, 337 packs) was uploaded in about 1 min 50 s at 08:33. Requests for `semio-hub-note-component`: all refused (not-serving or headroom), then dropped, because its source changed at 09:05.
- `fleet-try.py` offers `check semio-os-mcp` until 10:37 to Cargo workers that serve and have 5,324 MB available; log `🗑️generated/fleet/day-try-gateway.log`.
- When the workers serve again, by hand:

```sh
python3 "$T/fleet-try.py" "$T/🗑️generated/fleet/day-try-gateway.log" 90 cargo carried --source=.cache/native-mcp/live-next --action=check --configuration=prototype --packages=semio-os-mcp --output=.cache/f/remote-operations/day/gateway .
```

**State 24 December 00:05: nothing of mine is running.** The `wfc` helper sent 24 requests (4,300 MB) between 20:10 and 00:01; no worker started one. Next steps: section "To resume".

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

## Who holds the memory at night (22:00 to 00:01, 117 samples, read only)

A 4,300 MB request needs about 7,576 MB available (3,276 MB floor on 16 GB).

| Worker | Available, median / max MB | Samples with 7,576 MB and serving | Offers cargo on 23 December |
|---|---|---|---|
| g1-m13 | 7,336 / 9,445 | 43 of 110 | yes |
| g1-m07 | 6,201 / 8,167 | 8 of 117 | yes |
| g1-m02 | 5,845 / 8,086 | 4 of 117 | yes |
| g1-m11 | 5,940 / 8,145 | 4 of 117 | yes |
| g1-m15 | 5,557 / 7,495 | 0 of 102 | yes |
| g1-m21 | 5,081 / 7,127 | 0 of 115 | yes |
| g1-m20 | 7,681 / 9,634 | 57 of 117 | no (stage `native` fails) |
| g1-m17 | 7,000 / 9,395 | 30 of 117 | no |
| g1-m16 | 7,038 / 9,510 | 24 of 117 | no (stage `native` fails) |

- Two things take 6 to 9 GB on nearly every machine all the time: the fleet's own process tree (`fleet/entry/boot.sh`, 2.4 to 4.5 GB) and the Claude app (1.5 to 4.3 GB). The rest is work of the sessions there: scripts, Bun, browser tests, Git reads.
- Reservations on top: median 1.8 to 8.6 GB per machine. The records show their sum, not their owners.
- So 5 GB can be given by a 16 GB worker only while its sessions rest. Most effective, in this order: repair stage `native` on g1-m20, g1-m16 and g1-m17 (they have the room but withhold cargo), close idle Claude sessions on workers, and reduce the fleet's own process tree. None of this is mine to change.
- g1-m13 had the room in 39 % of the samples and still took none of the requests: others are often faster, and the figure leaves out reservations not yet used.

## To resume

1. `wfc`, one request, any worker (the source folder is sent again if needed):

```sh
repo fleet run --on any --platform=darwin-arm64 --memory=4300 --language=en cargo carried --source=.cache/native-mcp/sets/1/src --action=build --configuration=prototype --parallelism=4 --target=wasm32-wasip2 --packages=semio-hub-wfc-component --lib --output=.cache/f/remote-operations/wave/semio-hub-wfc-component 🌎️hub
```

2. Then here: `bun "$T/fleet-pack.mjs" wfc <component.wasm> .cache/f/remote-operations/pack`, and open a document against `sets/1/gateway` with the location file it writes. `fleet-pack.mjs` has not completed a run yet (no 1,536 MB grant on 23 December).
3. Measure two workers at once with `fleet-wave.mjs --jobs-only`. The driver does not pass `--memory` yet: lean plugins need 4,300 MB, thin-LTO plugins about 8,200 MB (predicted 6,144 MB, 75 % rule), which is out of reach on 16 GB.
4. Decide together: publish `fleet-native-patch.py` or not. The coordinator measured 3,893 MB for the crate `semio_os_mcp_plugin_runtime` alone (profile live). With the 15 % margin and the 75 % rule that is a request of about 6,000 MB and about 9,250 MB available, so the gateway does not fit the six cargo workers in practice; g1-m13 reached that level only at its peak.
5. Still to write: end a request after a set time without compiler output, and name the waiting unit in the progress line.

## Prepared, not published: native binaries (22:05)

`fleet-native-patch.py` in this folder; tested in a private clone (15 of 15 module tests), never run on a worker, decision on 24 December in the morning.

- `--bins=<name>[,…]` builds the binaries for the worker's own platform and returns them by sha256 below `<output>/native/<configuration>/`, executable here. A build without the named binary fails.
- `--profile-options=opt-level=1,debug=false,…` sets a closed list of options as overrides of the `dev` (prototype) or `release` profile; `--package-levels` adds the levels of the repository's constraints file, read from the uploaded source.
- The gateway as in `live-gateway.sh`: `--action=build --configuration=prototype --packages=semio-os-mcp --bins=semio-os-mcp --package-levels --profile-options=opt-level=1,debug=false,debug-assertions=false,overflow-checks=false .` Differences: profile name `dev` instead of `live`, and the memory of the link must be declared (`--memory`), its real peak is still to be measured.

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

## State 24 December 16:16

- Round 9 (copy of live-next 16:01, g1-m02, 7 minutes): ten more plugins green, 43 of 50 by `plugin-state.py`: dag demonstrator gis playbook procedural process remodel sequence space wfc.
- Red: puzzle and trinity (`trinity-rewriting-layout`), bim (`model-hubs`, `model-io`, `model-move-storey`), forms (`forms-tests-3`), architect (`program`), energy (`model-editor`), playbook-procedural. Full error text: `report-plugins-errors-9.txt`, table `fleet/r9.tsv`.
- Lock file of the workspace en1990 accepted with --locked (one crate checked, 16:13).
- Round 10 (copy of 16:15) covers all forms packages, playbook-procedural, the three hub server crates and the locks of stdio semio and energy.
- draw component not built: the largest offers were 4,234 of 4,300 MB and 3,842 of 4,150 MB, both g1-m02. No link peak measured.
- g1-server cannot be reached by an ordinary request: it has no readiness record. No rule against builds found.
- Heavy test rows (mcp and interpreter crates) ask for 4,000 MB and two compilers (`fleet-row.py`, HEAVY).
- `fleet-lock-gaps.ts` compares manifests and lock file of a workspace before a copy.

## State 24 December 21:56

- 46 of 50 plugins compile. New since 16:16: energy (17:48), architect (21:47, g1-m02), bim (21:55, g1-m16, all crates checked in the run). wfc, cad, stdio-cad and norm confirmed again (18:28, copy of 18:05).
- Red: forms (`forms-forms-forms`, 11 errors), trinity (`rewriting-operations`, one line). Text: `report-plugins-errors-13.txt`. Not checked since their corrections: puzzle, playbook-procedural.
- Gateway, semio-plugin, instance and interpreter crates green at 18:47 (copy of 18:41, before 13b).
- Tests passed: window-law-design-b 2/2 (18:33), projection-twice-green 3/3 (17:33; its red clone 3 failures as expected), folder-writers 13/13 (16:49).
- `semio-os-mcp-plugin-runtime` as a native build is cancelled by the memory guard at 9,875 MB even with two compilers; the limit on g1-m16 is 9,830 MB whatever the request.
- Workers failed to take over new repo versions from 19:17: changed files were published before the new files they import (blocker g1-m14-667).
- Correction: hub check and root test rows share a build folder on a worker; the workspace does not separate them.
- draw component: still no build, no link peak.

