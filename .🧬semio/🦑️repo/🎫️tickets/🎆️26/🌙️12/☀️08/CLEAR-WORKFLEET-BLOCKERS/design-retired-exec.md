# Design: retired workers execute (WRV round 2, 14 Dec)

M = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`. Written during the freeze of flight 84b; nothing is implemented. Start on the first line matching `^- FLY[0-9A-Z]+ [0-9][0-9]:[0-9][0-9]: FLIGHT 84b VIEW READY`.

## Problem
Retirement (`retired.json`) protects receivers from stale-base puts. Receivers already refuse puts of a retired origin (`🔁️replica/🧪️tests/🚷️retired-puts.ts`), and only a probation breach retires again. But the topology gives `build-agent` `onRetired: "stop"`, and `sidecars/🟦️.ts` (line 312) and the Rust twin `🔁️replica/🧷️sidecars/🦀️.rs` never start a child unless `onRetired == "run"`. The readiness sidecar, the pool and the graph role live under `build-agent`, so a retired worker publishes nothing and takes no offload. 15 of 17 workers are idle for that reason.

## Decision
Retirement means "never publishes", not "does nothing". A third mode:

| `onRetired` | Starts while retired | Meaning |
|---|---|---|
| `stop` | no | waits with the replica (compile-health, scheduler, cache: they scan or serve the whole tree) |
| `run` | yes | writes nothing to the tree (fleet-mesh, healer) |
| `execute-only` | yes, only when retired by record (`retired.json`) and the checkout follows | executes offloaded jobs and tests on its replica checkout and returns results through the scheduler; the replica guard refuses any put of this origin |

`execute-only` is NOT started when sync is switched off (`sync.json` enabled:false, the m08 case): the checkout then does not follow and results would come from a stale tree. So the supervisor's single boolean `retired` becomes a closed value `Retirement = none | record | sync-off`:
`none` starts every wanted child; `record` starts `run` and `execute-only`; `sync-off` starts `run` only. `Gate.parked` stays `retired != none` (health.json unchanged); `health.json` roles gain `retiredMode` (the child's mode) so the board can show "running, execute-only".

## Schema first (`🗺️topology/🧬️schema/🔣️.json`, `🗺️topology/🔣️.json`)
- `SidecarChild.onRetired` enum becomes `["stop","run","execute-only"]`; the description (EN/DE pair, as the existing text) states the three modes and the sync-off exception.
- New `Policy.retiredModes` table: per mode `{en, de}` reason text, e.g. execute-only: EN "Runs offloaded jobs against the replicated checkout; its puts are refused while it is retired." / DE "Führt ausgelagerte Aufträge gegen den replizierten Arbeitsbaum aus; seine Puts werden abgelehnt, solange er stillgelegt ist." stop and run get their texts too. The `status` verb and the fleet board read this table; no text lives in code.
- Topology value: only `build-agent` becomes `execute-only`. `build-scheduler`, `build-cache`, `compile-health` stay `stop`; `fleet-mesh` stays `run`.

## Both twins, vectors and oracle
- Vectors `🗺️topology/🧪️tests/🧫️retired-modes.json`: rows `{mode, retirement, healthy, afterStart, expected:"start"|"wait"}`: the 3 x 3 modes with healthy true/false and before/after `startAfterSeconds`; plus rows for the health `retiredMode` field.
- Oracle: Python function in `🗺️topology/🧪️tests/🐍️.py` (independent: a table lookup, no shared code) validating the enum and recomputing every vector.
- TS twin: `🔁️replica/🧷️sidecars/🟦️.ts` `SidecarChildV1.onRetired`, new `RetirementV1`, `tick(healthy, retirement)`; test (red first) in `🧷️sidecars/🧪️tests/🟦️.ts` runs the vector file; the existing test "a retired origin starts only the children whose onRetired is run" is extended, not replaced.
- Rust twin: `🧷️sidecars/🦀️.rs` `Child.on_retired` accepted values, `Retirement` enum, `tick(healthy, retirement)`; callers in `🏃️daemon/🛟️supervise/🦀️.rs` (`retired` argument at lines 206, 270, 272 become the enum; the three `!retired` gates for share/native stay `retirement == None`); Rust test reads the same vector file (red first).
- Fixtures `🧷️sidecars/🧪️tests/🧫️fixtures/🔣️.json` carry `onRetired: stop` copies of the topology; they are regenerated from the schema by the existing producer, not edited by hand.

## Readiness and eligibility
- `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` `ReadyStatus` gets `retired: null | {mode:"execute-only", sinceMs}`; the record writer fills it from `retired.json`; `liveness` stays `ready` (a retired worker that finished all 5 stages is ready).
- `🧭️replica/🪪️eligibility` (`🔣️.json`, `🟦️.ts`, oracle `🐍️.py`, vectors): a record with `retired.mode == "execute-only"` and `liveness == ready` is eligible; a retired record without that mode (sidecar stopped) keeps today's refusal. New `why` text en/de for the refusal "retired and not executing". New vectors: ready+retired eligible, working+retired not, stale+retired not.
- `fleet status` worker rows print "ready (retired, execute-only)" en/de; the ready count counts them. Schema text first, then the reader.
- Offload safety to verify before the flip (test, not assumption): the stages `native repo-mcp tools dependencies workspace` write only below `.cache`, `~/.local` and `~/Library`, which the boundary policy never replicates; a law test lists the written roots against the boundary ignore set. Offloaded job results travel through the scheduler, not the replica.

## Install and flip
The change is daemon code (Rust) and sidecar code (TS): it needs a flight, then `restart-replica` on each retired worker (gate verb), which starts build-agent on its own. No lift, no retirement edit. Operators keep nothing to do for the 8 reachable retired workers; the 8 not-in-roster ones still need Step A.

## Same pass
1. m02 layering. New leaf module `🏗️build/📸️snapshot/🪨️backing/` (schema `🧬️schema/🔣️.json` for the hosted/same decision and the prune policy, TS `🟦️.ts`, vectors, oracle) with `snapshotBackingKindV1` and `snapshotPruneBackingV1`; `🧹️disk-recovery/🔌️real` and `📸️snapshot/🧹️lanes` import the leaf; `📸️snapshot/🟦️.ts` re-exports nothing (no shim; the other importers `🏥️compile-health`, `🧹️cache-gc`, `💥️broken` command files and the snapshot tests switch to the leaf). Closure law (red first) in `🌡️host-capacity/🧪️tests/`: the import closure of `🧹️disk-recovery/🔌️real/🟦️.ts` contains no `📸️snapshot/🟦️.ts`, no `🔬️test-file`, no `🔬️typecheck`, no `vitest`. Python oracle: a small resolver that walks the same imports from the text.
2. m10 chmod guards. `🛬️materialise/🟦️.ts` lines 84, 244, 262 (`sweepDisplaced`, `holdBack`, `keepLost`), `🧱️consolidate/🟦️.ts` line 49 (`remove`), `📒️journal/🟦️.ts` line 269 and `🧷️packgate/🟦️.ts` line 90: one helper `makeWritableFileV1(path)` in `🛬️materialise` that lstat-checks `isFile()` (never a directory, never a link) before `chmod`; the Rust blob twin `📒️journal/🛢️blob/🦀️.rs` `chmod` helper gets the same check. Vectors: a directory, a symlink, a file, a missing path. Audit: `status` of the replica reports directories of the worktree lacking the owner search bit (new `facts.dirModes` count and first path, en/de text), and the existing heal stays.
3. m11 memory refusal. Schema `🌡️host-capacity/🧬️schema/🔣️.json` `memoryUnreachable` (en and de) gains `{holders}`: "The largest holders are {holders}." filled from `memory.json` `others` (top 3 by MB: command name, MB, process count; `fseventsd` named with the remedy "restart the Mac to reset it" when above 1 GB). TS `🎫️gate/🟦️.ts` and Rust `🎫️gate/🚪️selection/notice.rs` pass the same variable; vectors extend `🧪️tests/🧾️grant-record`; oracle formats the list from the vector input.
