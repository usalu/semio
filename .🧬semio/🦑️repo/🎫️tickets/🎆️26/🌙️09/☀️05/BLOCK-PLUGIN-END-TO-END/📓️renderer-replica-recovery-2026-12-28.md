# Renderer files missing after replication, 28 December 2026

Shipped renderer sources on this machine imported files that had never arrived, so the site build would have failed. `g1-m21` holds every one of them. Eight of nine importers compared were byte-identical to that machine; the ninth, `World3dHost`, is newer here. Other peers hold differing versions of some files.

Every file was read through `repo fleet mesh call g1-m21 read`, checked against its reported SHA-256 and created only where absent. `editor-input/menu.ts` (sha256 564586c52d23) was restored first, from the version that g1-m03, g1-m07 and g1-m21 share. Reported as blocker g1-m16-1180.

| File | SHA-256 start | Result |
| --- | --- | --- |
| `🖼️IconRenderHost/📤️export/📐️dxf/🟦️.ts` | 08723904e8ed | created |
| `🖼️IconRenderHost/📤️export/📖️drawing/🟦️.ts` | 3964ad7e26f3 | created |
| `🖼️IconRenderHost/🔍️sheet-view/🧮️math/🟦️.ts` | ce8b6c34e59a | created |
| `🛠️ShellHelpers/📷️picture-import/🧭️webp-orientation/🟦️.ts` | b60daaf38db2 | created |
| `✏️TextEditor/🔤️completions-rename-and-menu/choices.tsx` | 8287b1592d6e | created |
| `🌐️World3dHost/🔲️shot-frame/🟦️.ts` | 34f3cf766f0f | created |
| `🌐️World3dHost/🖼️last-picture/opening-progress.tsx` | ea6c2d041075 | created |
| `🏛️ShellHost/🪟️pane-folds/🟦️.ts` | 92aac91f73d0 | created |
| `🖼️IconRenderHost/🔍️sheet-view/🟦️.tsx` | 73d48b853689 | created |
| `🛠️ShellHelpers/🌳️tree-windows/history-shortcuts.ts` | 5ccda75436c4 | created |

This proves that the imports resolve. It does not prove that the renderer type-checks or builds.
