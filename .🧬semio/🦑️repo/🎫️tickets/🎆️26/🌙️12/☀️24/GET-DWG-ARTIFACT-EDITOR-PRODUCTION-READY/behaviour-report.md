# 🕹️ DWG editor behaviour report (2026-12-24)

Edits are in `/private/tmp/dwg-next`, `AC = 🏅️standards/🔟ac1024/🪆️subsets/✳️any`. **Nothing was compiled or run.** `rustfmt` parses every editor file.

## Done (numbers of the review list)
| # | Result |
|---|---|
| 1 | Mirror keeps the source; option / typed `d` deletes it. |
| 2 | Copy keeps the original selected and the base point; Enter or right click ends. |
| 3 | Zoom extents, selection, window and find go through `canvas_bounds`. |
| 4 | Centre wins only near the centre; rim catches only when no other snap applies (scene query). |
| 5 | Locked objects are skipped with a count, also on cut. |
| 6 | Layer, layout and block-record commands no longer write the selection. |
| 7 | Selection phase (click, shift, window, Enter or right click). |
| 8 | Typed offset, radius, chamfer `a,b`, sides, factor, angle, `array r c dy dx`, `arraypolar n deg`; panel fields. |
| 9 | Height then text, multi-line MTEXT, double click edits TEXT, MTEXT and dimension override. |
| 10 | Show hidden, isolate. |
| 11 | Arc segments (`a`/`l` keys or typed, buttons), close, undo point. |
| 12 | Solid or pattern (angle, spacing); picked point (with islands) or selection. |
| 13 | Backspace takes a point back; erases only without a tool. |
| 15 | Pan tool, `=` and `-`, space tap versus space drag. |
| 16 | Erase, explode, join, hide leave only remaining objects selected. |
| 17 | Example switch and another document reset sheet, selection, search, current properties, framing. |
| 18 | Ellipse ratio and arcs; circle 2p, 3p, ttr; arc start-centre-end. |
| 19 | Insert refused without blocks; scale, rotation. |
| 20 | Current or mixed colour, linetype, lineweight; unchanged or empty fields do nothing; ACI and true colour. |
| 21 | Find selects one hit, next and previous. |
| 22 | Right click finishes a running tool. |
| 23 | Current colour, linetype, lineweight, dimension style and text; layout tabs move. |
| 24 | Previews from the real edit for grips, trim, extend, offset, fillet, chamfer. |
| 25 | Own refusals in EN and DE; localized readouts and kinds. |
| 27 | Enter leaves the tool, then repeats it; EN and DE command names. |
| 28 | New drawings are `from_drawing` documents (editor only; writer unchanged). |
| 29 | Filter, pages, swatch, icon switches. All panels are paged: a window body holds 128 nodes. |

## Also found and fixed
- The entry line used the typed text as its identity, so every keystroke remounted it and selected all.
- `setActiveExample` only declared the host lane.
- Layer lists of more than about a dozen layers could not be built (node budget).

## Wrong findings
- 26: the shell already withholds letter keys while a field or entry line has focus.
- 15: middle button and space drag already pan in the canvas host.

## Open
- 14: keyboard and menu paste carry no position, so they land on the original coordinates. Dropped or positioned pastes land at the point. Paste at cursor needs the framework to send it.
- Current properties are per session: no mutation writes them to the header.
- Hatch boundaries must each be one closed object.
- Blocks past 5 and layouts past 6 have no rows in the Sheets panel (block picker offers 32).
- Sub-object previews cover line, arc, circle, ellipse and polyline only.

## To confirm in compiler or browser
- `cargo` check and tests; `semio-s-artifact-stdio-dwg-geometry` moved to `[dependencies]`.
- Right click: on Windows the menu event may follow the finishing press.
- Icon names (`lock-open`, `snowflake`, `printer`, `sun`) render.
- The wgpu host honours `leftDragPans`, `secondaryGesture`, `textEntry`.

## Changed files (under AC)
`✏️editor/`: `🦀️.rs`, `🕹️interaction/{🦀️.rs,🎬️commands (new),🎨️current (new),🧪️tests}`, `🎮️commands`, `🧠️session`, `📌️panels(+tests)`, `📋️clipboard`, `🏷️labels`, `📏️shapes` (new), `⌨️command-line` (new), `👻️preview` (new), `📦️packages/🦀️rust/{Cargo.toml,🦀️.rs}`, canvas window `🪟️main/🦀️.rs` (minimal); `🎬️scene/🎯️query/🦀️.rs` (centre snap).
