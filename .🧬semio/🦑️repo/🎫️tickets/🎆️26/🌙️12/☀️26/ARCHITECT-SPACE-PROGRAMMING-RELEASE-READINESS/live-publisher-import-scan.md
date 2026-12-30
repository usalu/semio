# Publisher live import scan

Bun literal import scan receipt `20261228T192848941Z-97765-vp5guc` covered 2,550 renderer, 390 Store, 185 Play, 1 Architect composition and 457 S dev source files, with no parser failures. At scan and immediate recheck the production missing files were:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🔤️completions-rename-and-menu/choices.tsx`, imported by TextEditor/🟦️.tsx:15 as CompletionChoices.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🔍️sheet-view/🟦️.tsx`, imported by IconRenderHost/🟦️.tsx:13 as DrawingSheetView.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🔍️sheet-view/🧮️math/🟦️.ts`, imported by IconRenderHost/🟦️.tsx:14 as opaqueSheetColor and rasterTooCoarse.

The sheet-view owners were already assigned. Other reported paths were test-only fixtures: WorldTerrainLayer surface, World3dHost menu-key, IconRenderHost sheet-view, ShellHost pane-folds and Play Forms references. Store, Architect composition and S dev produced no missing explicit imports. The scanner includes type imports and explicit extensions; it does not prove actual Architect reachability, resolve extensionless or bare/virtual modules, or scan Rust mounts. Concurrent source changes can invalidate this observation.

Publisher already invokes individually scoped catalog and bundle targets with `--exclude-dependencies`, but that does not eliminate repository graph/source admission. No demonstrated graph-free equivalent preserves the exact owner target and publication contract. No graph or build was launched.
