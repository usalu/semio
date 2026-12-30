# UX audit of the procedural 2D and 3D editors (27 Dec)

By reading the live code. Nothing here was seen in a browser. Paths: `NG/` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/`, `W3/` = the sibling `🌐️World3dHost/`, `2D/` and `3D/` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/{🌀️generation2d,🧊️generation3d}/`, `…` = `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`. Line numbers are those of this evening.

## Findings

| Expectation | 2D | 3D | Where |
|---|---|---|---|
| Help on a first visit | partial | partial | Empty-graph hint with search and example buttons `NG/🟦️.tsx:396`, `NG/🫥️empty-hint/🟦️.tsx:17`; shortcut help `NG/🟦️.tsx:409`. No tutorial or introduction is declared in `2D/🦀️.rs` or `3D/🦀️.rs`. |
| Empty states | present | present | Graph `NG/🟦️.tsx:344,396`; viewport `W3/🟦️.tsx:299,815`. |
| Error states | present | present | Canvas fault `W3/🟦️.tsx:495`; node faults and blocked nodes in the outline and problem list (`NG/♿️outline/🟦️.tsx`). |
| Touch: pan, pinch, drag | present | present | Graph gesture surface `NG/🟦️.tsx:618`; viewport orbit and long press `W3/🟦️.tsx:297`. |
| Touch: context menu on the graph | missing (now 51) | missing (now 51) | The canvas is `touch-none` (`NG/🟦️.tsx:618`) and attached no long press; the menu at `NG/🟦️.tsx:488` needs a `contextmenu` event, which iOS does not raise. |
| Keyboard reach of commands | present | partial | Keybindings `3D/🦀️.rs:487`, menu bar and command search; menu by Shift+F10 `NG/⌨️flow-keys/🟦️.ts:56`. Choosing measure points needs a pointer (`W3/📐️measure-tool/`). |
| 3D gumball drag | not applicable | present | Published by `3D/…/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs:324,333`; arrow keys nudge in `W3/🟦️.tsx`. Not tried. |
| Copy and paste of nodes between documents | present | missing in live | Clipboard rows `NG/📋️clipboard/🟦️.ts:13`; 2D `2D/…/🎮️commands/✏️node-graph-edit/🦀️.rs:28`; live 3D refuses every authoring row but `setNodeParam` (`3D/…/🎮️commands/✏️node-graph-edit/🦀️.rs:61`). `release27` already has it. Rust. |
| Search in the add-node menu | partial (now 53) | partial (now 53) | `NG/🪄️catalogue-spotlight/🟦️.tsx:91`: one substring; no several words, no accent or umlaut folding. |
| What a node does, in the menu | missing (now 52) | missing (now 52) | The summary was searched but never shown (`NG/🪄️catalogue-spotlight/🟦️.tsx:296`); the list at `:269` had no combobox link, so a screen reader did not hear the active row. |
| Information on a placed node (tooltip) | missing | missing | No hover card or tooltip in `NG/`. |

## Ranking of the missing ones that are TypeScript only

1. **Long press opens the graph menu.** On a phone or an iPad without it there is no delete, duplicate, disable, copy or cluster at all. Small change. Patch 51.
2. **The add-node menu says what a node does.** With no tutorial, this is where a new user learns the palette, and the texts already exist in en and de. Includes the combobox wiring. Patch 52.
3. **Search by several words and without umlauts.** Frequent in use, cheap, no risk to data. Patch 53.

Not chosen: a hover card on placed nodes (overlaps with 52 and needs hit testing and placement on the canvas); a tutorial and 3D paste (Rust).

## State

- Live: done, with tests first. `NG/👆️touch-menu` 4/4 and `NG/🪄️catalogue-spotlight` 10/10 through `repo test-file`.
- Release: `shell-release-next/51…53` with `tests/51…53`. They apply on the series with 46b and 50 and the two touched files parse.
- **Not run yet (waiting for PACKAGED):** vitest of the patched release clone for NodeGraph against one without 51–53; the existing suite `🛣️workflow-flow-routing/🧲️catalogue-drag-and-suggestions` (my one try ran it under the wrong runner: `Element is not defined`, so it says nothing); type check; browser.
