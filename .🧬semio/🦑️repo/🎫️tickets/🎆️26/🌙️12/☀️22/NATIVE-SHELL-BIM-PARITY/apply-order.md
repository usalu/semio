# Native shell patches: apply order and state (2026-12-22, 15:55)

**State: written and joined, reviewed by reading, NOT compiled, no test run.** The compile waits for the parent session's go (`native.sh` refuses before that).

## Order
All four belong together. Patch 4 needs 1 to 3; 1 touches no file of a peer. Repo root, `git apply` (never macOS `patch`):

1. `native-1-world.patch`: 3D view (package C). 20 files under `♾️infinite/🌍️world`.
2. `native-2-canvas.patch`: 2D canvas, text field, camera schedule (packages B, D, parts of A), scrolling of upward lists in the SHARED UI engine (`🖱️ui/…/⚡️events`, affects every app). 23 files.
3. `native-3-imports.patch`: natural source pages, receipts and file-taking actions (packages F, H). 9 files, one of them (`🧳️wasm-program-exchange`) just changed by g1-m18.
4. `native-4-shell.patch`: keys, gesture bar, step strip, rail with tool options, open window, hidden panels, imports in the shell, joining (packages A, E, F, G, H). 67 files. Contains `T/secondary-presses-1222.patch`: do not apply that one separately.

With the BIM guest: `T/text-edit-key-1222.patch` (key `textEntry`) must be in the same build as patch 2, else a text never opens in place.

## Before applying
The patches are made against the newest PUBLISHED versions, not against this Mac's older live files. Right before applying, in this folder:
```sh
export ORIG=<empty folder>   # mirror of the journal
python3 mirror.py            # about 40 s
python3 rebase.py            # takes peers' newer files; prints conflicts, which must be 0
python3 make-patches.py      # rewrites the four patches and checks them against the live tree
```
Apply only when `make-patches.py` says `applies` for all four. "does not apply yet" with files listed under "live differs" means that the live tree has not received the peers' files.

## Files peers are editing now
| File | Peer | In patch |
|---|---|---|
| `⌨️keyboard/🦀️.rs` | g1-m10 (MENU BAR), g1-m18 | 4 |
| `🐙️state/🧩️session-and-topology/🦀️.rs` | g1-m10, MENU BAR | 4 |
| `🖐️shell-pointer/🦀️.rs` | g1-m10 (MENU BAR), g1-m21 | 4 |
| `🔁️deferred-menus/🦀️.rs` (also three lines in its file-drop loop) | g1-m21 | 4 |
| `🧳️wasm-program-exchange/🦀️.rs` | g1-m18 | 3 |
| `📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` | g1-m21 | 4 |
| `⌨️scene-input/🦀️.rs`, `🎯️context-target/🧪️tests` | g1-m10 | 2 |
| `🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs` | g1-m21 | 2 |
| `🖱️scene-interaction/🦀️.rs` | g1-m18 | 2 |

## The published native shell does not compile by itself (found by reading, 15:25)
- Two files of the menu bar are named but not published: `📄️docs/🍔️menu-bar/🦀️.rs`, `🖐️pointer/🍔️menu-bar/🦀️.rs` (with them the constants `SHELL_MENU_COMPACT_CONTROL_ID`, `SHELL_MENU_CONTROL_PREFIX`). Only their author, g1-m10, can publish them.
- Exports never published: nine names in `🗃️scene-state/🦀️.rs` (`canvas_palm_rejects`, `canvas_wants_hover`, `canvas_pointer_type`, ...) and `set_canvas_system_colors` in `🖌️canvas2d/🦀️.rs`. Patch 2 adds them. If the peer publishes them, drop ours. `exports.py` lists such gaps in a second.
- If g1-m10 publishes `canvas_secondary_press_reaches_the_app` or `gesture_takes_secondary` itself, take theirs and drop ours in `🎯️context-target`.

## Review (`review.md`) and what became of it
| Finding | Result |
|---|---|
| 1 menu key never opens the 3D context menu | fixed |
| 2 held finger opens the menu during a stroke (2D, 3D) | fixed: only while the press is unsent |
| 3 camera of a hidden canvas keeps the idle app awake and gets lost | fixed: stays owed, no clock |
| 4 bound keys overtake the camera | fixed: keys send the camera at once, presses queue it |
| 5 gesture bar and 3D views without a domain, selection not per window | fixed; native clears the built-in `world` domain instead of `worldPick` |
| 6 camera committed during a drag by a key | kept: React's `createCameraCommitV1` does the same |
| 7 text field of a hidden window keeps the keyboard | fixed: dropped at the next key |
| 8 gesture bar state of a hidden window | fixed: dropped at the next paint |

Second review (`review-2.md`, packages G and H): 11 points. Fixed: 1 to 10 (lost file receipt, load into the wrong document, app switch during an import, asking window, Cancel while waiting, Space and Enter on focused controls, right click through the options box, function keys in fields, refresh after silent files). 11 is the known 4 KiB limit. No test covers 2 to 5 and 10.
Open from it: `exchange_original_media` probably loses its receipt the same way (not checked); a turn of another instance inside a file request is still thrown away undecoded, as before.

## Not verified
- The two menu bar files in the build copy are stand-ins (`STAND-IN` in the first line); `make-patches.py` leaves them out, `rebase.py` replaces them once published.
- Everything: no compile, no test, no picture. No touch, pen or trackpad device.
- `🧱️boxed-fixed-slots/🔣️.json` (size of `World3dState`) must be measured in the compile and committed.
- Third-party oracles exist only where the shared fixtures have them on the TypeScript side.

## Known gaps after these patches
- Tool options: no row of options for a selection, no automatic closing of other panes on narrow windows, overlap with the gesture bar unchecked.
- 64 KiB pages (kernel contract, `report-F.md` section 3). A 50 MiB file takes 12,804 turns of 4 KiB: about 13 s at an ASSUMED 1 ms per turn, 0.7 s at 53 µs, 102 s at 8 ms; no measured cost per page exists (`report-H.md`). With 16 pages of 64 KiB per turn: 54 turns.
- Browser build of the wgpu shell: files are not streamed there; a declared file action still takes the old chunked path.
- IFC is not an action in BIM: it comes in through Open File as a new document, as in React. Only the BCF import goes into the open document.
- Mesh content by reference (saves transfer only); the entry line loses focus on a press in the drawing; Ctrl+click as a context click unchecked; middle press in 3D selects natively but not in React.
