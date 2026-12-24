# Native (wgpu) shell against the React shell: abilities added for BIM on 2026-12-22

State of the live tree at 14:50, by reading only. Evidence with file and line: `audit-canvas2d.md`, `audit-world3d.md`, `audit-keys-and-chrome.md`, `audit-effects-and-files.md`. Corrections to those audits are at the end.
Effort: S under 100 lines, M 100 to 300, L more. Order = what a BIM user needs most.

| # | Ability | Contract | State in wgpu | Main files (native) | Effort | Package |
|---|---|---|---|---|---|---|
| 1 | Keys of a running gesture: Escape, Backspace, Delete, Tab, Shift+Tab, Space tap | host-input "Keys"; `gesture-keys/🔣️.json` (31 rows) | missing (Space only pans, Escape only disarms) | `⌨️keyboard`, new gesture-keys module | M | A |
| 2 | Flags `gesture`, `gestureCycle`, `engagementGesture`, `engagementCycle` | engagement schema, meta layer | `gesture` read for hover and pick only, the rest missing | scene-state, world scene-bridge | S | A, C |
| 3 | Right click selects before the menu (`contextPick`, `secondaryGesture`) | `🖱️context-pick.json` | `pick` works; the two fields BIM uses are ignored | context-target, scene-input, shell input | S | B |
| 4 | Camera sent 120 ms after rest, before the next press or key, held during a drag | `🎥️camera-commit.json` | 2D: timer only. 3D: sent as soon as the queue drains | scene-camera-dispatch, world authority | M | B, C |
| 5 | Typed values: entry line, Tab between values | host-input, engagement-keys fixture | entry line works, no Tab or Shift+Tab steps | `⌨️keyboard` | S | A |
| 6 | Text edited in place | `🔤️text-edit.json` | field, input method and camera following exist, but for another record; the BIM record is refused | scene-state text-field | M | D |
| 7 | Status line, step strip, announcements, rail unfolds | guidance | status rows exist; the other three missing | shell chrome, window actions | M | E |
| 8 | Touch in 2D: press held until 8 px, second finger drops it, long press, double tap | `👆️touch.json` | pinch exists; press is sent at once; no long press or double tap | scene-input | M | B |
| 9 | Touch in 3D: two fingers orbit and zoom, three pan while a press is claimed | host-input "Fingers in 3D" | one finger and pinch exist, claim rules missing | world-touch | M | C |
| 10 | Gesture bar | `🗝️commands.json` | missing | new chrome module, shell-vocab | M | E |
| 11 | Zoom to fit in 3D (Shift+1, Shift+2, 200 ms) | `🔍️view-fit.json` | 2D has it; 3D has the fit but no key and no flight | world bridge, `⌨️keyboard` | M | C, A |
| 12 | Armed tool: middle or Alt drag orbits, right or Shift+middle pans | host-input | exists | none | none | none |
| 13 | Presses on the working plane, drag, release, on-selection | `engagement-gesture.json` | exists (host-input patch is live); fixture not run natively | world tests | S | C |
| 14 | Last picture stays while a view recomputes | host-surfaces part 1, `🔣️held-scene.json` | kept on the detached path; lost when a refresh fails, and an unfinished lane reads as empty | deferred-menus, world sync | M | F, C |
| 15 | Hidden panels are not fetched | refresh-scope | missing: every declared panel on a full refresh | session-and-topology | S | F |
| 16 | `OpenWindow` | open-window | focus and seed exist; seed lacks `windowId`, names the wrong kind for a stand-in, no journal row | settings-and-dock-persistence | S | F |
| 17 | File import: real reason of a refusal, 64 KiB pages, 16 page window | ifc-large-files-host, hosted-file-actions | 4 KiB pages one by one; the receipt's `notice` is ignored | natural-source, media transfer | M | F |
| 18 | Scene content sent once and referenced later | mesh-resources | not needed to be correct: the guest inlines for this host. Saves transfer only | window resource receiver, new | L | later |
| 19 | Pointer identity | host-input | exists | none | none | none |
| 20 | Fit, pan, wheel and pinch in 2D; no idle moves | `🧭️navigation.json`, `🎡️wheel-intent.json` | exists; local hover highlight missing | scene-input, canvas2d | S | B |
| 21 | Options of the armed tool in the Utilities rail | guidance "Options rail" | written (package G), not compiled | dock-model-and-measures, view-chrome, view-panels | M | G |
| 22 | 64 KiB pages for large files | ifc-large-files-host | protocol written, switched off: the kernel event holds 4096 bytes and one page per turn | kernel event, plugin host conversion, kernel-core admission | M | open, contract |
| 23 | File-taking actions into the open document, large Open File streamed, real results | hosted-file-actions, ifc-large-files-host | written (package H), not compiled; not in the browser build of the wgpu shell | ProgramBridge, doc-open, window-actions | L | H |

## Corrections to the audits
- "The touch recogniser has no callers" is wrong: `world-touch` uses it for the 3D view. Its 450 ms and 300 ms are shared with a fixture of its own and stay as they are.
- "Pending move: flushed or discarded": the React fixture `engagement-pointer-order.json` discards an unsent move when a press follows; the press carries the position itself. No native change needed.
- React's `pointer-gestures.json` says a secondary press selects nothing. That row predates the context pick; the later contract holds.

## Decisions of the parent session (2026-12-22)
- The lost React edits (right click, 2D camera) are being merged back by the parent's host-input agent. `ts-context-pick-restore.patch` is only a reference for that; do not apply it.
- `textEdit`: the parent decides key and shape. The native reader stays provisional and in one place until then.
- No compile until the BIM browser build is done.

## Peers working on the same native files (found 14:58)
g1-m10 (14:35) published a native context pick and the keyboard cursor, g1-m21 (14:36 to 14:48) the context menu and file dropping, g1-m18 (14:56) the scene interaction. The copy is rebased on their published versions with `rebase.py`; the peers' context pick is used, package B only adds what it calls but has not been published (`canvas_secondary_press_reaches_the_app`). If that arrives from the peer, theirs wins.
