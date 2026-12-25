# Restart-resume ported into live's guest recovery (2026-12-24, raster-content)

Patch: `guest-recovery-port-on-live.patch` (10 files, `patch -p1`; dry-run clean on live). It belongs in landing batch 2: it uses `pluginActorTraps.takeFresh` and `ui.plugins.recovery.unsavedDocument`, which only l2 has, so it does not type check on live alone. Nothing written to live, l2 or p6. The website stays on the l2 restart-resume.

## What live already does (`ShellHost/🚑️guest-recovery`)
Lost shard and dead guest (terminal Poll included, the worker posts `trap` for it) restart only the lost instance; layout, view and second programs stay; documents come back from the held archive and their folder or hub, identity checked; unwritten journal edits are replayed; the fatal input is not repeated; 2 crashes in 30 s stop it (retry, save a copy, reload); EN+DE notices; editing paused meanwhile. It covers more than the l2 version did.

## In the patch
| Case | Before | Now |
|---|---|---|
| Hook and notice | called by no production file | `useGuestRecovery` in `🔶️core`, `GuestRecoveryNotice` in the shell, `holdAutosave` in the autosave effect |
| Open a new document (trap card) | `takeFresh` never read | the lost documents are not reopened |
| Stopped because a document cannot be opened again | retry or reload only | "Start a new document"; stored files stay |
| Document that kills the guest more than 30 s after the previous crash (slow or paged load) | restarts forever | the 30 s count only work done after every document is back |
| Several documents, crash while reopening | the ones not yet reopened were forgotten | carried to the next successor |
| Program had no saved document | only "restarted" | `ui.plugins.recovery.unsavedDocument` |
| Autosave hold of a replaced instance | not released after a failed restart | released on the next adopt |

`~/.frz/planb-recovery*` does not exist on this machine, so the mount was rebuilt from the hook's signature and its mounted test, not from the original.

## Does replaying unwritten edits repeat the fatal edit? (by reading, not run)
The kept edits are what the guest had already published to the store, not the input that trapped it. If applying one of them is what traps the successor, the replay repeats it: it comes right after the reopen, so inside the 30 s, and the second crash stops the program. No loop. "Try again" replays it and stops again. "Start a new document" and "open new" now drop the kept edits of the documents left, so the document can be opened again later without them (those edits are lost).

## Landing: three changes to the tool, so that only one recovery runs
The merged tree as planned has a second path: a terminal Poll calls live's `onActorDead` and l2's `onActorTerminal`, and the lifecycle subscriber restarts on the latter.
1. `🛰️runtime-singletons/🟦️.ts`: rule `live` for both conflicts and drop l2's two `onActorTerminal` lines (the result equals live).
2. `🧱️lifecycle-state-and-install`: do not land it, keep live's file (its only l2 changes are `previous`, the resume branch and the automatic restart).
3. Do not land `♻️restart-resume` and its test.
Then apply `guest-recovery-after-landing.patch` (l2's `actor-trap.ts`: "open new" on a crash during creation no longer stays pending and discards the documents of a later loss). Left unused after that and not removed: the registry's automatic and unfinished parts, `onActorTerminal` in the shard client, `ui.plugins.recovery.lastChangeLost`. They have tests of their own and touch colour's transport work.

## Checked
The state tests of `🧪️tests/🟦️.test.ts` (15, with two new fixture timelines, SQLite as oracle) passed in plain node with a stand-in for vitest, Ajv left out. Not run: vitest, Ajv, the mounted tests in `🖱️shell-restart` (they need the landed tree), tsc, any browser. The mount and the autosave hold have no test of their own.

## Open
- "Start a new document" drops the held in-memory archive of the left documents; "Save a copy" next to it is the only way to keep a document stored nowhere.
- A new program may get the start document's folder attached; if that folder holds the fatal document it stops again (bounded).
- "Open new" on a crash during creation reloads the plugin and may open the same document again (user click each time, no loop).
- A successor whose reopen failed is not destroyed (left over in the worker).
- Paged documents over 1 MiB were not exercised: whether the shell holds their archive is unverified.
