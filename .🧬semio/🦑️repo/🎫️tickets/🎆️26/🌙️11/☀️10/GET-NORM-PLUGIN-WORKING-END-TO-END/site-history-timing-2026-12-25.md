# History window on the old site: what a visitor waits for

Script: `site-history-timing.mjs` (with `hlib.mjs`), headless Chrome, 1600x1200, site on 127.0.0.1:8800, machine load 14 to 27.
Time = from the click until the windows stop changing (ms). "Jump" = History, first edit, Edit, until the draft bar shows.

| norm, document | edits | one edit (median) | open History | jump to first edit | change the draft | Accept (replay) | Undo | Redo |
|---|---|---|---|---|---|---|---|---|
| DIN 16798, default | 1 | 530 | 232 | 841 | 708 | no visible change | 400 | 401 |
| DIN 16798, default | 5 | 251 | 197 | 523 | 810 | 932 | 426 | 383 |
| DIN 16798, default | 10 | 260 | 183 | - | 851 | 1145 | 496 | 445 |
| DIN 16798, default | 20 | 251 | 193 | 636 | 846 | 1347 | 513 | 485 |
| DIN 16798, Residential method 3 | 1 | 429 | 163 | 547 | 1094 | no visible change | 476 | 425 |
| DIN 16798, Residential method 3 | 10 | 314 | 233 | - | 1075 | 1353 | 512 | 486 |
| DIN 16798, Residential method 3 | 20 | 308 | 872 | 567 | 1132 | 1313 | 735 | 505 |
| EN 1996, default | 1 | 914 | 294 | 724 | 1569 | no visible change | 963 | 880 |
| EN 1996, default | 5 | 657 | 264 | 465 | 1837 | 1530 | 988 | 835 |
| EN 1996, default | 10 | 578 | 235 | - | 1647 | 1669 | 871 | 802 |
| EN 1996, default | 20 | 680 | 336 | 1405 | 1505 | 2024 | 980 | 880 |

Only Accept grows with the number of edits, by about 25 to 35 ms per edit. No console errors.

## Also seen

- The annex switches to CEN and back; after switching back every check row is identical. Under CEN DIN 16798 has 59 rows instead of 66 (the envelope airtightness and infiltration rows and the duct leakage row are gone).
- n50 1.5 to 9: the row "Airtightness evidence" shows 9.000 / 0.000, still unverified without a utilisation; no other visible row changes. Under CEN there is no n50 row.
- EN 1996 history editing shows the wall length in metres (the field is in mm) and displays 5.001 m as "5".
