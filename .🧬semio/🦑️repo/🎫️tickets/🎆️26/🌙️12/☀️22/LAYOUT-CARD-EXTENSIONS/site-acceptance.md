# 🧭️ Browser pane journeys on the built site

Start: `sh site.sh preview` (publishes into `.cache/…/layout-site-direct/preview`, serves `http://localhost:8137`). Window 1400 x 900. Chords are macOS. In order of importance; stop and report at the first failure of 1 to 4. None of these has been run: the expected results come from the code and lane notes, and the Rust behind most of them never ran a test.

| # | Journey | Exact action | Must be visible |
|---|---|---|---|
| 1 | First load | Open `/` with an empty profile; time until page 1 is drawn (stopwatch or `performance.now()` at first canvas text) | Start-up progress that moves, then page 1 of the brochure. Note seconds and transferred MB. No console errors, no 404 in the server output, no "engine not included" message |
| 2 | Brochure pages | Document panel: click each of the 6 pages | Each page draws with text, pictures and shapes; no grey placeholders; `shift+1` fits the page |
| 3 | Select | `v`, click a text frame, click empty canvas, click again, `escape` | Outline and handles; inspector shows x, y, width, height; they vanish on clear |
| 4 | Drag with snapping | Drag a frame slowly toward the page centre and a neighbour's edge | Frame follows the pointer every step; guide lines appear and it sticks; release keeps the place; `cmd+z` returns it in one step |
| 5 | Resize | `t`, drag a corner handle, then a side handle | Live size; inspector numbers match; one undo step each |
| 6 | Rotate | `t`, drag the rotate handle to about 30 degrees | Live rotation; inspector rotation about 30; undo restores |
| 7 | Draw text and type | `shift+t`, drag a box on empty space, type `Grüezi Welt` | The box follows the pointer; on release the field is open with a caret; umlauts appear; `escape` leaves the text on the canvas |
| 8 | Bold and italic | `enter` on the frame, select a word, `cmd+b`, `cmd+i`, `escape` | Word turns bold then italic, selection kept, line breaks unchanged |
| 9 | List | Select the text frame, inspector, paragraph style, List: Bullet, then Number | Markers appear on every paragraph, then numbers; None removes them |
| 10 | Wrap | Draw a rectangle (`r`) over the text frame; on the text frame set wrap to none, box, contour; rotate the rectangle | Text ignores it, flows around its box, then around its turned outline; a covered frame shows the overset mark |
| 11 | Group | Shift+click two frames, `cmd+g`, drag, double click a member, `escape`, `cmd+shift+g` | One outline and they move together; double click enters; escape selects the group; ungroup splits |
| 12 | Find and replace | `cmd+f`, type a word of the brochure, `enter`, `shift+enter`, replace one, replace all, `cmd+z` | Panel opens focused, "n of m", highlight moves and the frame is framed, replacements show, undo restores |
| 13 | Page formats | Select a page; inspector format A4, A5, Letter; orientation landscape | Page size changes at once, one undo step each |
| 14 | Add and reorder pages | `cmd+alt+n`; in the document panel use Move earlier / Move later on the new page | New page appears and is shown; order changes in the list; undo restores |
| 15 | Photo by picker | Draw an image (`i`) or select an image frame, "pick image", choose a large JPEG with EXIF rotation | Progress, then the upright picture; `cmd+z` removes it in one step |
| 16 | Photo by drop | Drag a PNG from Finder onto the page | Picture lands under the pointer as a new frame |
| 17 | Undo and redo | After 4 to 16: `cmd+z` ten times, `cmd+shift+z` ten times | Same states back and forth, no jumps, no lag |
| 18 | Reload | Note the state, reload the tab, then close and reopen it | Every change, page, group and photo is there |
| 19 | Export PDF | `cmd+p`, "Export PDF" | Progress "Page n of 6" and a cancel; the download opens with 6 pages, selectable text, the photo |
| 20 | Export PNG 300 dpi | `cmd+p`, "Export PNG", dpi 300, active page | File is 2480 x 3508 px for an A4 page |
| 21 | Export SVG | `cmd+p`, "Export SVG" | Opens in the browser and looks like the canvas |
| 22 | Export package | `cmd+p`, "Export package"; open the zip; import it again | Document and originals inside; re-import gives the same pages |
| 23 | German | Set the browser or shell language to German, reload, open panels, palette, context menu | No English left in the chrome, German commands ("Seite hinzufügen"); switch back to English |
| 24 | Keyboard only | No mouse: `tab` to the canvas, `tab`/space through frames, arrows and `shift`+arrows, `cmd+d`, `cmd+]`, `delete`, `shift+?` | Focus always visible, nothing traps it, every step works, the shortcut list opens |
| 25 | Phone width | Resize to 375 x 812, reload | Page visible and pannable, panels reachable, no horizontal page scroll, a tap selects and a drag moves |

Also once: Network tab with cache disabled shows only same-origin requests; a second load is clearly faster; `/nothing` shows the 404 page with a way back.
