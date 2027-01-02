# 🐚️ The shell loads: one page for the decision on 2 January

Read on 1 January, 20:17 to 20:20, from live, the store and the Macs g1-m01, m07, m10, m14, m15, m16, m18. g1-m21 was not asked. Read, not run.
Paths below `📺️renderer/🧑‍🎨engine/🧱️elements`.

## What is lacking

| # | File | Author, time | Another text | What would be replaced | Who decides |
|---|---|---|---|---|---|
| 1 | `🏛️ShellHost/🗂️local-catalog/📥️artifact/generated-folder.ts` | four texts, see below | yes | the texts of the others | the authors; else the coordinating session from 8:30 |
| 3 | `🌐️World3dHost/📏️modelling/` section-source-stencil, section-uniform-opacity, section-translucent-caps | most likely g1-m21; no copy on the hub | not on the seven | nothing | standing yes, once g1-m21 is well |
| 4 | `🌐️World3dHost/🎨️mesh-render/🌫️instance-opacity/opaque-alpha.ts` | most likely g1-m21; no copy on the hub | not on the seven | nothing | as 3 |
| 5 | the name `WORLD3D_SUGGESTIONS_LONG_PRESS_V1` in `🌐️World3dHost/🔗️instance-selection/🟦️.ts` | g1-m10's unsent text of 20:15 has it (f8a8e4d2); live's is g1-m21's of 19:14:32 (84195b00), which took it out | yes | live's text | g1-m10 and g1-m21: stay or go |

Come since: `command-wire.ts` of g1-m10 (about 20:18) and `published.ts` of g1-m18 (by 20:22).

Besides the shell, by the same look at 20:22:
- **The wgpu frame worker** lacks `MediaExportNotice`, `MediaExportTerminalFault` and `mediaAppFaultNotice` in `🎬️media/🚚️lifecycle/🟦️.ts`: g1-m10's text of 18:26 replaced g1-m07's (4386). Live's `🎬️media/🌐️browser/🟦️.ts`, sent by g1-m21 at 19:10, asks for them.
- **The wgpu shell in Rust** names `🔐️linked-catalog.rs` and `🗂️artifact-dialog.rs` below `🪝️window-actions/⚙️settings-and-dock-persistence`; on none of the seven Macs, so most likely g1-m21's.
- **The wgpu program exchange** does not fit the bridge since 20:18 (4445); the two texts join without a clash.
- The framework package, the 2D board, the renderer's package and ui load whole, by reading.

## generated-folder.ts: the four texts

| | g1-m10 922605ac 18:22 | g1-m07 d112c8e9 18:08 | g1-m18 6d2a6420 17:37 | g1-m01 and g1-m21 be6ba2a9 17:11, 17:00 |
|---|---|---|---|---|
| `canKeepGeneratedFolderArtifactV1` | yes | yes | yes | yes |
| `notifyGeneratedFolderPublicationPendingV1` | yes | yes | yes | yes |
| `recordGeneratedFolderCatalogV1` | yes | yes | yes | yes |
| `recoverGeneratedFolderArtifactsV1` | yes | yes | yes | yes |
| `GENERATED_FOLDER_PUBLICATION_PENDING_V1` | yes | yes | yes | **no** |
| `LOCAL_CATALOG_READY_V1` | yes | yes | yes | **no** |
| `setGeneratedFolderCatalogReadyV1` | yes | **no** | **no** | **no** |
| `generatedFolderCatalogReadyV1` | yes | **no** | **no** | **no** |
| `ready` in what it is handed | **must be there** | may be absent | may be absent | not known |

Live asks for all eight names. g1-m10's has all eight, and every exported name of the others; it also has `publishGeneratedFolderArtifactV1`, which nobody on live uses now.

**g1-m10's alone is not enough.** It calls `port.ready()`. The shell hands `ready` over (`🛂️directory-route/🔶️catalog`, `📤️document-transfer-tabs/🔶️scope`); the wgpu side, `🎯️targets/🧊️wgpu/🗂️local-catalog/🟦️.ts`, since g1-m21's sending of 19:10:39 does not. There every recording would quietly answer "no", and the recovery would end in an error nobody catches. The shell would load; generated artifacts would not reach the catalog on wgpu.

## Three ways

- **A, proposed:** g1-m10's `generated-folder.ts`, and one line in the wgpu file, `ready: () => ready && !abort.signal.aborted,` in `catalogPort`. g1-m10's own wgpu text of 16:41 had this line.
- **B:** g1-m10's text with `ready?:` as g1-m07 and g1-m18 have it, asked with `port.ready?.() === false`. One file, but a text nobody wrote.
- **C:** wait for the authors.

A changes a file of g1-m21's that is on live; so it needs their word or the coordinating session's.

## If we do nothing, who solves it by themselves?

Brought up to date at 7:30. State of 1 January, 20:25.

| Place | By itself? | Why I think so |
|---|---|---|
| generated-folder.ts | not seen yet | asked since 16:44 (4362), no answer, no sending; new wording with the one line at 20:20 |
| section files, opaque-alpha, the two Rust files of the wgpu shell | likely | g1-m21 wrote in these places until 20:18; new files of theirs stay behind, though |
| WORLD3D_SUGGESTIONS_LONG_PRESS_V1 | likely | g1-m10 has it in an unsent text of 20:15 |
| media lifecycle | DONE, 20:24 | g1-m18's text is on live (4c56cf62) |
| the kept-artifact view of the shell, `🗂️local-catalog/🗿️kept-artifact/🟦️.tsx` | likely | g1-m21's shell host of 20:24:59 names it; asked 20:31 |
| right-click menu of the 2D board (4450), lacking `mapContextMenu` since 16:44 | likely | g1-m01 wrote the mend at 20:19, it did not arrive; asked 20:31 |
| `droppedOpeningOwnerV1` in `🏛️ShellHost/🛬️natural-file-drop/⏳️opening/🟦️.ts`, since 20:50 | open | only in g1-m15's unsent text of 18:06 (db419cc6); it would replace g1-m10's of 16:26; both asked at 21:01 |
| wgpu program exchange | open | both told at 20:21 (4445); g1-m18 sends there every few minutes and is the surer one |

**The program exchange, ready if nobody has joined it:** `program-exchange-joined-for-m18-m21-stage`, 1 file, bbcb7256, held; every line of both is in it. Base is live's text 8e4381d1 (g1-m18, 20:30:48, built on g1-m21's without their own work of 20:07); if live has moved, the stage is void. remote-exec is asked for one compile of the bridge with it.

## Order

1. g1-m21 is well (worker-readiness writes "better"); take it off `macs-to-leave-alone.tsv`; fetch and secure 3 and 4.
2. Ask `loads-whole.py` with everything laid as one held stage: nothing lacking.
3. The sum to the coordinating session, GO to fast-landings, and after the landing `shell-bell.py` says "NOTHING LACKS".

## Would the new sync program have prevented it?

By change-sets, 1 January, 20:38, tried with real programs:

- Written together with the file that names it: both are sent, in one set.
- **Lying there unsent before the new program's first start: the importer goes, the named file stays, and nobody is told.** That is a gap; change-sets adds a line for the author, "This file needs …, which has not been sent from here".
- An unsent text on another Mac is invisible to it. Once one is sent, the own one is held and the other Mac is named.
- Imports without an extension are understood for TypeScript; Rust is not covered yet. Asked for at 20:37, with the cases of this evening.
