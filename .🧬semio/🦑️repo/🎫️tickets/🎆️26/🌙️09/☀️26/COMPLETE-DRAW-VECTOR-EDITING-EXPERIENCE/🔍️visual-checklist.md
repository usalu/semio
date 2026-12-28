# 🔍️ Visual check of the preview build (http://localhost:6073/)

**Matrix.** Every row in EN and DE, light and dark. Widths: wide 1600 and 1024, narrow 605 and 375. A fresh browser context per language and theme; a first visit downloads the release. Headless Chrome, one browser at a time.

**Verdict per row.** `blocks` = misleads or hides something (report at once) · `cosmetic` = third build · `ok` · `absent` = the change is not in this build.

**Text everywhere.** Measure every visible string (outside the canvas): contrast ≥ 4.5 : 1 (≥ 3 : 1 for large text and control borders), nothing cut without a tooltip or another way to read it, no English in the German view, no German in the English view (except the two language buttons). Targets ≥ 24 × 24 px.

## Start

| # | State | What must be true | Widths | Verdict |
|---|---|---|---|---|
| S1 | Download | Boot panel: "Downloading draw" / "Draw wird heruntergeladen", MB and progress bar, Cancel, language buttons, licences | all | |
| S2 | Start line | The same panel then says "Draw is loading…" / "Draw wird geladen…"; no second loader; it goes when the program is there | all | |
| S3 | Preview notice | Bottom left, closable, readable; covers no tool, footer word or canvas control at any width | all | |
| S4 | Storing line | "Saving for offline use" then "Ready to use offline"; covers nothing and catches no click | all | |
| S5 | Opening cover | While a drawing opens, the cover says what is happening, blocks input only while needed and always goes away | 1600, 375 | |
| S6 | "Opening the drawing again…" | Appears only while that happens, readable, goes away; DE wording present | 1600, 375 | |
| S7 | Three-button panel | All three buttons visible, named for what they do, keyboard reachable, nothing lost by the safe choice | 1600, 375 | |
| S8 | First look | Tool bar open where it fits (wide); empty drawing shows "Pick a tool and draw, or drop a file here" / "Werkzeug wählen und zeichnen, oder eine Datei hier ablegen"; the line goes on first use | all | |

## Shell (rounds 2 to 4)

| # | Change | What must be true | Widths | Verdict |
|---|---|---|---|---|
| C1 | Menu bar with a left panel open | File, Edit, View … stay uncovered and clickable | 1600, 1024 | |
| C2 | Footer with the command panel open | All footer words visible; clicks beside "Command" do not hit the panel | 1024 | |
| C3 | Muted ink | No grey-on-grey string under 4.5 : 1 (panels, tabs, menus, footer) | all | |
| C4 | Focus ring | 2 px on every tab stop, keyboard only, visible on both neighbours | 1600, 375 | |
| C5 | Menus | Open below the bar; no stand-in dot icons; shortcuts formatted, right-aligned | 1600, 375 | |
| C6 | Footer words | "only on this device", "Open with", "Import and export" and their German | all | |
| C7 | Inspector and export form | Toggles beside their labels; labels not cut at 300 px; no doubled labels; no empty section title; unset number fields empty with "automatic" | 1600, 605 | |
| C8 | Selected layer row | Secondary text readable on the selection colour | 1600 | |
| C9 | Swatches, value rows | Swatches 24 px and not clipped; no document icon on value rows | 1600 | |
| C10 | Narrow panel sheet | A tab opens with rows shown; never an empty sheet | 605, 375 | |
| C11 | Export defaults | PNG 200 × 200 by default | 1600 | |

## Rounds 5 and 6

| # | Change | What must be true | Widths | Verdict |
|---|---|---|---|---|
| C12 | No hub on the static site | No "Remote", "detached" or "No one else is here"; the file tab reads "File or folder" / "Datei oder Ordner" | all | |
| C13 | Narrow: reach drawings | Menu → File → Drawings, New drawing, Open file; rename and delete in the panel; panel usable by touch at 375 | 605, 375 | |
| C14 | Small targets | Notice Close, header Execute/Reset, canvas tab ≥ 24 px; tab height does not break the window frame | all | |
| C15 | Phone header | Title "drawing" uncut; Execute/Reset show icons with names for screen readers | 375 | |
| C16 | Square corners | No rounded corners on inputs, badges, handles, thumbs | 1600 | |
| C17 | Tab rows that scroll | Fade at a cut edge, arrow button scrolls, reachable by keyboard, gone when all fits | 605, 375 | |

## Keys

| # | Action | What must be true | Verdict |
|---|---|---|---|
| K1 | Click a layer row, F2, type "Fenster", Enter | Field in the row, name selected; layer is "Fenster"; the Search line stays closed | |
| K2 | F2, type, Escape | Old name stays | |
| K3 | Typed letters on a panel row or button | The Search line does not open | |
| K4 | Typed letter with nothing focused or on the canvas | Search line opens with that letter once | |
| K5 | V, P after a click on a layer row and on an inspector button | Tool changes | |
| K6 | Delete, Cmd+Z, Cmd+G after the same clicks | Acts on the layer | |
| K7 | Letters, Delete, arrows inside name, number and search fields and the text overlay | Stay in the field | |
| K8 | Hold an arrow (third build: `nudge-hold`) | One step on Undo; Escape goes back | |
| K9 | Hold Cmd+D (third build: `once-per-press`) | One copy | |

## Third build notes

Cosmetic findings go here.
