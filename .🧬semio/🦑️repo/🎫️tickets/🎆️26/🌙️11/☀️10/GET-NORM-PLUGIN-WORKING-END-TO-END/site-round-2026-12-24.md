# Site round, 24 December, 11:55 to 12:40

Builds: DIN 4108 first on 8791, everything else on 8792 (with `site-display-faults-navbar.patch`). One visitor tab per core. Built before the single-selection Properties section (a5aa74b472273b64c, cores building since 12:34), so the edits that need it are marked "waits".

"Edit" is the first edit of `web-check-<norm>.md`. "German" and "phone" are one look at 390x844 in German (opens, translated, nothing broken on the first screen), not every mode.

| Norm | Opens | Edit right | Modes | German | Phone |
| --- | --- | --- | --- | --- | --- |
| DIN 4108 | yes | yes, undo yes | 4/4 | ok | ok |
| DIN 16798 | yes | rows yes, remedy unit wrong; undo yes | 3/3, Ventilation diagram missing | ok | ok |
| DIN 18599 | yes | waits (wall U-value) | 3/3 | ok | ok |
| EN 1990 | yes | yes (other example, see note), undo yes | 3/3, diagrams missing | ok | ok |
| EN 1991 | yes | yes, undo yes | 4/4 | ok | ok |
| EN 1992 | yes | waits (beam span) | 3/3, diagrams missing | ok | member list empty |
| EN 1993 | yes | waits (load moment) | 3/3 | ok | ok, outliner ugly |
| EN 1994 | yes | waits (beam span) | 3/3, diagram missing in 2 | ok | ok, outliner ugly |
| EN 1995 | yes | yes, undo yes | 3/3, diagrams missing in 2 | ok | ok, outliner ugly |
| EN 1996 | yes | yes, undo yes | 3/3, diagrams missing in 2 | ok | ok, outliner ugly |
| EN 1997 | yes | yes, undo yes | 3/3 | ok | ok |
| EN 1998 | yes | yes, undo yes | 3/3, Building diagram missing | ok | ok |
| EN 1999 | yes | yes, undo yes | 3/3 | ok | ok, outliner ugly |
| ISO 16757 | yes | yes, undo yes | 3/3 | ok | ok |
| VDI 3805 | yes | yes, undo yes | 3/3 | ok | ok |

EN 1990 note: the site opens the example `high-consequence-office` (Q-office Q_k = 60 kN), not the `office-cc2` (40 kN) of the web check, so the table values there do not apply. The steps from 60 to 100 kN match the factors (EQU +66.0 kN, 6.10a +46.2, 6.10b +66.0, GEO C +57.2, SLS +40.0).

## Faults

### 1. Wrong number

- DIN 16798, Rooms, remedy of "Method 1 perceived air quality" (floor area 250 m²): expected "1008 → ≥ 1134 m³/h", shown "1008.000 1/h → ≥ 1134.000 1/h".

### 2. Blocks

- Fixed on 8792: the mode switcher and title of the top bar were off screen at 1280 and 1600 (all norms).
- DIN 18599, EN 1992, EN 1993, EN 1994: a selected object's fields are not shown in Properties (one selected row got no section). Fix is in the cores building since 12:34; to be checked there.
- DIN 16798, Ventilation, Diagrams: "could not be drawn", surface 8,395,853 bytes over the limit of 8,388,608. My ink patch may have added the 7 KB (not proven).
- EN 1994, Shear connection and Slabs, Diagrams: "could not be drawn. AliasCapacity".
- EN 1998, Building, Diagrams: "could not be drawn. AliasCapacity" on the first visit, "no content was published" later.
- EN 1990, 1992, 1995, 1996, Diagrams: "could not be drawn. no content was published" (known, budget).
- EN 1992 at 390 (and 635) wide: the outliner's "RC member" group shows a search field and no members (1600 wide lists all three), so no member can be selected.

### 3. Misleads

- EN 1991, category C3: the floor load row reads "0.004 MPa / 0.003 MPa"; the load is 3.708 of 2.5 kN/m².
- VDI 3805 "Valve authority range" and EN 1996 "Unit is no wider than the wall": "0.000 / 0.000" next to "Fail".
- DIN 18599: a click over the north wall selects the roof, which covers it from the default camera; one has to orbit first.
- English UI: number fields show a decimal comma and three decimals ("250,000" m²) when the browser locale is German; it reads like a quarter of a million.

### 4. Ugly

- At 1280 the top bar now fits by cutting labels: the title shrinks to "semio ·", the document select to "Co…", mode names to "Rooms…", "Editor⌘⌥E…".
- Outliner: group names in a left column, their lists shifted to a right column, with large gaps (all norms, worst on the phone).
- DIN 4108 and EN 1991: ids such as "wall-north", "office-l1" appear as names.

## Not checked

- The edits marked "waits", on the next build.
- Seen once and not reproduced: after switching norms by hash in one tab, the DOM held two norm apps (DIN 4108 and EN 1993). If real, each switch keeps about 1 GB. Another agent may have driven the tab.
