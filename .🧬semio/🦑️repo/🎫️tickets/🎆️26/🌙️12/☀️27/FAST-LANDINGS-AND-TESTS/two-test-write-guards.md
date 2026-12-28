# 🛡️ Two test write guards, and what one would take

Read on 2026-12-27. Nothing here is built. `G` = `🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛡️guard`, `F` = `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence` (with `test-state-guard-stage`).

| | `G` sandbox guard | `F` live-state guard |
|---|---|---|
| Question it answers | may a test write into the checkout at all? | may test code write the live repository state? |
| Refuses | writes anywhere in the declared checkout (except the sandbox and `.cache/b/o/m/tests`); `pkill`/`killall`; fixed ports | writes below `.cache/b`, `f/claims`, `f/sidecars`, `f/land-baseline` of checkout, live root, named state directory; physical paths, linked partitions |
| Modes | `off` (default), `report`, `enforce` | always on |
| Interception | Bun `onLoad` plugin rewrites `fs`, `fs/promises`, `child_process`, `bun:sqlite` import specifiers in every loaded source | `mock.module` plus mutation of the `node:fs` object; no source rewriting |
| Covers that the other does not | `bun:sqlite` writes, process kills, listen ports, a violation report with the test frame | `require`, `node_modules` importers, `Bun.file` writers, stream writers reached by any import form, Bun and Node children |
| Misses | `require`d and `node_modules` code, children, `.tsx`-less loaders are fine but `.js` is not rewritten | `bun:sqlite`, kills, ports |
| Exemptions | path prefixes | lease module for `b/l`, `b/c`; product programs a test starts |
| Cost | reads every loaded source file when on | 10 to 30 ms per test process at load 70 |

**Who uses `G`.** `guardArgumentsV1` is called by the test command runner (`🧪️testing/🎛️execution/🟦️.ts:34`) and the genuine-birth launcher, and `summarizeGuardReportV1` by the runner. It inserts its preload only when `SEMIO_TEST_GUARD` is `report` or `enforce`. No source file sets that variable; `defaultMode` is `off`. Its only runs are its own tests (`🏖️sandbox/🧪️tests`). `F` runs in every `bun test` through `bunfig.toml`.

**One guard.** Keep `F`'s interception (cheaper, always on, reaches children) and move what only `G` has into it:
1. Decisions stay one pure function over a declared table: `G`'s `writeTargets`, `guardOpenWritesV1` and `decideWriteV1` replace `F`'s `WRITES` table and `writing`.
2. `bun:sqlite`: a writable database below a protected directory is a write (`mock.module("bun:sqlite")`); the lease module stays exempt.
3. Kill and listen decisions move over as they are; the report file and `summarizeGuardReportV1` stay.
4. Two rule sets, one mechanism: `live-state` (always enforced) and `checkout` (`off`/`report`/`enforce`). Switching `checkout` to `report` first shows how many tests write into the checkout; enforcing it unmeasured would turn many red.
5. Delete the `onLoad` plugin, the three shims, and `guardArgumentsV1`'s preload insertion. The orphan and progress preloads that `G`'s preload also imports must then be loaded elsewhere (`bunfig.toml` already loads orphans).
6. The core must stay a dependency-free `.mjs` because Node children load it.

Size: about one day of work, mostly tests: the `⚖️law` cases of the sandbox are the language-agnostic vectors to keep.

## Added 27 Dec: the live fleet store (`test-state-guard-store.py`, in `test-state-guard-stage`)

- A test process writes nothing below `storeRoot` of the live `.cache/f/machine.json`; reading stays allowed.
- It may not start a program that is handed that store: `SEMIO_FLEET_STORE_ROOT` (an empty value counts) or `--store`. Checked when it starts the program (any program, also the native `repo`) and again when a Bun or Node child starts.
- An inherited variable that names the live store is dropped at the start of the test process.
- Not covered: a started program that finds the store by itself (its own `machine.json`, or the mount of the topology when that is missing); `Bun.$` and workers are only covered by the check in the child.
- `SEMIO_FLEET_STORE_ADDRESS` is no path: the network address of the store role, read to bind the topology for one rendering; it is not guarded.
