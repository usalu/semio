# Lines missing on live after an overwrite: on purpose or lost?

List: `lost-merge-alarm.py --hours 170` on 27 December, 63 places. Judged by reading both versions and the users of the lines on live. Today's five first.

| Time | File | Replaced by | Missing | Judgement | What happens |
|---|---|---|---|---|---|
| 27 Dec 10:06 | `🏪️store/⚙️engine/📥️lifted/🏪️store/🦀️.rs` | g1-m07 | an import and two re-exports | on purpose: the unused import went, the re-exports point to their new place | nothing |
| 27 Dec 10:06 | `🏛️ShellHost/🎮️focus-and-input/🟦️.tsx` | g1-m11 | `historyUndoBlock`, `historyRedoBlock` in two lines | **lost**: `🔸️search-items` still reads both and now gets `undefined` | `ui-undo-names-stage` |
| 27 Dec 11:30 | `🧪️tests/🚪️program-retirement/🔁️lockstep.json` | g1-m22 | `order`, `single`, `dependencies` | on purpose: its only test does not read them | nothing |
| 27 Dec 12:03 | `🗣️Interpreter/🧪️tests/📊️table-picks/🟦️.tsx` | g1-m11 | a helper for the selection | on purpose: replaced by its own helper | nothing |
| 27 Dec 12:07 | `🖱️shell-actions/🧭️input-funnel/🟦️.ts` | g1-m21 | dropped files, paste limit, undo check | **lost** | g1-m21 asked at 12:14 |

## Puts since 11:49 that were not based on the version before them (27 December, 15:30)

27 such puts by machines, tickets and `.git` left out. Counted from the journals: a line counts as lost when the replaced version had it, the stated base did not, and the new version lacks it.

| File | By, over | Finding |
|---|---|---|
| `module-loader/🟦️.ts` | g1-m21 15:25:57, over the hub's repair of 11:45 | lost, back since 15:30:16 (`lost-back-1526-stage`) |
| `🧑‍💻dev/…/🌐️vite/📦️release.ts` | g1-m11 13:56, over g1-m15 13:45 | one line lost (layout with the browser entry), put back with `lost-back-release-stage` |
| `🧭️input-funnel/🟦️.ts` | g1-m21 12:07, over the hub 08:42 | 29 lines missing, known since noon, waits for g1-m21 |
| `transfer-checkin-tutorial/🟦️.ts` | g1-m21 15:25:59, over g1-m07 05:57 | one message text replaced by another; choice of the main session |
| `📚️component-exports/🟦️.ts` | g1-m21 12:27, over g1-m03 | `treeRowAcceptsDrop` is exported again; author to say whether g1-m03 removed it on purpose |
| `📽️projection/🧾️rows-a-h/🦀️.rs` | g1-m21 14:44, over g1-m17 | a line g1-m17 had changed is replaced; likely `windowCatalogue` is back; not checked |
| `🧰️window-actions-and-commands/🦀️.rs` | g1-m21 13:55, over g1-m10 | the filter for commands with arguments is the older one again; meaning not checked |
| `⌨️keyboard-and-palette/🦀️.rs`, `⌨️wgpu-shell-shortcuts-palette/🦀️.rs` | g1-m21 13:55, over g1-m10 | looks like part of a rewrite; not checked |
| `🧭️worksheet-identity/🦀️.rs` | g1-m11 12:15, over g1-m22 | three lines differ, looks like a rewrite; not checked |
| `🛰️routes/🟦️.ts`, `🖼️canvas-footer/🟦️.tsx` | g1-m18, g1-m11 | lines extended, nothing lost |
| the other 15 | | nothing missing on live |

The alarm wrote down the loss in the module loader at 15:27:18, 81 s after the put and 8 s after it reached live.
