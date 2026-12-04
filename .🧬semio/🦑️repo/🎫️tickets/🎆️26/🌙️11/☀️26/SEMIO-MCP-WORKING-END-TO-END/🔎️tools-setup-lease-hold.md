# 🔎️ Tools Setup Holds the Dependency Image

## Observed (read-only, processes left running)

- Waiter: `semio-hub-note-component:component:prototype` waits for `native-fixed-image:/Users/ueli/Documents/semio/.cache/b/d` (shared) behind pid 69485, a `repo tools setup all worker`, parent chain ends at ppid 1, started by the ready provisioner (`.cache/f/ready/running.json`, stage `tools`, supervisor 57710, launched 17:46).
- `.cache/f/ready/tools.log` (140k lines):
  - 480 s of `[capacity]` wait, then `Funding the dependency store: the dependencies of every scope are installed into it now`.
  - Four scopes restored from the fleet, each a 550 MB extract (`restored from the fleet … nothing was installed here`).
  - Then only counters: `native-artifact-input-read` 15.5k, `dependencies:funded-ownership:frontier` 83k, `…:list` 13k, `…:state` 16k, `workspace-edges` 4k, `javascript-source-provider(-replay)`.
  - Heartbeats `[tools] dependencies: preparing the stores … (no size known): N of 1800 s`, and `[repo] still working after 2570 s; last phase started: source.inventory.imports`.

## 1. Why the image is held, and what the counter is

- `native-artifact-input-read:N` is **not a lease**. It is a progress label that `verifyProtectedArtifactInputFilesV1` (`💾️storage/📤️publication/🌐️platform/🟦️.ts`) publishes through `control.publish({resource, mode:"exclusive"})` once per hashed chunk or per 256 unhashed files. `N` is a process-wide step counter (`nativeArtifactInputStepV1`), so 16k means 16k chunks and batches since process start, not 16k separate inputs. The `exclusive` is only the label of the activity row.
- The real hold is the whole-image exclusive maintenance of `repo tools setup all`: `setupRepositoryDependencyPublicationV1` runs `maintain()`, which funds every scope (`prepareRepositoryDependencyBootstrapV1`), retires obsolete generations and reconciles the funding. Only the wait to start is bounded (`verifiedMaintenanceMilliseconds`, 20 s); the work under the hold is not. The tools-grace sampler (`⏳️tools-grace`) also requires parent and source to be `exclusive` for the stage to count as alive. The design therefore makes the long preparation exclusive, which is the root cause the user suspected.
- Redundant work: yes. The funding was entered although `image.json` envelope (32321306624 B), the funding marker (`dependencies.json`, same bytes) and the journal (reserved/committed) were all current, and no installer ran (`nothing was installed here`). `maintain()` has no skip for an unchanged store. The sealed stamp of `🔎️mcp-startup-dependency-verify.md` only covered `repo dependencies ensure`, and the ready `dependencies` stage (done 17:16) and `tools setup` never sealed anything; the sealed key was stale anyway (`b5870f63…` sealed 16:05 versus current `873d4851…`, the generation receipts moved at 17:16).
- Progress was invisible: the step watch (`watchDependencyPreparationV1`) counted only five prefixes. `native-artifact-input-*`, `dependencies:funded-ownership:{frontier,list,readText,selection}` and `dependencies:workspace-edges` never reset the quiet clock, and the heartbeat could only say `no size known`. A silent stall bound of 1800 s therefore saw only the source-provider counters.

## 2. What triggered the run

The ready stage digests are per stage (`readyDigestsV1`). The `tools` stage hashes `🧰️tool-setup/🔣️.json`, `🧰️tool-setup/🧬️schema/🔣️.json` and `package.json`. `package.json` changed 17:05 and the tool-setup schema 17:39 (edit by another agent); the last `tools` success was 29 Nov, so the stage went stale and `tools setup all` started 17:46. Re-running the stage is legitimate (a schema edit can change the pins). Re-**funding** a store whose image, marker and sources are unchanged is not, and that is what blocked readers for 40+ minutes. The first wait for capacity (480 s) was host memory pressure, unrelated.

## 3. Fix (done)

1. **Sealed store stamp, skip instead of fund.** New `setupDependencyStoreSealedV1` (`🏗️build/🧰️tool-setup/🧷️store-stamp/🟦️.ts`, called from `⌨️command/⚙️runtime/🟦️.ts` for `tools setup all`) calls `beginSealedDependencySetupV1` (`⚡️caching/…/⚙️setup/🟦️.ts`). When envelope, pending slot, funding marker and the sealed stamp all vouch for the store, it says `dependency-store.sealed-current` (en/de), takes no lease and runs no preparation. Otherwise it funds as before and seals afterwards, only if the source key did not move meanwhile. `SEMIO_DEPENDENCIES_VERIFY=full` bypasses. The stamp module got a second contract file `storeFile` (schema-first, `dependency-store-stamp.v1.json`) so sealing the store never vouches for `repo dependencies ensure` and the reverse.
2. **Progress names its size.** The step policy now counts the `native-artifact-input-{verification,stage,read}`, `dependencies:funded-ownership:{list,frontier,readText,selection}` and `dependencies:workspace-edges` counters; a counter may carry `N/T`. The heartbeat reports `16386 steps counted` or `1525 of 9000 steps` (en/de) instead of `no size known`.
3. **Informative waiters.** The lease wait notice and the timeout text append what the holder publishes in its standing row: phase, steps counted of the total and seconds since its last progress, for example `; it is working on native-artifact-input-read (16386 counted), last progress 0 s ago` (`blockerWorking`, `blockerCounted`, `blockerCountedOf`, en/de).

## 4. Tests

- `🧷️store-stamp/🧪️tests/🟦️.ts` (3 tests): nine-case language-agnostic decision table `🔣️.json` reproduced by the independent Python `🐍️.py`, plus the never-seal-without-a-key and bypass-reads-nothing laws.
- `🧷️stamp/🧪️tests/🟦️.ts`: the store stamp is its own file (10 pass).
- `📈️step-progress/🧪️tests`: fixture rows for the new counters, `N/T` and the unit detail lines, verified by the Python oracle; a heartbeat test with both languages (15 pass).
- `🧭️order/🧪️tests/🟦️.ts`: blocker-progress fixture with an independent Python rendering (81 pass).
- Not run: the three-platform matrix, `repo typecheck`, and a real tools-setup run (the live worker was not touched). The pre-existing failure of `📸️observation/🧪️tests` (stale source-text assertion about the runtime dispatch) is unchanged.

## 5. Not done, and why

- The long preparation is still exclusive when the store really changed. Splitting `maintain()` into a shared preparation and an exclusive commit means redesigning the funding owner (`withMaintenance` custody, the tools-grace proof that requires exclusive parent and source, and the funding-move retry), which is larger than this change; it needs its own ticket. With the stamp the common case, an unchanged store, no longer takes the hold at all.
- No new refusal bound for waiters: a waiter keeps waiting while the holder shows progress and now sees the progress; a stalled holder is still handled by the existing freshness and reclaim policy and the step stall bound (1800 s of no counted progress, which now actually sees the counters).
- The first run after this change still funds once (the stamp is stale), then seals. The live worker 69485 and the waiting component build run the old code until restarted.

## Shared preparation, exclusive commit

### The helper

`sharedPreparationExclusiveCommitV1` (`⚡️caching/…/📤️publication/⚙️setup/🤝️commit/🟦️.ts`, limits in its `🔣️.json`: 3 re-stagings, 30 s exclusive window) is the one place that owns the pattern:

1. **Prepare under shared access.** Collect, hash and stage per key (`prepare(keys, staged)`); the phase `preparing-shared` is published with mode `shared`, so readers of the image proceed.
2. **Commit under a short exclusive window.** `exclusive()` re-reads the fingerprint first. Unchanged: `commit` runs atomically (a rename or swap plus the marker write) and the window is measured from the moment the lease is held, not from the wait for it; exceeding 30 s refuses with `caching.shared-commit.window-exceeded`.
3. **Conflict.** A key that appeared, vanished or changed (`sharedCommitDeltaV1`) closes the window at once, publishes `restaging-shared` and re-stages only the delta under shared access, then tries the commit again. After the third re-staging it refuses with `caching.shared-commit.conflict`.
4. **Waiters** see the holder's phase in its standing row (`committing-exclusive`, `restaging-shared`, `preparing-shared`) through the existing blocker text; the new lines `shared-commit.{preparing,restaging,committing,conflict,window-exceeded}` are in the caching catalog in English and German.

### Wired now

- `setupRepositoryDependencyPublicationV1` takes an optional `revalidate` and asks it once the exclusive custody is held and before the long preparation; `setupDependencyStoreSealedV1` passes a re-check of the sealed stamp. A run that waited behind a sibling no longer funds again a store that the sibling already funded and sealed. This is the commit-time re-validation for the funding.

### Audit of every production `withExclusiveMaintenance` user

| User | Work under the lease | Verdict |
| --- | --- | --- |
| tools setup funding (`⚙️setup`, producer `completeRepositoryDependenciesV1`) | collect, hash, verify, install, retire: minutes | The only long hold. Re-validation wired; staging still exclusive (below) |
| `store/🟦️.ts` `repositoryCacheStoreMaintenanceOwnedV1` and graph fixture `withMaintenance` | generic carrier of the funding body | Long only through the funding body |
| `♻️reset` (whole-cache reset) | delete and recreate; the deletion is the work | Inherently exclusive, bounded by retirement windows |
| `📏️headroom` (graph, optional) | retire recomputable files | Inherently exclusive; already withdraws and re-validates (`withdrawWhen`, `maximumRevalidations`) |
| `📐️layout`, `🎟️reservation`, `📇️format`, `📜️history`, `🟨️.mjs` optional headroom | ledger or marker reads and one journal write | Short; nothing to split |
| `💾️cache/💾️volume` | runs on the child volume under shared image operation; the kernel EX is the child's | Already shared at the parent |
| `🧱️fixed`, `🍎️image`, `🌐️platform`, `🧹️whole`, `🧹️cleanup` | implement or forward the port | Not users of long work |

### Not done

The funding's install and verification still run inside the producer's kernel-EX custody (`withNativePlatformProtectedMaintenanceParentV1`, a closed protocol with `exclusive`-only tools-grace proof). Moving them into a private staging directory plus an atomic swap needs the producer to stage outside the image and the image to accept a swap; until then the helper is wired only at the commit-time check. Nothing else holds a lease across long read-only work, so no further user needs the helper.

### Tests

`🤝️commit/🧪️tests`: six-case language-agnostic table `🔣️.json` reproduced by the independent Python model `🐍️.py`; a ten minute virtual preparation with 600 shared reader ticks, none refused, exclusive window 250 ms; a commit-time conflict that re-stages only the moved key and publishes the phases in order; the delta law. `🧷️store-stamp/🧪️tests`: a sibling that sealed meanwhile is noticed under the lease. Run with the pinned bun (11 and 4 pass); `repo test-file` was blocked by an invalid `🔬️test-file/🔣️.json` policy of another edit. `repo typecheck` and the three-platform matrix were not run.
