# Raster React distribution linkage at 07:50 UTC

A lightweight dependency-path scan followed the Raster entry, selected React renderer and static worker URLs. It inspected 1,980 modules and found 12 absent authored imports (`20261227T075019373Z-1178-ngdh23`). Six files were outside that scanner's syntax coverage. The canonical Rollup distribution linkage command remains separately queued in run `20261227T074705667Z-91024-9y7m66`. The unbuilt site has no mounted browser evidence.

The absent routes are:

- Renderer `ShellHelpers/labels/🗺️manifest.ts`
- Renderer `BlockListHost/palette/🟦️.tsx`
- Renderer `HostActivity/🟦️.tsx`
- Renderer `editor-input/🟦️.ts` (12 reachable consumers)
- Renderer `Interpreter/table-window/table-cell-pick.ts`
- Renderer `ShellHost/document-switch/cover/🟦️.tsx`
- Renderer `LanguageSwitch/🟦️.tsx`
- Renderer `ShellHost/program-retirement/unload/update/🟦️.tsx`
- Renderer `DocumentLibrary/browser-documents/🟦️.ts`
- Renderer `ShellHelpers/saved-state/document-size/🧮️archive.ts`
- Renderer `ShellHelpers/saved-state/document-size/content-export/🟦️.ts`
- OS `store/🧮️bytes/🟦️.ts`

The editor-input path is absent from both earlier compiler captures as well as live. The React interpreter and canvas import it, and an existing focused text-editor suite refuses to load without it. Repo blocker `g1-m18-1170` tracks frontend linkage.

A repository coordination message from `g1-server` reports that new files are currently failing to sync and that a 15-file renderer repair is being prepared. The announced ownership boundary covers ShellHost, Shell, editor-input and World3dHost until 09:15 (`dba3612b23d319b5`, inspected `20261227T075048380Z-2733-5ow7bn`). The Raster work continues with the native component, the isolated text editor regression and read-only route verification. Retrieve the actual repaired source and rerun production linkage before bundling.

## 07:57 UTC recovery

The fleet's authenticated read returned exact hub contents and SHA-256 for the nine absent paths outside the announced hold (`20261227T075410153Z-17929-y80pbt`). The absent destinations were filled with byte-identical copies, using exclusive creation and no writes to the held renderer owners (`20261227T075444774Z-20649-4dfoij`). Following those inputs exposed two nested paths, the LanguageSwitch's `🔣️.json` and the DocumentLibrary browser-documents writers. Those two were recovered through the same verified read (`20261227T075619713Z-27749-x7fc2a`, `20261227T075657493Z-30698-9xdjqe`). No authored code was reconstructed and no existing local file was replaced.

The follow-up [TypeScript dependency-path audit](./site/raster-browser-source-audit.ts) parsed all 2,322 reachable modules with no syntax diagnostics. The only three remaining path absences were the held editor-input, document-switch cover and retirement update (`20261227T075728681Z-32974-vu7gan`). A prior authorized hub read witnessed all three files (`20261227T075312653Z-13560-d4gk5e`). Their live restoration remains with the coordinated renderer repair. This path audit does not replace the canonical production linkage or browser smoke.

## Coordinated owner recovery at 08:45 UTC

The hub's time references are local (CET). Its earlier mailbox message timestamped 06:44 UTC referred to the 07:40 edit it had just received. The renderer hold to 09:15 had elapsed when the recovered revisions were applied. No source under the hold was changed during it.

The now-authoritative renderer inputs were read again through the fleet gate. The World3d picture and document-switch cover were absent locally and restored by exclusive, SHA-256 checked creation (run `20261227T084353704Z-44375-ed4a7u`). The cover's newly exposed adjacent configuration was likewise restored at its exact received hash (run `20261227T084542832Z-47880-l04khf`). Present-values, input funnel, utility activation and document transfer exactly matched the authoritative owner versions and were left alone. Local-to-owner comparison showed only the missing owner changes for the artifact bridge, author utility choice and canvas release ordering (runs `20261227T084353705Z-44376-m0o9hd` and `20261227T084443873Z-45881-jmszbp`). Those three revisions were installed with checks on both the observed local and owner digests (run `20261227T084500358Z-46482-ovd5ri`).

The path and syntax audit followed 2,334 modules and reported zero missing files and zero syntax errors (run `20261227T084548796Z-48062-lk1mcu`). A neutral JSON fixture exercised actual canvas/tool-choice owners and an independent SQLite decision against six precedence cases, including physically earlier releases with newer issued sequence numbers, an unacknowledged key choice, and no known release. All six cases passed with 18 assertions (run `20261227T084717563Z-53438-b8rszu`). Both checks are unmounted. The canonical Rollup distribution linkage repeat was queued in run `20261227T084609343Z-48859-c6djlq`.
