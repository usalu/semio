# Editing product gaps: five fixes (2026-11-28)

Run: `JOURNEY=editing bun journey-editing.ts en|de` from the workspace root, host 6081, wasm rebuilt and staged. Result: **en 26/26, de 26/26** (`🗑️generated/gaps-editing-{en,de}.log`). Earlier attempts died when Chromium was killed under swap pressure (browser closed) and were repeated.

## 1. Shift+Ctrl marquee resolved to additive
Root cause (not the modifier mapping, which was correct): the marquee merged raw **instance ids** against a selection of **target ids**. A kind drawn as several instances (one per copy) toggled every extra copy, so an invertive marquee over a selected kind ended as additive.
Fix: `mergeMarqueeInstanceIds` (World3dHost `🎯️marquee-and-bridges/🟦️.tsx`) collapses hits onto `interactionId`, runs the five-word algebra on targets and tells the result back as every rendered instance of a merged target plus merged targets nothing renders. Used by `🎛️marquee-and-gumball/🟦️.ts`.
Unit: `🧪️tests/🧩️component/marquee-merge.test.ts` with fixture `🧫️fixtures/🎯️marquee-merge.json` (8 cases, lodash `union/difference/xor` oracle gives the same output). Journey: shift+ctrl over both kinds inverts, over the unselected kind adds, over everything clears.

## 2. Hover did not broadcast
The manifest declares `interactions[rows].hover {enabled, broadcast, channels:[pointer]}`, but no table published hover. Fix: `TableHost` publishes a coalesced `interactionHover` on row enter/leave when the scene is domain-bound (`tableHoverActionArgs`, clears on leave and on unmount). The Grid scene now names every instance of the hovered kind in `hoveredIds` (new framework `world3d_selection_json_with_hovered_ids`, re-exported by `semio_plugin`; `hovered_instance_ids` in the Grid window). The sourcing app answers a Hover with a Grid-only repaint scope (`interaction_scope`).
Unit: vitest `📊️Table/🧪️tests/🐁️row-hover` (+ fixture), Rust `a_hovered_kind_highlights_every_instance_drawn_for_it`. Journey: hover a Pool row, the Grid's `data-selection-json` names the kind and its instances, the canvas hash changes, hovering an uncurated kind lights nothing, leaving restores the canvas.

## 3. `hostEvent`
The verb is injected into every app by the framework (`try-build-definition`), and the runtime already ends the program-side gesture of the window (`end_window_gesture`). Sourcing owns no program-side gesture, so no Rust `host_event` is needed; the declaration is framework-wide, not dead. The real gap was client-side: an in-flight Grid marquee survived a blur or lost capture and committed (or picked) on release.
Fix: `watchWorldMarqueeAbort` / `swallowWorldMarqueeRelease` (World3dHost `👆️pointer-and-drop/🔶️active-utility/🟦️.ts`): focus leaving the host, window blur, capture lost before any release and Escape end the marquee, release the pointers and swallow the one following release. Unit: vitest `🧪️tests/🌫️marquee-abort` (5 tests). Journey: blur and a lost capture mid-drag leave no selection after release; the next marquee still works.

## 4. Unknown granularity gave no refusal
The guest fault (`interaction.granularity-undeclared`, framework notice in en/de) never reached the person: the verb runs as a spawned job and its fault does not come back as a notice. Fix at the shell: `undeclaredInteractionFaultV1` checks `setInteractionGranularity`/`setSelectionMode` against the declared `AppDefinition.interactions` before dispatch and shows the framework's typed notice (`program-dispatch`). Also added `guestRefusalFaultV1`, which turns an `action-guest-refused: <code>: …` rejected result into the same typed notice (previously treated as applied).
Unit: vitest `🛠️ShellHelpers/🧪️tests/🚫️guest-refusal` (5 tests, fixture `🚫️guest-refusal.json`, en and de texts). Journey: the notice with the granularity name appears in en and de (recorded with the new kit helpers `recordNotices`/`noticesSeen`).
Open: the guest-side refusal of a spawned interaction job still produces no notice of its own; the shell pre-check makes it unreachable from the UI.

## 5. Escape with the Grid focused
Not a Grid defect: Escape is layered by design (`ShellHost` keydown): it first ends an active utility/tool, then the keybinding clears the selection. The Grid had its marquee tool armed in the observed case. With no tool armed one Escape clears the selection with the Grid focused (verified). No code change; the law is now proven: first Escape disarms the marquee tool and keeps the selection, the second clears; with no tool armed one Escape clears.

## Descriptors
Rebuilt `semio-hub-sourcing-component` (`NATIVE=1 rebuild-sourcing-retry.sh`, third attempt; earlier ones failed in a peer's half-edited stdio crate), staged `sourcing` only (module wasm absent from `native-wasm`), copied `🛂️.descriptor.semio` and `🔣️.json` into `🌎️hub/🧩️compositions/🪵️sourcing/🧩️component/`. The descriptor diff is the peer's interaction-notice change, not mine.

## Files
Framework: `World3dHost/{🎯️marquee-and-bridges,🎛️marquee-and-gumball,👆️pointer-and-drop/🔶️active-utility}`, `📊️Table/🟦️.tsx`, `ShellHelpers/🛣️route-and-chrome/🟦️.tsx`, `ShellHost/…/🚀️program-dispatch/🟦️.ts`, `🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs` and `🔌️plugin/🦀️.rs`; new tests listed above. Sourcing: grid window `🦀️.rs` + unit test, `🧩️sourcing-app/🦀️.rs`. Ticket: `journey-editing.ts` (+4 steps and a hover/granularity/marquee extension), `journey-kit.ts` (2 helpers).
