# 🔎 Live fixes missing in NEXT: UI elements, World3dHost, Shell (2026-12-28)

Read-only audit. LIVE = `/Users/ueli/Documents/semio`, NEXT = `/Users/ueli/.sbct/next`. Only this report was written.

Roots used (LIVE; NEXT is the same path under `/Users/ueli/.sbct/next/`):
- UI: `🧰️framework/🔨️modules/🖱️ui/🧱️elements`
- World3dHost: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`
- Shell: `…/🧑‍🎨engine/🧱️elements/🏛️ShellHost` and `…/🧱️elements/🐚️Shell`

Method: `diff -rq` per root, then a ranked list of changed non-test source files by changed-line count (`ui-rank.txt`, `w3d-rank.txt`, `rank-🏛️ShellHost.txt`, `rank-🐚️Shell.txt` in the scratchpad). Three read-only sub-agents read both sides of the top diffs. I then re-checked each decisive claim with a grep on both trees. "Verified" below means I grepped both sides myself. "Agent-read" means a sub-agent read both sides and I did not re-check it.

Caveat: `Window`, `WindowSearch` (typed line), `NumberInput`, help and reveal-in-tree have deliberate newer NEXT versions. Findings that touch only those were excluded.

## Findings, ordered by user harm

1. **Saved file misses the last drag edit.** `🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `exportDocumentArchive` and media export. A save made during a held pointer gesture writes a file without the final move. Users notice a missing last change in the exported file. LIVE line 190: `await awaitSnapshotGestureReleaseV1(core.scope.rootRef, task.signal);` (also 606, 641). NEXT has zero occurrences of `awaitSnapshotGestureReleaseV1`. Verified. Port: medium. Deps: `🎯️input-ledger` held and `runAfterGestureLanesV1`.

2. **Refused edits are silent.** `🏛️ShellHost/🎯️input-ledger/🟦️.ts`, `refusedCompletionNoticeV1`, `completionFaultNotifiesV1`. A refused drag commit or failed operation gives no notice, so the user believes the edit was saved. LIVE line 273: `` `The last change was not made (${code}).` `` NEXT has no such string. Verified. Port: small to medium. Deps: `⚡️host-effects/📡️operation-subscriptions`.

3. **Preferences and intro flag reset in blocked-storage browsers.** `🐚️Shell/🧯️blocked-storage/🟦️.ts` (LIVE only), used from `🐚️Shell/🟦️.tsx` via `installStorageFallbackV1()`. When site storage is blocked, LIVE keeps settings in memory for the visit. NEXT has no `installStorageFallbackV1`. Harm: settings and the introduction-seen flag are lost. Verified presence. Behaviour of the NEXT storage port (`🗄️storage-port`, outside these roots) not read. Port: small.

4. **Keyboard users cannot reach overflowing panes.** `🖱️ui/🧱️elements/📜️Scrollable/🟦️.tsx` line 34 and `📜️Scrollable/focus.ts` line 64 (`useOverflowTabStop`). Without it, a scroll container is not tabbable and focused controls scrolled out of view stay hidden. NEXT `📜️Scrollable` holds only `🟦️.tsx`, `🎯️targets` and `📖️stories`. Verified. Port: small (`focus.ts` plus two hook calls).

5. **Catalogue drop lands behind a covering panel.** `🌐️World3dHost/🗂️catalogue-drop/🟦️.tsx`, line 21: `host.contains(document.elementFromPoint(x, y))`. NEXT only checks the host rectangle, so an item drops behind an overlapping panel. Verified: `elementFromPoint` absent in NEXT World3dHost. Port: small. Deps: call sites in `👆️pointer-and-drop/🟠️catalogue-drag-enter` and `🔸️handle-pointer-up`.

6. **Engagement stays armed after a touch cancel.** `🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts`, line 126: `if (sent && selection.engagementCancel === true) … "worldPointerCancel"`. NEXT has no `engagementCancel` anywhere in World3dHost. A drag can stay armed until the next click. Verified. Port: small. Deps: `🔭️scene-schema` field at line 227.

7. **Clicks on hidden edges or vertices pick through solids.** `🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx`, lines 346 and 357: `(opacityFactor === 1 && world3dComponentOccluded(event.intersections, event.distance))`. NEXT has no `world3dComponentOccluded`. Verified. Port: medium. Deps: `🔗️instance-selection` (exists in NEXT), `WORLD_SOLID_MESH_USER_DATA` tagging.

8. **Document load: no import lane, no cancel, no retry.** `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`. A failed load has no retry action, a long import cannot be cancelled, and concurrent imports can overlap. Counts, both sides: `enterImportLane|holdTransientNotice` live 11, NEXT 0; `retry: () => void applyLoadDocumentEffect` live 1, NEXT 0. Verified counts; behaviour agent-read. Port: retry small, import lane large.

9. **Screen readers announce the wrong tree depth.** `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`, lines 248, 380, 485: `aria-level={level + 1}`. NEXT lines 221, 363, 510: `aria-level={level}` (0-based, while ARIA levels start at 1). Verified on both sides. Port: small. Note: `⌨️roving/🟦️.ts` reads the attribute back with default 1, so check the roving math when porting.

10. **Reorder-only tree rows silently reject drops.** `…/🌳️Tree/🧲️drag-drop/🟦️.tsx`, `treeRowAcceptsDrop` / `resolveTreeDropPosition`. In the middle half of a row a drop resolves to "inside", which is rejected for reorder-only rows, so nothing happens. LIVE `treeRowNests` (5 hits), NEXT 0. Mechanism agent-read, presence verified. Port: small.

11. **Template drop fires on pointer cancel.** `…/🎨️Canvas/📥️mode-template-drop-and-contexts/🟦️.tsx`, line 105: `window.addEventListener("pointercancel", onCancel, true);` plus a `blur` cancel. NEXT line 116 routes `pointercancel` into `handlePointerUp` (release), so a cancelled gesture can drop a window template, and a release outside the window can leave the drag stuck. Verified both sides. Port: medium (pointer id plumbing in `🪟️template-drag/🟦️.ts`).

12. **Ring slider cannot be used from the keyboard, and drag angle is off.** `…/⭕️Ring/🟦️.tsx`. LIVE line 90–98 sets `role="slider"`, `tabIndex`, `onKeyDown`; NEXT has none of these. LIVE line 133 subtracts `rect.width / 2` from the rendered size; NEXT line 99 subtracts the fixed `center`, so the drag angle is wrong when CSS size differs from the viewBox. Verified. Port: small.

13. **Pane resize has no keyboard path.** `…/📌️WindowPane/🟦️.tsx`. NEXT `PaneResizeHandle` (line 79) wires `usePointerDrag` only; I read lines 79–100 and found no key handler there. LIVE uses `↔️ResizeHandle/🟦️.tsx` with `role="separator"`, `tabIndex={0}`, `onKeyDown`. Confidence medium, because the rest of the NEXT function body was not read. Port: medium.

14. **Surface controls take keyboard focus away.** `🌐️World3dHost/🟦️.tsx`, `onPointerDownCapture`. LIVE skips focusing the drawing surface when the target is `[data-surface-control]`; NEXT always focuses it, so keyboard focus is lost after a toolbar click. Presence verified (LIVE 1, NEXT 0). Behaviour agent-read. Port: small.

15. **Labels do not update when the label tier changes.** `…/🏷️Label/🟦️.tsx`. NEXT reads `activeUiDriver().labelTier` (lines 43, 75, 87, 121), which does not subscribe to changes. LIVE uses `useUiDriver()` (lines 43, 50, 62). Verified. The sub-agent's claim of conditional hook calls causing a crash was not re-checked, so it is excluded. Port: small.

16. **Matrix-placed instances draw in the wrong pose.** `🌐️World3dHost/🧱️instance-layers/🧩️instance-batches/…`, `if (instance.matrix) matrices.set(instance.matrix, slot * 16);`. NEXT ignores `instance.matrix`, so sheared or mirrored instances use position, rotation and scale only. LIVE `instance.matrix` 11 hits, NEXT 0. Verified presence. Partly a feature, so harm is data misread. Port: large.

17. **Paint dabs can be lost or commit early.** `🌐️World3dHost/🔀️paint-and-projection/🟦️.ts`. NEXT dispatches `paintAt` straight through `dispatch` with no in-flight queue, while LIVE uses `createWorldPaintLaneV1` with an input barrier. Agent-read only. Port: medium.

18. **Shortcut acts on the wrong window after a gesture.** `🏛️ShellHost/🎯️input-ledger/🟦️.ts`, `captureShortcutDispatchV1`. NEXT resolves the window and program at dispatch time, so a shortcut deferred during a gesture barrier acts on whatever window gained focus. LIVE sets `targetProgram` and `shortcutWindow` at capture. Agent-read only. Port: small.

19. **Language choice overridden on an invalid lock.** `🐚️Shell/🔒️boot-and-locks/🟦️.ts`, line 68: NEXT sets `resolved.locale = "en"`; LIVE line 67 keeps the user's choice. Verified. Harm is low, because it needs an invalid operator lock value. Port: small.

20. **Clearcoat normal is not flipped on Y.** `🌐️World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts`. LIVE has `clearcoatNormalScale.y *= -1` (3 hits), NEXT 0. Harm is a possibly inverted paint look. Agent-read only. Low priority.

## Excluded or not counted

- Found but not counted: `🔍️WindowSearch` search-line scope (`data-shell-id`, LIVE 1, NEXT 0). The brief says the typed line has a deliberate newer NEXT version, so this is not a gap until checked.
- Found but not counted: double-click on a member (`🌐️World3dHost/🟦️.tsx`), which may be a deliberate removal.
- Not covered: `🪟️Window` (399 changed lines), `🪜️Stepper`, `🌳️Tree/🎯️focus`, `🖱️ContextMenu` (Home and End), `🖼️Panel` mobile sheet (Escape, focus return), `🐚️ShellScope`.
- Not covered: plugin-lifecycle, backbone-worker, natural-file-drop, mode-windows, export-effects, the `🛟️browser-recovery` restore path (this may be a feature), and the wgpu Rust staging.
- Not covered: the `🏛️ShellHost/🔀️`-style surface-switch subtree beyond the ranked files.
- Not covered: LIVE-only World3dHost features (`🎞️rig`, `🖼️picture`, `✏️drawing-planes`, `🌤️view-environment`, `⏳️mesh-loading`, `🌐️http-mesh-transfer`), which look like features rather than fixes.
- Not covered: `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🗄️storage-port` (outside these roots) for finding 3.
- Sub-agent findings 9 and 10 (`🌳️Tree` item and drag-drop) fall near the Tree reveal-in-tree area the brief marks as a deliberate newer NEXT version. Check them against that before porting.
- Not performed: the `.cache` mirrors under the repo root, which were ignored.

## Sub-agent working files

Diffs and reports are in `/private/tmp/claude-501/s/739096268704/scratchpad/` (`ui-agent/`, `w3d-agent/`, `shell-agent/`, plus the ranking files).
