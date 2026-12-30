# `repo dependencies ensure` runs for hours

Investigated 2026-12-22, reading only. No test run, no build, nothing deleted.
L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, D = `L/⚡️caching/🚀️bootstrap/📦️dependencies`, S = `D/💾️storage/🟦️.ts`.

## 1. What fills `.cache/b/d/m/j`

- One folder per scope generation (install inputs: `bun.lock`, `package.json`, `patches/`, `w/` member manifests, then `node_modules`). Complete = `bindings.json` present (S:1226).
- `L/⚡️caching/🩹️patches/nx@23.2.0.patch` changed 2026-12-22 09:46. Every scope includes nx, so all six identities are new. Lock and manifest of the stages equal the previous generation; `patches/0.patch` differs. The sync receipt is still from 12-21 23:53.
- `ensure` checks only the parser receipt but installs all scopes (`L/🏗️build/🚀️bootstrap/🟦️.ts` `ensureBuildEnvironmentV1`, installer `kind:"all"`).
- Links and sync receipt are published only after every scope is built (S:1249). An installed scope with an installed receipt is reused by the next run (S:1231-1234); it is not installed again. (This corrects my first message.)
- The six folders were born 19:54:09, so they were staged anew, not resumed. Staging writes them one after the other (S:676-679): 10f6 19:54:09-54:46, 68e7 -55:26, 8657 -56:37, cc70 -57:33, d7a6 -57:44, de0b -57:53. That is the "one a minute": 40-70 s for about 310 small files. The cause is not the writing or syncing (see 6). d7a6 then installed (node_modules 19:58:44, receipt 20:01).
- Not established: why the 16:54 stages were gone (candidates: discard of a partly written stage, S:1226; collector under space pressure, S:1067), why pid 27385 ended without publishing (gone by 20:02, no run record, no MCP log found), and what it did 17:58-19:54.
- Ordering: unfinished stages are removed by S:318 when a staged file is missing or differs.

## 2. Why everything is walked again

- The identity is per scope over all inputs: one patch means a new generation. Adoption from a donor generation (S:1235-1240) saves downloads, not the walk.
- One run walks: staging (per file: anchored directory walk, `file.sync`, `parent.sync`, S:679), input re-verification (S:687), installed-path receipts for every selected scope (S:1246-1247), the ownership index (S:1261 and S:1277), and `produce` runs twice (build, publish; S:1259, 1267).
- Cost per staged folder: about 0.13-0.2 s per file (timestamps above). See 6. The `python/uv-cache` walk the coordinator saw: caller not located.

## 3. Why the MCP server starts it

`repo dev mcp stdio os` stages its binary when the publication is stale: `L/🎛️commands/🛠️dev/mcp-native-preparation.ts` `withPrerequisite` -> `ensureRootDependenciesV1(..., "dev", ...)` -> `L/🎛️commands/🗂️registry/🥾️provision/🟦️.ts` `provisionRootDependenciesV1`. The stamp (`🧷️stamp/🟦️.ts`) includes the patch hashes; it was sealed 05:06, the patch changed 09:46. It does say so, with start and end lines in en/de, but on stderr, which an MCP client does not show. The child has no deadline (`runOwnedCommand(..., 0)`); only cancellation and the installer stall watch end it.

## 4. Space: nothing is removable

The first report named `a9e7944c` and `ba27e1c3` (3.4 GB) as removable. That was wrong. `measure/pins.ts` (reads only) gives `bound` = all 12 complete generations: `07c216e0`, `7af75b28`, `9b2b8984`, `a86a75cb` link `react`, `react-dom` and their types into `a9e7944c`; `1b92c742`, `82ef46a3`, `ec0f0054`, `f8eaebda` into `ba27e1c3`. Both are borrowed providers. Unheld are only the unfinished ones: five stubs (~9 MB) and `d7a6445f` (1.7 GB du, the newest root install, keep).

Also seen: the scope links of mit-bestand, hub, teaching and semio-tech point at other generations than their pointers name.

## 5. Open points

- Stages gone after 16:54: unfinished generations have no `bindings.json`, so they are neither current, bound nor referenced. Retention has `pressureGraceMilliseconds: 0` below 25 % free (`🚦️concurrent/🧬️schema`), and the disk is at 94 % used. So any collector pass removes them, installed or not, as soon as their run's pins end. The other path is the discard at S:1226. Which of the two ran is not recorded.
- pid 27385: no run record, fault log or MCP log names it. Its end is not established. An MCP-started `ensure` leaves no record; it should.
- `python/uv-cache` walk: caller still not located.

## 6. Measurements (generated files, scratch, load average 5-9)

| 310 files, one directory each | time |
|---|---|
| Python, no sync | 28-31 ms |
| all written, then fsync per file and folder, one F_FULLFSYNC | 40-48 ms |
| fsync after each file | 44-48 ms |
| F_FULLFSYNC after each file | 911 ms |
| `measure/staging.ts`: the real anchored calls in Bun | 891-1298 ms, of which explicit sync 10-23 ms |

Bun `fsyncSync` costs 0.08 ms per file: it is a plain fsync, not F_FULLFSYNC. **Batching the syncs would gain about nothing, so no patch for it.** A stage is accepted only after every file's sha256 matches, and complete means `bindings.json`, so unfinished does not look complete today.

What the measurement did show: the walk calls its checkpoint 4 371 times for 20 files, 26 938 for 80 and 248 933 for 310 (quadratic, from the roster checks). In production the checkpoint is `requireJavascriptDependencyStoreFrameV1` (lease and store custody, path resolution, source checks). At 160-280 us per call this is the 40-70 s and the constant CPU load. The count is measured; the per-call cost is inferred, because it needs an issued writer frame. Timed parts alone (lease path, store identity, source check) are 2-8 us, so most of it is in the custody checks that were not timed. Time it in the next real run.

## 7. Patch set (`apply.py`; checks by default, writes with `--apply`; own turn directly after turn 5)

1. Staging: custody at most every 100 ms, cancellation at every call; full check directly before the ready-receipt write and before each binding publication. The quadratic part was the roster comparison in `📁️descriptor` `create`: the whole parent is enumerated three times per creation. A fresh-tree scope skips it (POSIX and Windows); the stage compares every complete roster once at its end. Exclusive creation still refuses an existing name.
2. Publication per scope (root first, then the whole selection).
3. MCP (`🛠️dev/mcp-dependencies.ts`): no published server: serves at once, provisions in the background, run record, progress every 30 s; published but stale: keeps serving and names the command. Lines reach the client as `notifications/message` (the warm gateway now declares `logging`). `ensure` seals the stamp. A record whose owner dies stays `running` until reaped as `abandoned`, which is the explanation 27385 lacked.
4. Retention: an unfinished generation younger than an hour goes only when room is needed, and last; live runs are pinned.
5. `mcp-compiler-setup.ts` (`tools setup all`) has no caller: left in place for its owner to remove. The live compiler path (`prepareCompiler`) starts no tool setup.
6. Progress lines per scope.

Dependencies between scopes: all need `.`; hub, mit-bestand, semio-tech also need `✏️s`. No group needs joint publication; until a dependent is republished it keeps its old provider.

### Run here (scratch only)

| what | result |
|---|---|
| `files/🪜️pacing` cases | Bun 2/2, Python oracle agrees |
| `measure/roster.ts`, 310 directories | before 857 ms / 239 021 checks, after 90 ms / 28 262; 20: 3 739 -> 1 872 |
| `measure/retention.ts` | patched core and patched oracle agree on 13/13 |
| text cases, imports resolve, every `.ts` parses | ok |

### Not run

Type check and Windows. The existing tests were run later, see section 8.

## 8. The three checks before turn 5b (22 Dec, night)

1. **Without turn 5: applies; tests add no failure.** `apply.py` (25 files) on a clone of the live tree. 145 test files, then 93 again with the final patch: 641 pass, 68 fail in 34 files; each of those failing names also fails in the same clone without the patch (not examined one by one, so not proven to be clone effects). Seven files failed because of the patch and are repaired inside it (progress lines go through one announcer and a staging callback, three test harnesses, the gateway cases announce `logging`). No type check, no Rust, no Windows.
2. **Live links: the sweeps could remove them; repaired and live.** `apply-links.py` (6 files): `readDependencyConsumerPinsV1` also pins every generation a link leads into, in each consumer checkout and in everything beside it (`<short parent>/{s,c}/*` and siblings). `🚦️concurrent/🧪️tests/live-links.test.ts` runs the installer sweep and the cleanup collection on a made-up store with old, unfinished and borrowed generations: red without the repair (both remove what only a lane links), green with it. On the real tree (read only) the links name 07c216e0, 2284918e, 7af75b28, 9b2b8984, a86a75cb, a9e7944c, b2b112e7, the same set an independent Python walk finds. Cost 0.15 to 0.4 s warm, 1.4 s cold per reading; the 2 s slice after a publication may therefore defer more than before, collection under pressure has no slice.
3. **Disk: the run does not stop in good time. 5b is therefore not applied.** Six scopes, recorded sizes 1.50 to 1.81 GB, together 9.71 GB (9.04 GiB). Nothing old is freed during the run, because the lanes still link it. From 13.5 GiB free the run ends near 4.5 GiB. Admission asks only for 115 % of the next generation (1.7 to 2.1 GB), neither the 13.5 GiB floor of the Rust rounds nor the repo's own host floor (10 % of this volume, 22.8 GiB; `🛡️floor`). Today's code has the same gap; 5b adds that an MCP start without a published binary begins such a run unasked.

Proposal for 3: admission refuses a scope unless `free − required ≥ floor`, floor from `repositoryHostFloorBytesV1`. With it `ensure` refuses at once on this machine today; to complete here it needs about 9.7 GB plus the floor free.

## 9. The disk floor and why a new generation took 1.7 GB

Floor. A scope is admitted only when `free - required >= floor`, judged before each scope. `floor` is the hard disk watermark of the build gate (`resolveDiskWatermarksV1` with the machine's override, on the volume of the store), no second number. A refused scope is later: finished scopes are published, the other scopes of the run are still judged, the whole-selection step waits, and `dependencies ensure`/`sync` print the message (en, de: free, required, floor) and end with 0 without sealing the dependency stamp. A command that needs the dependencies still stops with that message. The unasked start of an MCP server does not begin below the floor and says so.

Sharing. Generations installed by Bun or adopted from a donor are APFS clones (0.34–0.37 GB private). Every 1.4–1.7 GB generation was restored from a fleet install pack: tar writes every file anew (its files have whole-second birth time = modification time). Repair (`🫂️reshare`): after each restored pack unit, every file that one of the three newest generations holds byte for byte at the same path is replaced by a clone of that file with the restored file's mode and times; the restore's own fingerprint and shape proof runs afterwards. Only on the `clonefile` platform. Bun's `COPYFILE_FICLONE` copies files below 128 KiB, so the clone is forced.

Measured on a made-up store (`fleet-fetch` install test): a restored tree holds 491,520 private bytes without sharing, 0 with it.

Not changed: the generations already on disk stay as they are; the first generation of a machine (no donor) takes its full size.

Applied live 2026-12-22 with `apply.py --apply` (34 files). Live: the tests of the changed modules pass except one in `💾️storage/🧪️tests/🌱️seeded` (source order of the gate) that fails the same way without this patch. No type check, no Rust, no Windows or Linux run.

## Files changed live by this patch set

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`, with `D` = `⚡️caching/🚀️bootstrap/📦️dependencies/`.

- `apply-links.py`: `D🔗️consumers/` (`🟦️.ts`, `🧬️schema`, three tests), new `D🚦️concurrent/🧪️tests/live-links.test.ts`.
- `apply.py`: `D💾️storage/🟦️.ts` and its `📏️work`, `🌱️seeded` tests; `D🚦️concurrent/` (`🟦️.ts`, `💾️storage`, `🧬️schema`, three tests); `D♻️collection/` (`🧬️schema`, `🧪️tests/🔣️.json` only, not its code); new `D🪜️pacing/`, `D🫂️reshare/`; `D🪞️adopt/🧪️tests/♻️resume`; `⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/` (code and test); `🎛️commands/🗂️registry/` (texts, schema, `🥾️provision`, test); `🎛️commands/🛠️dev/` (`🟦️.ts`, `mcp-native-preparation.ts`, new `mcp-dependencies.ts`); `🏗️build/⌨️command/📦️dependencies/🟦️.ts`.
- `apply.py`, outside the library: `💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/` (code, test cases), `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts`.

Not changed by either: `soundDependencyGenerationV1` and the ready receipt (`bindings.json`).
