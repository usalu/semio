# 🚏️ Landing order: third step of the change-set gate

Written 31 December 2026, 06:32. Read in the source, not tried on a running machine.

| | |
|---|---|
| Stage | `third-step-of-set-gate-3-stage`, sum 77adf8e8789db812…, 2 files, one landing step |
| Files | `🤝️shared-worktree/🧩️change-group/🟦️.ts`, `🧩️change-group/🛬️arrival/🏃️check/📜️script.ts` |
| Papers | 7 of 7 test files, OFFICIAL yes, 04:04; would-promote ok, 04:03. Types: run with joint check 24, result not known to me; now part of `gate-of-change-sets-whole-CHECK-ONLY` |
| STOP | worktree 2; contract, rust and native 0 |

## Who loads the two files on machines whose sync runs

| Program | When it takes the new text | What it does with it while the switch is off |
|---|---|---|
| `agent` role of the sidecars, every machine | at its next start; a running one keeps the old text | `guardOffV1` once: releases complete sets of a guard that worked before. On machines without open sets: nothing |
| the spool sweep in the role that runs it (`recoverHoldsV1`), every machine | at its next start | frees holds whose owner is gone. New: a set that a compile gate has refused is not judged again. No such set exists, no gate runs |
| `repo land`, every machine where somebody lands | with the next call | the same steps; no gate is passed in, so every release goes as before |
| settle and arrival on the hub | at the next start of the hub's `agent` role | they only observe |
| the arrival check on the hub (`🏃️check`) | **at once**, it is a new process for each question | the search for importers gains two optional inputs that today's caller does not give |

The native sync program does not load them (class native 0). No restart is needed for the landing; none is asked for.

**Two texts at the same time:** an `agent` role with the old text and a `repo land` with the new one write the same group log. The new text adds a value (`compile`) for why a set is held; it is written only when a gate has judged. So the old text never meets it while the switch is off.

**Way back:** the rollback that `apply-stage.py` names. Nothing in the group log has to be undone.

## For the switch, later

The mode is read when the hub's `agent` role starts. After the switch file says `asked`, that role has to be started anew **on the hub only**. The commands `begin` and `publish` read it at each call.
