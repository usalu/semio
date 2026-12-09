# Restart-Resilient Long-Running Commands

## Observed

`repo ./📜️script.ts dev playground sourcing react prototype --source-cut` ran 2.5 h, then yielded because a peer edited a cargo preparation source (`🗂️workspaces/🦀️cargo/🟦️.ts`). `runWithStaleReexecV1` started a nested replacement; four more nested replacements followed (load failures of half-edited modules). Every replacement captured a new source cut and redid lock settlement.

## Root causes

1. **The root command process was never pinned.** `📜️script.ts` runs through `runRootCommandWithRestartV1`. Only the build door (`runBuildWithRestartV1`) and received child invocations pin the loaded implementation. Every self-check of loaded sources (`assertCargoPreparationInputCurrentV1`, `readCargoPreparationSourceEditV1`, format-stamp `ensureCurrent`, observation `requireCurrent*`) returns early under `implementationPinnedV1()`; the unpinned root process turned a peer edit into a stale yield. The sealed store (`SEMIO_REPO_SEAL`) covers the door and its verb kernels only, not the root script closure.
2. **A replacement was a child of the failing process**, so a chain of N processes (each holding its heap and custody) grew with every restart.
3. **A restart rebuilt the command line from the original argv**, so `--source-cut` captured a new cut.
4. **Load failures spent the bounded budget** (6) with growing back-off although the cause was an edit in flight.

## Changes

| Concern | Change |
| --- | --- |
| Immutable implementation | `runRootCommandWithRestartV1` runs the command inside `withReceivedImplementationPinV1(run,true)` (process wide). A peer edit of a loaded module, moved stamp or edited preparation source no longer aborts the run. |
| Resume on the same cut | `registerRestartResumptionV1(owner,rewrite,retain)` in `🔄️reexec/🟨️.mjs`. The cut owner (`🎛️commands/🛠️dev/📸️cut`) registers `sourceCutResumeArgumentsV1` (`--source-cut` becomes `--source-cut=<digest>`, `--source-cut=gis` becomes `--source-cut=gis@<digest>`), so the replacement holds the retained cut (no capture, no new settlement). `retain(pid)` hands the snapshot hold to the supervisor before a worker ends. |
| Replace, not nest | `superviseReplacementsV1`: the process that started the command is the only parent; a replacement that needs another restart writes a request (nonce, own pid, argv, `SEMIO_*` environment delta) into a private 0600 channel file and exits 75 holding nothing; the supervisor validates (nonce, direct child pid, shape) and starts the next worker. Chain depth is supervisor plus one worker for any number of restarts. A grandchild is never supervised (`supervisionOfV1` requires the token pid to be the actual parent). |
| Half-edited loads | `settleHalfEditedLoadV1`: the failing module (`stale.path`, from `position.file`, `referrer` or the message) is waited on with the churn observation (`quietWaitMillisecondsV1`); a module edited within `recentMilliseconds` that is quiet now restarts for free (at most 20 in a row, `SEMIO_STALE_REEXEC_SETTLED`); a module that never settles or was not edited lately counts as a normal attempt. Bilingual notice `loadsettled`. |
| Schema first | `🔄️reexec/🧬️schema/🔣️.json` declares environment names, channel limits, settle policy and texts. |

## Tests

`🔄️reexec/🧪️tests/🛡️resilience/🟦️.ts` with the language-agnostic fixture `🔣️.json` (resumption, settle tables, restart chain): fixture closed under its schema with Ajv; resumption checked against an independent Python implementation; settle decisions; load failure names its module and does not spend the budget; a peer edit mid-run does not restart a pinned root command and the cut digest stays the one (the unpinned control still yields); in-process supervised chain of 6 launches with peak concurrency 1 and every replacement on the captured digest; forged, foreign or malformed requests ignored; real processes: 5 workers, each a direct child of the first process, same digest, exit code propagated, no channel file left.

Result: `repo test-file` (MCP `test_file`) 7 passed, 0 failed. Neighbouring `🧷️format-stamps/🧪️tests/🟦️.ts`: 16 passed, 1 failed in a wiring assertion on `⌨️command/📥️entry/🟦️.ts` text, which a peer changed; unrelated to this work.

## Residual risks and follow-ups

- The pin commits to modules already loaded; a module first imported after a peer edit is read from the live tree (mixed generation). Fully sealing the root script closure needs the sealed store to promote `📜️script.ts` as its own entry and start it through the trampoline.
- A restart settles the machine capacity grant the worker held (transfer worker to supervisor needs the fenced ledger handover described in `restart-supervisor-architecture-2026-12-04.md`); the replacement queues again, but reuses the cut and cached stage outputs.
- The supervisor itself stays a heavy process (it ran the first attempt). Node's `process.execve` is POSIX only and unproven in Bun, so no exec replacement was used.
- `rootCommandRetriesFreshBuildV1` retries (`retryOnConcurrentEditV1("build")`) still birth a fresh cut inside one process; only process-level restarts resume by digest.
- The generated schema document index was not regenerated.
