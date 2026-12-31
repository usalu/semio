# Why the MCP server's build starts again and again on g1-m03 (31 December, read only)

Marks: **[r]** read in code, **[m]** measured (published records on the hub), **[i]** inferred. Times are local.

## Answer

1. **A finished native build is not remembered.** Every server start runs `cargo build` of `semio-os-mcp` again. Only a start whose source key equals that of the run *in flight* joins it; the others queue and build one after another [r]. The builds follow server starts and edits, not a failure [m+i].
2. **Each run is long because the last output is gone [i, the second cause, not proven].** g1-m03 had 2.3 to 8.9 GB free [m]; below 20 GiB free the collector removes every idle compiler lane to reach 22 GiB [r].

No time limit ends the build at "10 to 11 minutes" [r]. It is most likely simply the length of one build [i].

| Build (start) | What preceded it |
|---|---|
| 05:18:08 | ten servers started 05:11 to 05:17 |
| 05:30:00 | 05:28:31 four `.rs` files of the closure (ui wgpu) arrived from the hub [m] |
| 05:41:40 | a server started 05:39:12 [m]; **no closure edit since 05:28:31** |
| 05:52:50 | edits 05:44:45 and 05:48:50, a server started 05:50:25 [m] |

"Closure" = the 590 local crates of `semio-os-mcp`, matched against the fleet's journal. The third build is not explained by edits: either its key differed without an edit (`PATH` and toolchain variables are part of it, and Claude and ChatGPT both run there; or the key computation ran past 30 s, which gives a key nobody can share), or the second run failed [i].

**What decides between 1 alone and 1+2:** on g1-m03, the `output.log` of two successive builds (`.cache/f/runs` or the session's MCP log): the lane id, `cancelled source-drift`, `preparation inputs changed`, and the unit cache's removal lines between them. The same lane, kept, with full recompiles would refute 2.

## 1. The path [r]

`repo dev mcp stdio os` → `runMcpOs` (`…/📚️library/🎛️commands/🛠️dev/🟦️.ts`) → `servePublishedMcpStdioV1` (`🌉️mcp/🟦️.ts:103`). It first serves the previous publication if one is usable, then stages (`:215`) in this order:

- **catalogue** (`--catalog-target`): verified first, built only when its receipt is stale (`coalesceMcpCatalogV1`, `mcp-catalog-stage.ts`). This one does skip.
- **native program** (`@semio-tech/framework-os-mcp-rs:build`, profile `prototype`, host target): `stageNative` (`mcp-native-preparation.ts`). **No freshness check.** `mcpBinaryFreshness` is used only by `serveWarmMcpStdio`, which this path does not call.
- **component models**: not at start, only when a tool call reports one missing (`:297`).

Locks: a scheduler job keyed by source + toolchain + environment (`runMcpPreparationFlightV1`), in a serial lane (one at a time per command); an exclusive capacity key per manifest and mode; a compiler lane over the shared unit cache.

## 2. What ends such a build [r]

| Reason | Effect | Fits 10-11 min |
|---|---|---|
| the client closes its pipe (`gateway/🟦️.ts`, `stop`) | staging aborted, its cargo killed; joined waiters resubmit | at any time |
| a consumed source changes (`native-build/🟦️.ts:1484`) | cargo killed, `ConcurrentEditError`; this server's stage fails | at any time |
| sources changed while it ran (`capacity/flight.ts`) | builds again, 3 attempts, then "inputs kept changing" | adds whole runs |
| units waited for memory (`🔁️tempfail`) | runs again, no limit | adds whole runs |
| compiler out of space | collect, one retry | no |
| watchdog | 10 min only with **no** live child; 30 min with an idle tree | no |
| compiler deadline (prototype) | hours | no |
| client connect time | answered at once by the gateway | no |

No disk check precedes a `prototype` start (`admitBuildDiskV1` is for `release`).

## 3. Several servers on one Mac [r]

Same key while the first runs: the second waits and shares the result. Other key: it waits in the lane, then builds itself. After a run has ended: it builds again (cargo then decides how much). A result is stale at once when any byte of a closure crate changes, when the environment differs, or, on the warm path only, when a source is newer than the build's start.

## 4. The 3 to 7 GB

- [m] 05:50 one collection took host free from 2.47 to 8.87 GB (`collect-result-f0c8b8d32fdd.json`; 3.36 GB of it listed as content store, the rest not itemised). 05:32 gave nothing (5.0 to 4.15 GB).
- [r] The compiler image is a sparse file; freed blocks return at once on trim (`👟️kick`).
- [r] Lanes go whole: `host_need_bytes` and `plan` (`🛤️native/🗑️unit-hashes/🌊️watch/🦀️.rs:56`, `:111`; host under 20 GiB); lane images are retired at a new lane's birth below about 22.8 GiB (`reclaimIdleLaneImagesForHostFreeV1`, `🧩️image/🟦️.ts:222`). A running lane is never touched, so the victim is the **previous** build's lane.
- [i] So the fall during a build is its own output (plus swap), and the jump is that output or an older one being removed. Which function ran at which minute on g1-m03 is not visible from the hub.

## 5. The hub

Not visible here [m]: no `dev mcp` server was running, the run records reach back only to 30 December 00:00 and hold no such staging (they record `repo run`; matches are remote cargo jobs), and the MCP publication folder `dist/build` does not exist on the hub. The `~/Library/Logs/semio-fleet-*` logs name it nowhere.

## 6. The light front

`mcp-light-front-r2-stage` is in the live tree (files identical), switched off. `the-light-front-is-the-only-way-stage` is not landed. [r] Line numbers: r2 = live tree, A = the only-way stage, both under `📡️stdio/🪶️front/`.

| Question | r2 | A |
|---|---|---|
| one build for all servers | **no**: each front starts its own preparer (`🟦️.ts:237`); only the existing single flight | **in part**: shares a result only with preparations **begun after the session asked** (`🧾️prepared/🟦️.ts:20`); a later session prepares again |
| pauses after a failure | **yes, per session**: 0.25, 1, 4, 16, 60 s (`🟦️.ts:206`) | **yes, per session**: up to 300 s (`🟦️.ts:160`, `:171`; prepared schema `:12`); a new session starts at once |
| looks at free disk first | **no** | **no** (the only disk look is for model copies) |
| skips staging when nothing changed | **in part**: only the same session's later preparer just admits (`🟦️.ts:238`) | **in part**: also a session that takes a shared result; not sessions one after another |

It cures: several sessions at once building one after another (A, mostly), and memory per server. It does **not** cure: a build after each later session start (cause 1), rebuilds after fleet edits, removal of the output under disk pressure (cause 2), a build killed by a closing client or an edit.

## The smallest additional change

At `🌉️mcp/🟦️.ts:215`: leave `MCP_BINARY_TARGET` out of `targets` when the publication just admitted is usable **and** (its sources record is fresh, `cargoBinarySourcesFreshnessV1`, **or** the host is under the hard disk mark); say so in one line in both languages. This needs the sources record of the admitted publication, which this path does not read today. With it, a start with unchanged sources builds nothing, and a full Mac serves the last good program instead of building and deleting in turn. It does not stop rebuilds after real edits on a Mac with room; for that the fleet would have to hand out the program built once.

## Not verified

No build, test or server was run. g1-m03's build logs, lane records, `gc.log` and environment were not read, so cause 2 and the trigger of the third build are open. Build start times 1 to 3 are taken from the task; journal times are the hub's. Which of the edited files cargo really consumed was not checked. Lines of the stage were not run against its tests.
