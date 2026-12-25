# 🧭️ Browser end-to-end report: Trinity rewriting editor static site

- Suite: `app/e2e.ts`. Run it with `bun app/e2e.ts [filter,…]` (`E2E_URL` defaults to `http://127.0.0.1:6191`). Exit code is non-zero while any scenario, console error, page error or foreign request is left.
- Build under test: the folder served on 6191 (`~/.g/rewrite-dist-main`, written 24 Dec 22:01:39). Headless Chromium with WebGPU, 1600x1000 unless stated.
- Result: **71 scenarios, 57 passed, 14 failed.** 56/15 in the full run; "05 drag a rule node" then failed only because of a test fault (the save bar resized the canvas) and passed on rerun after the fix.
- Screenshots and `results.json`: `🗑️generated/e2e/`.
- The editor source changed while this ran (for example `any/🦀️.rs` 22:17, the Expression window 22:24). Line numbers below are from the tree at the end of the run, which is **newer than the served build**.

## Scenarios

| Scenario | Result | Evidence |
|---|---|---|
| 01 boot demo, prune-stubs, cap-open-ports, grow-chain by URL | pass (4) | 9/6, 4/3, 4/1, 1/0 nodes/connections; "Finished after 1 / 3 / 2 steps", "Stopped at the step limit of 32" |
| 01 picker Oscillates, picker Blank rule | **fail** (2) | picker offers only No example, Demo, Prune stubs, Cap open ports, Grow a chain |
| 01 palette Oscillates runs to a cycle | **fail** | stays "Outdated: a newer result is being computed. Finished after 1 step." for 12 s |
| 01 palette Blank rule | pass | "Finished after 1 step. Step 1 of 1" |
| 01 `?example=oscillating` | **fail** | shows the demo result, no cycle |
| 01 picker switch demo to each other example | pass | each expected outcome line reached |
| 01 picker switch Cap open ports to Grow a chain | **fail** | After stays "Outdated … Finished after 2 steps." |
| 02 next, previous, all matches | pass | "Match 1 of 2", "Match 2 of 2", "2 matches"; marks follow |
| 02 previous step, next step, show result, run again | pass | "Step n of 3" with node counts following |
| 02 cancel preview, run again | pass | Cancel ends a 4000-step run; Run again changes the line |
| 03 apply, undo, redo (keys and Edit menu) | pass | Before 4/3, 1/0, 4/3, 1/0, 4/3 |
| 03 apply unfinished result anyway | pass | Before 33/32, undo 1/0 |
| 04 drag a working node, undo | pass | canvas pixels change and return |
| 04 delete selected node, add node by menu, patch name, each with undo | pass (3) | 8/6, 10/6 with `added-by-e2e`, renamed node; all undone |
| 04 rule from one selected node; from select all; with undo | pass (2) | left canvas 1/0 and 4/1; undone |
| 05 add rule node left and right, with undo | pass (2) | left adds `kept` on both, right adds `created` |
| 05 add connected node, connect selected | pass (2) | left 3/2 |
| 05 roles delete, create, forbid, keep, with undo | pass (5) | node marks change in the accessible list |
| 05 remove, delete key, rename variable, change kind, add port | pass (5) | counts and labels follow |
| 05 drag a rule node, undo | pass | right canvas follows the left drag and returns |
| 05 Shift+D, Shift+N (opens the argument form, then Execute) | pass | `deleted` mark, then 3/1 |
| 05 After follows a rule edit | pass | no "Outdated" left |
| 05 rule text stays well formed when all is forbidden | **fail** | `MATCH` (empty) / `WHERE a.name = 'b'` / `WHERE NOT EXISTS …` |
| 06 parameter value, strategy choices, valid and invalid condition, valid step limit | pass (5) | invalid condition: "Condition: the expression is not finished or cannot be read." |
| 06 add text/number/switch, duplicate or bad name, change value with undo | pass (3) | refusal "That name is already used or is not a plain name." |
| 06 invalid limits give a clear message | **fail** | "This gesture is not available on rule canvases." |
| 06 removing a used parameter names it | **fail** | "Condition is used but has no value." |
| 06 strategy choices expose their state | **fail** | no `aria-pressed` / `aria-checked` |
| 07 valid, invalid, completion (Ctrl+Space, Tab), save and discard | pass (4) | "[error] Cannot be read here: a.name = ⟦=⟧ )"; Edit > Save expression, View > Discard changes |
| 07 completion list exposed to assistive technology | **fail** | popup is drawn, no option or listbox in the tree |
| 07 editor labelled, save and revert in the window | **fail** | textbox is named "Artifact"; the served build has no such buttons |
| 08 edit survives reload, new document, download backup | pass (3) | backup `rewriting-….semio-archive`, 5212 bytes |
| 08 example link after an edit | **fail** | `?example=prune-stubs` shows the saved demo (9/6) |
| 09 export then import round trip with undo; broken file refused | pass (2) | `Hub with three stubs.json`, 5281 bytes, same node names; "This graph file cannot be read." |
| 10 German has no English; German refusals; English has no German | pass (3) | editor windows and alerts |
| 11 viewer shows the same rule | pass | edited condition appears in the viewer's text |
| 12 size 1600x1000 | pass | screenshots |
| 12 size 820x1180 | **fail** | no example picker, no Editor/Viewer switch, two strategy buttons cut off |
| 12 size 390x844 | **fail** | no example picker in the top bar (it is reachable through Menu > Actions > Example) |
| 13 console errors, page errors, foreign requests | **not clean** | no page error, no request to another origin; one console error and one 404, see defects 11 and 12 |
| 14 timing | recorded | boot to first result 2.7 s; condition edit to settled After 0.61 s; parameter edit to settled After 0.55 s |

## Defects, by user impact

1. **After preview stays "Outdated" and never finishes** on two paths: picker Cap open ports → Grow a chain, and palette Example → Oscillates. "Run again" is disabled and Apply is disabled. Cancel preview gets out of it (observed on the grow chain). Reproduce: open the site, pick "Cap open ports", wait 2 s, pick "Grow a chain". Suspected: the new request is recorded but no turn is scheduled, a lost wake: `✏️editor/🏃️preview/🏠️owner/🦀️.rs:54` (`wake`) and the run restart after `LoadDocument`. Not confirmed.
2. **An example link does not open its example once anything was saved.** Reproduce: edit the condition, wait 2 s, open `/?example=prune-stubs`: the edited demo appears. Suspected: the shell restores the saved document over `?example`. Source line not located.
3. **Oscillates and Blank rule are missing from the picker**, and `?example=oscillating` / `blank` silently show the demo. In the build the artifact listed four examples. `✳️any/🦀️.rs:30` already lists six, so this needs a rebuild and a rerun.
4. **Invalid limits are explained with an unrelated sentence.** Step, size or match limit 0, -1 or 2.5 says "This gesture is not available on rule canvases." `✏️editor/🎮️commands/🧾️rule-edits/🦀️.rs:145` maps a rejected number to `Message::Unsupported`.
5. **Removing a used parameter blames the condition.** Press "Remove parameter" on `label` in the demo: "The rule cannot run: Condition is used but has no value." `✏️editor/🚦️outcome/🦀️.rs:24` falls back to the word "Condition" when the diagnostic has no `element`; the unbound-parameter diagnostic should carry the parameter name.
6. **Tablet width loses controls.** At 820x1180 the top bar has no example picker and no Editor/Viewer switch, and the Parameters window cuts "Refuse a match that leaves edges hanging" and "Each variable matches a different element" (`🗑️generated/e2e/size-820x1180.png`). At 390 wide there is no picker in the bar, and the save bar permanently takes about 95 px.
7. **Expression editor** is named "Artifact" for assistive technology and, in the served build, has no Save or Revert in the window (only Edit > "Save expression" and View > "Discard changes"; the two revert names differ). The toolbar is in the source now (`🧮️expression/🦀️.rs:30-34`). The name "Artifact" comes from the shell's text editor surface; line not located.
8. **Completion is invisible to assistive technology.** Ctrl+Space draws the popup, the accessibility tree has no listbox or option. Without Ctrl+Space, Tab inserts two spaces. Shell text editor surface.
9. **Strategy radio buttons expose no state**; the choice is only in the icon. `✏️editor/🎭️modes/✏️edit/🪟️windows/🎛️parameters/🦀️.rs:41`.
10. **Rule text is malformed when nothing is matched**: empty `MATCH`, then two `WHERE` lines. `👁️viewer/📝️rule-text/🦀️.rs:64` and `:72`.
11. Console error `scheduled dispatch of "toolRunStart" failed Error: app-channel.disposed` while patching a node name and undoing.
12. `GET /🧾️packed.json` answers 404 on the served folder.

## Seen on earlier builds, gone on 22:01:39

The build served while exploring (before 21:46) failed much more: After stayed "Outdated" after every edit, with `TypeError: e.toLowerCase is not a function` from a mixed shell copy (a three-argument call of the four-argument dropped-effects notice), and every verb that needs a selection was refused or did nothing. All these scenarios pass now.

## Not covered, or observed only once

- Drawing a connection by dragging between ports, toggle directed, toggle ensure, set and remove assignment, remove port.
- The headless browser closed itself a few times during canvas screenshots and drags while exploring, and once or twice in the first full run; the final full run had no such crash (`crashes: []`). The suite reruns a scenario when the browser dies and lists it under `crashes`. Cause unknown; do not read it as a product defect without more evidence.
- Keyboard-only traversal and screen-reader order were not audited beyond the scenarios above.
