# Lost shell mounts in live (raster-content, 2026-12-24, by reading)

## What is mounted nowhere, though a law expects it
Searched ShellHost, ShellHelpers, PluginRuntime and Shell for exported components and hooks that only tests use.

| Export | File | Expected place | Law |
| --- | --- | --- | --- |
| `LocalDocumentsDialogV1` | `🗂️local-documents/🟦️.tsx` | `ShellHost/🟦️.tsx` | `local-documents/🧷️shell-wiring` |
| `CurrentDocumentNameV1` | same | navigation bar in `ShellHost/🟦️.tsx` | same |
| `useDocumentTitleV1` | same | `ShellHost/🟦️.tsx` | same |
| `useGuestRecovery`, `GuestRecoveryNotice` | `🚑️guest-recovery/🪝️hook` | shell hooks and `ShellHost/🟦️.tsx` | `guest-recovery/🖱️shell-restart` (mounts it itself) |

Also lost with them: the values never leave `🔶️core` (`documentsView`, `currentDocument`, …), `activeAppTitle` is not returned by `🎮️focus-and-input`, and the autosave has no `holdAutosave`.
(`runInvokeExtensionEffect` is used by tests only too, but nothing says it should be mounted.) The search finds exports used nowhere; a mount lost while another use remains would not show.

## Origin and repair
The central files carry 11:04 and have not changed since. Authors: ticket `26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END` (host-input: documents; host-surfaces: recovery), working copies under `~/.frz`, which this machine does not have. No claim is held and no note of a repair was found.

## Patches
- `lost-mounts-on-live.patch` (5 files): all mounts, on live alone. **A batch of its own before batch 2: it needs nothing from batch 2** and touches no file of the l2n landing. Not type-checked, no law run.
- `guest-recovery-port-on-live.patch` no longer contains the mount; it stays in batch 2 on top.
- `lost-mounts-on-l3.patch` (3 files): the document mounts only. l3 still recovers through its own lifecycle effect; mounting live's recovery there as well would recover twice. It comes with l3's landing on live.
The mounts are rebuilt from the laws, component signatures and the recovery's old port script, not from the lost originals.

## Outcome, 15:50: nothing written, the patch is obsolete
- Before the patch in a clone: the shell-wiring law fails (1 of 45). With it: 45 of 45.
- Type check of the five files and their imports: 201 errors with and without the patch, the same ones (one in `🎮️focus-and-input`); none new. Canaries showed the new names are typed.
- At the check before writing, `ShellHost/🟦️.tsx` and `🔶️core` had changed at 15:42 (and `🗄️shell-uri-documents` at 15:46): the authors' own mounts were arriving, with more than the patch had. So the patch was not applied. **Do not apply `lost-mounts-on-live.patch`.**
- Live at 15:49: the four law files pass, 45 of 45. Still incomplete at 15:50: `ShellHost/🟦️.tsx` imports `🚫️unloaded-document/🪧️notice/🟦️.tsx`, which is not there, and `🎮️focus-and-input` does not return `activeAppTitle`.
- `guest-recovery-port-on-live.patch` still dry-runs clean.
- `lost-mounts-on-l3.patch` is superseded by live's versions once l3 meets them.
