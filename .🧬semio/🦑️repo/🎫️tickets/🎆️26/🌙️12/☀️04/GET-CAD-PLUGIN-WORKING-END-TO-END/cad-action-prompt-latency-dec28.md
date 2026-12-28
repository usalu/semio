# CAD action-to-first-prompt latency trace

## Evidence

The existing trusted Chrome run `20261228T045233596Z-88972-zamiij` measured all 21 actions between 340 and 642 ms (the copied result rows show no single fixed plateau). I did not start another browser or compiler.

`framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx:511-521,709-716` calls the selected row callback directly from pointer-down, then clears the search draft. The only queued work there is a microtask to release the duplicate-click guard. There is no debounce or timer.

`framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx` adapts the catalogue callback; `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts:332-345,372` forwards stable actions into `dispatchShellInput`. Ordinary `setActiveTool` is not routed through `inLineOrder` (that lane is reserved for `LINE_TURNS`); it does not wait on a debounce. The command funnel and action dispatch contain async ownership/ledger work, but I found no fixed sleep on this route.

CAD `startTool` is handled in `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🤝️engagement/🦀️.rs:431-446`. It starts the interaction, attaches the pane scene, publishes the transient state, then requests a preview-result hop. The hop in `🎮️commands/🔮️preview-result/🦀️.rs:23-37` uses `delay_ms: 0`; this is an immediate dispatch, not a configured delay. `startTool` calls `inject` (line 443), which attaches the scene; `engagement_emit` then calls `result_hop` (lines 43-52), whose `want_result` attaches it again. `cad_attach_scene_on` in `🧰️kit/🦀️.rs:1198-1224` uses a revision-keyed `scene_index` cache, and `refresh_picks` only prepares edge-blend results for held picks. This is a duplicate attach call, but source evidence does not establish duplicate expensive scene construction on a fresh line/shape tool; the scene index is cached. I cannot attribute the measured latency to a pane recomputation without per-stage timing.

## Finding and next check

No deterministic debounce or fixed batching interval explains the 340–642 ms range. The source path is synchronous at the catalogue pointer boundary and then waits on the ordinary shell/guest action lifecycle before React can expose the first prompt. The data available does not isolate whether guest execution, Wasm/bridge transport, or the next render accounts for most of that interval. Do not remove scene attachment based on this evidence alone.

For a language-neutral regression, add a small fixture around the existing action-to-prompt contract with an injected monotonic clock and event recorder: trusted `select` must emit exactly one `startTool`; the first prompt event must follow the applied guest outcome; no timer/sleep event may occur in between; and the engine-reported delay stays zero. Record timestamps at pointer callback, shell dispatch entry, guest handler entry/exit, and first prompt render in the same fixture so any later optimization targets a measured stage. Keep the existing browser run as an end-to-end witness; this fixture need not invoke a browser or compiler.

## Selector-path correction

The probe in `production/cad-tool-starts-run.mjs` timestamps trusted clicks only inside `[data-slot=window-action-pane] [role=treeitem]`, and `production/checks-lib.mjs` opens the Actions pane and selects the exact title. The 340–642 ms measurement is therefore on the Actions tree / WindowCataloguePane path, not WindowSearch. The WindowSearch source observations above are contextual only and must not be used to explain this interval. CAD action dispatch and the zero-delay preview hop remain on the measured path.
