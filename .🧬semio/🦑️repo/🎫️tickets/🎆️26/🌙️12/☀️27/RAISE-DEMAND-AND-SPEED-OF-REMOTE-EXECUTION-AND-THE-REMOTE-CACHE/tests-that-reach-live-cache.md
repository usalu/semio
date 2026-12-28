# 🧪️ Tests that can write into the live cache partitions (27 December)

**How they were found:** 6,672 test files in the repo modules, the process module and the MCP module were searched for a call of one of four path functions with a folder of their own, beside a temporary folder and a write. 25 candidates; the ones without a safeguard were read. Nothing was run. A test that gets there through other product code is not found this way.

**When it happens:** in a run from a source snapshot (`repo test-file`, also through `repo fleet run`). Checked without writing: with the environment of such a run, `repositoryCachePartitionRootDataV1`, `repositoryPartitionBaseDirectoryV1`, `repositoryCacheControlDirectoryV1` and `machinePathV1` all resolve a fresh temporary folder to the live tree.

Paths below `📚️library/`.

| Test | What it would write on live |
|---|---|
| `🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts` | empties the anchor or the image of `p` (happened on 25 and 26 December) |
| `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-independent-fit.test.ts` | overwrites `image.json` of partitions |
| `🏗️build/🌡️host-capacity/🧪️tests/🛰️planned-grant/🟦️.ts` | folders in the lease partition, a folder named `fixed.dir` |
| `🏗️build/🕸️graph/🧮️derived-nodes/🎯️task-state/🧪️tests/lease-admission.test.ts` | the same |
| `🏗️build/🧭️invocation/🏃️run/🧪️tests/recording-admission.test.ts` | the same, also in the graph partition |
| `🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/🤲️reader/🧪️tests/lease-admission.test.ts` | folders and a fixture file in the graph partition |
| `⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts` | folders in the control directory |
| `🏗️build/🕸️graph/🧮️derived-nodes/🧪️tests/🎯️task-state/🟦️.ts` | folders in the lease partition |

Harmless by reading: `🎛️commands/🛠️dev/📸️cut/🧪️tests/overlay-tools.test.ts` only compares paths; `📤️uploader/🔒️ownership/🧪️tests` stops by itself when its folder is not private; `🧪️tests/🎚️tool-configuration-ownership` uses the repository root on purpose. Four more remove the variables themselves. Six use only paths outside the partitions (`.cache/f` and similar), which such a run also sends to live, but not into a partition.

The receipts of the other partitions on the hub are intact.

`foreign-root-stage` closes this way for all of them.

## Added by others

- The main session also banned `🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts` and `🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts`. The search above had missed both.
- Traces of the lock test on workers (worker-readiness, from records only): none seen on g1-m15 and g1-m02, Cargo works there. g1-m11 is open: it had no `r` at 12:52, only `r.orphaned`. Somebody on m11 would have to look at `.cache/b/r.orphaned/m/cargo` and later at `.cache/b/r/m/cargo/lock`.
- Correction by worker-readiness: the machines to look at for the lock test are m07, m11 and m02. m15 only accepted the job and then declined it.

## The 24 places that build a cache path themselves (27 December, 15:40)

List by fast-landings: `../FAST-LANDINGS-AND-TESTS/spelling-24-places.md`. Read here because they could be urgent:

- `🏊️pool/🧩️image/🟦️.ts` 256 and 264 (`.cache/b/r`): retires leaked lane images. It needs the ledger in the same folder and stops when none is there, skips claimed, held and mounted lanes, and leaves a partition with a home image alone. With a wrong root it finds nothing. Not urgent.
- `🏛️sealed/🌱️recovery/🏃️run/🟦️.ts` 17: makes a new private folder below `.cache/f/tmp` and removes only that one. Not urgent.
- Not read: the five that may write a status file (`🧱️held-puts` 65, `👷️agent/🎭️roles` 51, `🧭️replica` 124, `🩺️why-not-ready` 174, `🖥️hosts/🛰️sidecar` 40) and where their root comes from. First step of the stage for the 24.

Order: after `partition-move-guard-stage` and `partition-delete-guard-stage`. Without `rustc-gate/🚀️ensure` (removed by fast-landings) and without the resolver twin `🟨️.mjs` (the test is wrong there).

## 27 December, 23:35: tests that can collect the real `~/.l`
- **`🧾️ledger/🧪️tests/🔮️sqlite/🟦️.ts:36`** (shown): `collectCacheV1` with the real ledger, `undeclared`, `dryRun:false`; root `host` = `homedir()/.l`. The real entries stood in its output. Nothing was deleted: the test's clock is 1970-02-16, so everything real looks new. Run several times tonight by me and an agent, and by nobody knows whom before.
- **`🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts:87`** and **`🧹️cache-gc/🧪️tests/🎭️stage-overlays/🟦️.ts:29,126`**: suspected, being read.
- All entries of `~/.l` on the hub were still there at 23:35.
- Repair: `tests-keep-out-of-home-stage`. The files are off my own lists.
- **Read to the end (23:55):** only `🔮️sqlite:36` is dangerous. `🪣️stage-sweep:87` does nothing to `~/.l` today, only because `🏃️runner/🟦️.ts:446` skips `source-snapshots`; banned as a precaution. `🎭️stage-overlays` (own ledger, `hl` in the test folder) and `♻️input-store/🧹️eviction` (own ledger, one area) are harmless.
- Hub run records back to 27 December, about 04:30: `stage-sweep` started at 09:13 and 17:41; the others only named. My own runs of `🔮️sqlite` with the real home: about five, 23:25 to 23:35.
- **`🧹️cache-gc/🧪️tests/🟦️.ts:262`, the main test of the clean-up (found 23:50): the worst.** Real ledger, REAL clock, `undeclared`, `dryRun:false`: deletes in the real `~/.l` what the ledger does not know and nobody used for 7 days. The case expects an empty list of removals, so green means nothing went. Hub, tonight in my check: green.
- **Full table (agent, by reading):** removes real: only `cache-gc/🧪️tests/🟦️.ts:262`. Reaches the real `~/.l` without removing: `🔮️sqlite:36` (1970 clock), `:115`, `:152` (dry). All others: own ledger, workspace only, or a made-up home.
- `🪣️stage-sweep:87` on m11, m20, m08 and the hub (25 and 27 December): removed nothing; `source-snapshots` is skipped before any folder is read (same runner text from 25 Dec 01:02 to 27 Dec 23:27, `31e317f1c9e5`; hub record of 17:41: the case ended after 6 ms).
- **Closed for the main test (main session, about midnight):** the two worker runs (m11 on 25 Dec 06:45:54, m02 on 26 Dec 17:46:10) passed the case at line 262, so nothing was removed. The proof runs of the guard only inside `trial-59-41/box.sh` with a box of their own.
