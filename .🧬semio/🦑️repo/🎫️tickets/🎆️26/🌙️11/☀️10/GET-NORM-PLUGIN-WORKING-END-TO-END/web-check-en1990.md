# EN 1990 in the browser: what to check (24 December, 12:05)

**State.** The rows, utilisations and states of sections 2 to 4 come from the Rust run of 24 December, 11:31 to 11:50 (`en1990-site-small.txt`), whose effects agree with the independent Python oracle. The 3D values are the ones its passed test `the_edits_of_the_web_page_change_their_part_of_the_3d_view` compares. The changes of section 7 are newer: they compile (12:02, 111 targets, 0 errors) but have **not run**. I have not opened a page.

## 1. What opens

A new document is the office `office-cc2`: German annex, CC2 / RC2, one beam "Office beam B1" / "Büroträger B1" of 6 m, five actions. I found no setting in the site folder that names another example.

- Modes: Combinations / Kombinationen, Reliability / Zuverlässigkeit, Fatigue / Ermüdung.
- **No row fails, but almost all are open** ("Unverified basis" / "Ungeprüfte Grundlage"). This is intended: the factors have not been checked against the printed standard.
- Fatigue has no spectrum in this document: "no spectrum bins" / "keine Kollektivklassen" is not a fault.

## 2. Larger imposed load

Combinations mode, window Actions / Einwirkungen, `Q-office`, Q_k: 40 → **100 kN**.

| Row | Before | After |
|---|---|---|
| STR Eq. 6.10 / STR Gl. 6.10 (GEO Eq. 6.10 the same) | 181.75 kN, 72.7 %, open | 271.75 kN, 108.7 %, **Fail / Nicht erfüllt** |
| EQU equilibrium: net destabilising effect / EQU Gleichgewicht: resultierende destabilisierende Wirkung | 163.75 kN, 91.0 %, open | 253.75 kN, 141.0 %, **Fail** |
| EQU equilibrium: stabilising capacity / EQU Gleichgewicht: stabilisierende Kapazität | 83.4 %, met / erfüllt | 124.7 %, **Fail** |
| GEO set C / GEO Satz C | 56.5 % | 87.7 %, open |
| SLS characteristic combination / GZG charakteristische Kombination | 49.0 % | 73.0 %, open |

- 3D view: the arrow of `Q-office` goes from 60 to 150 kN (1.5 × Q_k) and the beam turns to the failing style.
- Must **not** change: the length of the beam, its deflections, the other four loads, the factors in the matrix.

## 3. Shorter beam

Select the beam, Properties, span: 6 → **4 m**.

| Row | Before | After |
|---|---|---|
| Net deflection / Enddurchbiegung w_net,fin | 18 mm against 24 mm, 75.0 %, open | 18 mm against 16 mm, 112.5 %, **Fail / Nicht erfüllt** |
| Variable-action deflection w3 / Durchbiegung aus veränderlicher Einwirkung w3 | 45.0 % | 67.5 %, open |

- A shorter beam fails because the deflection is an entered value and does not follow the span; only the limit L/250 does. The loads do not follow the span either.
- 3D view: the beam becomes 4 m long and turns to the failing style. All load values stay.
- Must **not** change: every STR, GEO, EQU and SLS combination row.

## 4. Higher reliability class

Reliability mode, "RC3". Leave the consequence class at CC2.

| Row | Before | After |
|---|---|---|
| Reliability index β / Zuverlässigkeitsindex β | 3.85 against 3.80, 98.7 %, open | 3.85 against 4.30, 111.7 %, **Fail / Nicht erfüllt** |
| EQU net destabilising effect | 163.75 kN, 91.0 % | 181.93 kN, 101.1 %, **Fail** |
| STR and GEO Eq. 6.10 | 181.75 kN, 72.7 % | 201.93 kN, 80.8 %, open |

- K_FI goes from 1.00 to 1.10, so γ_G,sup becomes 1.485 and γ_Q 1.65. The rows for supervision and inspection level go from 100 to 150 % and stay open. The serviceability rows do not change.
- 3D view: loads G-sup 108 → 118.8, Q-office 60 → 66, Q-wind 18 → 19.8, Q-snow 15.75 → 17.325 kN; G-inf stays at 20 kN. The badge says K_FI = 1.10 / 1,10. The beam turns to the failing style.

Undo brings every number back in all three cases. Switching the language changes texts only; German uses a decimal comma.

## 5. What grows, and its bounds

Before, every load arrow held one number per combination, so memory grew with members × actions², and the matrix with actions².

| What | Bound | Shown to the visitor |
|---|---|---|
| Combinations in the 3D view, its slider and the matrix window | 32 per equation, those with the largest total | badge and matrix window: "… of … combinations shown, the largest of each equation" / "… von … Kombinationen gezeigt, je Gleichung die größten" |
| Combinations in one drawing | 8 per equation, those with the most severe checks first, and always the active one | title: "(… of … combinations shown)" / "(… von … Kombinationen gezeigt)" |
| Matrix drawing | 560 cells; the largest actions stay | title: "(… of … actions shown, the largest)" / "(… von … Einwirkungen gezeigt, die größten)" |
| Members or actions listed in one drawing | 48 | title, in the same way |
| Factor numbers in the 3D view | 65,536; the slider then has fewer stops | no note of its own |
| Diagrams, matrix, reliability and fatigue windows | aim 5 MiB, at most 7.5 MiB of the 8 MiB the page holds, by the estimate `window_bytes`; measured: opened document 4.8 MB, largest (60 actions) 7.6 MB | fewer cards at once; scrolling brings the others |

- The checks still look at **all** combinations.
- The road bridge showcase has 72 combinations. Its drawings may show the note; the other shipped documents have at most 16 and show none.
- Largest shipped document: road bridge showcase, **36,831 vertices**, 53 drawn parts, 3D scene 341 kB, 26 diagrams 396 kB. No number made 10,000 times larger or smaller draws more.
- Opened document: 6,705 vertices, 13 parts, 13 combinations, 15 diagrams of 106 kB.

## 6. Why the diagrams window did not open

- The page keeps a table of fixed size, about 150 kB, for every text longer than 512 bytes. A drawing is cut into 5 to 30 such texts, so the number of texts counts and not their length.
- The shared list that decides how many cards fit counts records and items, **not bytes**. It filled the window with cards up to 8,395,740 bytes; the limit is 8,388,608.
- Every cell of the matrix also had a round mark of its own with a printed label, 46 in the opened document. They are gone: the square mark above each combination selects the same check.
- Another norm can meet the same limit, also only after scrolling.

## 7. Changed after the run of 11:31, compiled but not run

1. The bounds per drawing and per window above. The test `every_window_with_drawings_stays_below_the_bytes_the_page_holds` (editor) prints the bytes of nine documents in both languages.
2. A negative design working life gave a utilisation of −1 on an open row. The input check already failed the entry; the row now fails as well, in Rust and in the oracle.
3. The test for the K_FI badge was wrong, not the badge: both annexes refuse a project value for K_FI, so 1.00 is right. The reliability window no longer offers one and says so.

Corrected earlier: γ in the matrix window for traffic loads (1.35, not 1.5) and for buildings under the EN annex (1.5, not 1.05).

## 8. Open

- The golden scene stays red until the golden run.
