# 🚑️ Crash recovery: live's `guest-recovery` and the frozen tree's restart-resume (2026-12-24 12:51)

Coordinator's decision: live's `guest-recovery` stays; what it lacks is ported into it as a separate patch (content). Read only, nothing run.

Paths below `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`.

## First: live's recovery is not mounted
`useGuestRecovery` and `GuestRecoveryNotice` (`🏛️ShellHost/🚑️guest-recovery/🪝️hook/🟦️.tsx`, 11:04) are imported only by `🧪️tests/🖱️shell-restart`. Live's lifecycle file no longer has its own `onPluginInstancesLost` effect. So live, as of 12:51, restarts nothing after a lost instance. Either its owner is still wiring it or it has to be mounted; the landing tool stops batch 2 until a production file calls `useGuestRecovery(`.

## Files
| Side | File |
| --- | --- |
| live | `🏛️ShellHost/🚑️guest-recovery/🟦️.ts` (`GuestRecoveryV1`: restart, crash limit, edit replay, texts), `…/🪝️hook/🟦️.tsx` (port: `documents`, `close`, `create`, `adopt`, `reopen` through `🔗️document-rebind`) |
| frozen (`/private/tmp/l2`) | `🏛️ShellHost/🚀️plugin-lifecycle/♻️restart-resume/🟦️.ts` (`lostDocumentsV1`, `resumesViewV1`) and its test |
| frozen | `…/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts`: the `onPluginInstancesLost` effect (line ~195-215), `previous` in `establishPrimarySession` and `establishPrimaryWithShardRetry`, the `pluginActorTraps.subscribe` automatic restart |
| frozen, stays in the merge | `🔌️PluginRuntime/🛰️runtime-singletons/actor-trap.ts` (`createActorTrapRegistryV1`), `🏛️ShellHost/🖼️canvas-footer/🔸️canvas` (restart / open-new card), `onActorTerminal` |

## What live's version already does
Reopens the lost documents (with held archive and replay of unwritten edits), keeps session, layout and spawned programs, limits repeated crashes, offers retry and a copy. **Reopening is not missing** (the earlier message said so; that was wrong). A trap-card or automatic restart ends in `shardLost`, so it reaches live's recovery once mounted.

## What is missing in live's version
1. **Open a new document.** `pluginActorTraps.restart(id, true)` records it and `takeFresh(id)` reads it once; live never calls `takeFresh`, so "open new" reopens the same document and a document that traps the guest cannot be left.
2. **Never-saved work.** With no document session to reopen (and not "open new"), the frozen tree shows `ui.plugins.recovery.unsavedDocument`; live starts the successor empty and, by reading, says only "restarted".
3. **To check, not certainly missing:** `predecessorClientInstanceId` (the frozen reopen passes it, live closes first and does not); live replays unwritten edits, so after a terminal failure the replay may repeat the failing edit while the lifecycle notice says `lastChangeLost`.

After the port, `♻️restart-resume` and the `previous` parameter are dead unless used: remove them.
