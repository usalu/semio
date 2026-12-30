# Editor input window ownership

The live React renderer had eight import sites for four exports in a missing shared owner. The earlier c44 Shell shortcut code supplied the editable-target test and Escape-owning widget selector. The existing Shell gesture routing defined a modified chord as Ctrl, Meta, Alt, or Shift. The terrain measurement fixture and shared Window components supplied the DOM contract for routing: the directly addressed window receives the event first, with the active window used for unaddressed events.

The four shared exports were created together using exclusive file creation at 04:55:34 UTC. The existing callers keep their listener order, action-specific checks, and decisions to consume or release an event. Unframed surfaces accept events dispatched from their own subtree or a global browser target so standalone editor gestures remain cancellable.

The language-neutral `editor-input-window-fixture.json` covers three window-addressing cases and twelve Escape ownership cases. The ticket test uses JSDOM to deliver real synthetic keyboard events to both windows and to editable, expanded, or dialog descendants. Before the implementation the test failed because the module could not be resolved in run `20261227T045506195Z-78315-4f8kr8`. Afterward both tests passed in run `20261227T045539012Z-80966-hcx3qq` without launching a browser or native build.

A second live preflight found all four named exports still present across the eight callers in run `20261227T045614845Z-83904-woavif`.

## Shell keybinding caller migration

The newer Shell gesture and window-scope modules intentionally removed the search for gestures and commands across hovered or other mounted windows. They supply `windowGestureRunningV1`, `resolveUtilityChordV1`, and the focused-window variant of `routeAppKeybindingV1`. The outstanding document-transfer keyboard handler now passes the event’s window, with fallback to the focused window for an unaddressed event. An editor’s own typed entry or surface retains its explicit window identity. The same address governs gesture cancellation, utility selection, local action dispatch, and local clipboard commands. Repeat utility chords preserve the existing armed utility. Shell gesture handling ignores modified Escape, consistent with the gesture policy.

The existing JSDOM witness gained three neutral rows covering an addressed window whose sibling owns a running gesture, a local utility and a local action. The expanded suite passed three tests in run `20261227T050859009Z-78804-lshqke`. The stock React Vitest config rejected a direct invocation requiring repo-managed Vitest policy, so that invocation produced no fixture results.

## Canvas navigation handoff

The newer Canvas2d navigation already shares one Space owner and resolves fit chords only for the addressed canvas. Its missing `editorCanvasOwnsKey` export now applies the common direct-window and active-window routing. It lets already handled or composing events, native editable fields, and focused controls keep their keys. Modifier handling remains in the existing Space and fit callers.

The authored canvas ownership test imported a fixture that had not synced by 05:16:56 UTC. The ticket fixture adds eight navigation cases and drives the actual Space and fit entry points with JSDOM. It verifies both fit scopes, cross-window precedence, fallback to the active window for events from the document body, no owner without an active window, native fields and buttons, IME and consumed keys, and release of the Space-pan owner. All four ticket tests passed in run `20261227T051722042Z-39780-jhx4b0`.

## Utility choice ledger handoff

The newer author-choice ledger records decisions in the standard Shell SetActiveUtility dispatch. The keyboard caller now uses that dispatch directly. It still keeps the same utility on a repeated key, and checks for an earlier arming action before a queued dispatch can toggle that utility off. The old page-global choice object and private keyboard marker are no longer required. The authored canvas utility metadata export had synced and needed no changes.

The ticket fixture exercises the live canvas metadata and the physical release ordering for the same and different windows and shells. All six focused tests passed in run `20261227T053152557Z-11422-b5wlvv`.

## Authored editor-input owner sync

The shared owner subsequently synced its `editorTargetWindowId` helper. Both Shell caller sites use it directly, so window chrome focus boundaries and explicit surface window IDs participate in the existing keyboard routing. The fixture now checks both kinds of target, and its metadata test reads the authored consolidated `canvasInteractionV1` interface. All six focused tests passed in run `20261227T054409095Z-75959-x15qh3`.

