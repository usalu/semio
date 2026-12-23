# Text audit: wfc artifact editors (EN / DE)

Scope: user-visible texts of the five WFC editors (Rust `native()`/`word()`/refusal tables and JSON schema labels) under `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/` (BMP = 🖼️bitmap, G2D = 🔲️grid2d, 2D = ◻️2d, G3D = 🧱️grid3d, 3D = 🧊️3d), non-test Rust sources under `✏️editor`. File paths below are relative to that artifacts folder. Extraction: Rust pairs by `collect-texts.py` (`🗑️generated/texts.tsv`); JSON pairs by an inline regex scan (745 en/de pairs, 114 files, 1490 strings) over the five editor folders.

## Counts

| Editor | Rust text pairs (occurrences) | Unique Rust EN/DE pairs | Proposed replacements (rows, Rust and JSON) |
|---|---|---|---|
| 🖼️bitmap (BMP) | 165 | 151 | 46 |
| 🔲️grid2d (G2D) | 236 | 211 | 40 |
| ◻️2d (2D) | 229 | 181 | 43 |
| 🧱️grid3d (G3D) | 209 | 191 | 34 |
| 🧊️3d (3D) | 190 | 151 | 44 |

JSON schema labels (not in the counts above): 745 en/de pairs (1490 strings), 247 unique pairs, in 114 files under the five editor folders.

Total replacement rows: 207. Each row is one exact string replacement; a source line can carry several rows, and the label rows show the EN text of their pair for context.

## Recommended form of address

Recommendation: neutral German (infinitive, noun phrase, third person), as the framework does. Counted in `🧰️framework/🛍️products/💻️os` over 968 German strings (regex classification): 960 neutral, 4 du (for example "Melde dich an"), 4 Sie (for example "Ihre Änderung"). In the five editors: 2 du imperatives (2D: "Wähle", "Behalte") and 2 Sie imperatives (3D: "Wählen Sie", "Öffnen Sie"); the rest is neutral. The regex count is approximate; the decision does not depend on the exact numbers.

## Term table

| English | German | What it replaces |
|---|---|---|
| Solver | Löser | replaces "Solver" (Solver-Einstellungen, Solver ändern) |
| Slot | Slot | replaces "Steckplatz", "Platz", "Startplatz", "Zielplatz" (cells: Zelle; pixels: Pixel) |
| Tile | Kachel | kept; already consistent in all five editors |
| Pin (user action) | anheften, Anheftung, angeheftet | replaces "festlegen", "fixieren" for user pins; "Angeheftet" stays the pinned state |
| Unpin / release | freigeben, entfernen | replaces "lösen" in the unpin sense, which collides with solve |
| Fixed by solver | festgelegt | only for slots/cells the solver decided (Decided, Commit slot) |
| Keep (result) | übernehmen | replaces "behalten" for a solve or fill result (behalten stays for candidates and tiles) |
| Solve | lösen, Lösung, Lösevorgang | replaces "Berechnen", "Berechnung", "Lösungsstand" |
| Backtrack | Rücksprung, Rücksprünge, Rücksprungbudget | replaces "Zurückverfolgen", "Rückschritt(e)" |
| Seed | Startwert | replaces "Seed" (labels and "Seed ändern") |
| ID | Id | replaces "Kennung" and "ID" |
| Heuristic | Zellwahl (bitmap, grids), Slotwahl (slot editors) | replaces "Heuristik" |
| Propagate | weitergeben | replaces "propagieren", "propagiert", "fortgepflanzt" |
| Domain | Optionen | replaces "Domänen" (CSP jargon) |
| Materialize | speichern, erstellen | replaces "materialisieren" (progress steps) |
| Checkpoint | Zwischenstand, gespeicherter Zustand | replaces "Checkpoint", "Prüfpunkt", "Lösungsstand" |
| Relation | Relation | replaces "Beziehung" |
| Grid factor | Rasterfaktor | replaces "Rasterweite" |
| Select | auswählen | replaces "wählen" for the Select action (wählen stays for Arm) |
| Complete | Abgeschlossen | replaces "Fertig", "Abschließen" |
| Form of address | neutral (infinitive, noun, third person) | replaces the few "Wähle"/"Behalte" (du) and "Wählen Sie"/"Öffnen Sie" (Sie); see the counts below |

Fixed decisions kept: pinned = "Angeheftet", pin = "Anheften", "festgelegt" only for solver decisions, "ß" is used (no "ss" for "ß" found).

## Checks without a change

- No missing or identical EN/DE pairs apart from names (Id, Slot, Tile, Status, Problem, Graph, Relation, Luby, Index, Alpha, Zoom, X, Y).
- No ASCII umlaut substitutes (ae, oe, ue) and no "ss" for "ß" found in the German texts.
- Refusal notices of 2D and 3D use the same German for the same situation (checkpoint loss, stale document, solver stopped, too large).
- G2D notices use the raw solver codes `wfc-…` as keys (not `wfc.grid2d.…` notice ids). `validate-notices.ts` reports 32 of them as syntax errors. This is a code change, not a text change, so it is not in the table below.
- Not changed, for a decision: "Set Hover" / "Hover festlegen" (3D, G3D: jargon for the pointer state), "Weighted entropy", "Luby", "Base64", "Observations", "Fault: {0}" and the EN "empty" versus "blank" wording of the backtrack budget.

## Proposed replacements per editor

Lang is EN or DE. Rules are applied in order per line; a rule with a scope only fires for its editor.

### 🖼️bitmap (BMP)

| File:line | Lang | Old | New | Reason |
|---|---|---|---|---|
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json:28 | DE | Heuristik | Zellwahl | term: Heuristic to Zellwahl (JSON schema) |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json:33 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json:33 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json:51 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json:56 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:176 | DE | die Heuristik zur Zellwahl | die Zellwahl | term: Heuristic |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:177 | DE | bis es angeheftet wird, das Dokument ändert sich nicht. | bis es übernommen wird, das Dokument ändert sich nicht. | term: pin is not keep |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:178 | DE | das Dokument ändert sich nicht, Ergebnis behalten übernimmt es. | das Dokument ändert sich nicht, erst „Ergebnis übernehmen“ schreibt es hinein. | term: keep = übernehmen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:180 | DE | Legt die angegebenen Ausgabepixel (sonst die gewählten) vor dem Lösen auf eine Palettenfarbe fest und hebt | Heftet die angegebenen Ausgabepixel (sonst die gewählten) vor dem Lösen an eine Palettenfarbe an und hebt | term: user pin = anheften, festlegen only solver |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:180 | EN | Fixes the given output pixels | Pins the given output pixels | term: user pin = pin |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:182 | DE | Löst Anheftungen und Einschränkungen der angegebenen Ausgabepixel | Entfernt Anheftungen und Einschränkungen der angegebenen Ausgabepixel | term: lösen (unpin) collides with solve |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:183 | DE | bis es behalten wird. | bis es übernommen wird. | term: keep = übernehmen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:35 | DE | Eine neue Berechnung wurde gestartet. | Ein neuer Lösevorgang wurde gestartet. | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:35 | DE | Der gespeicherte Lösungsstand | Der gespeicherte Zustand | term: checkpoint = gespeicherter Zustand |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:36 | DE | Eine neue Berechnung wurde gestartet. | Ein neuer Lösevorgang wurde gestartet. | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:36 | DE | seit dem gespeicherten Stand geändert | seit dem gespeicherten Zustand geändert | term: checkpoint = gespeicherter Zustand |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:37 | DE | Eine neue Berechnung wurde gestartet. | Ein neuer Lösevorgang wurde gestartet. | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:37 | DE | seit dem gespeicherten Stand geändert | seit dem gespeicherten Zustand geändert | term: checkpoint = gespeicherter Zustand |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:38 | DE | Eine neue Berechnung wurde gestartet. | Ein neuer Lösevorgang wurde gestartet. | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:38 | DE | Der gespeicherte Lösungsstand | Der gespeicherte Zustand | term: checkpoint = gespeicherter Zustand |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:39 | DE | für die Berechnung. | zum Lösen. | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs:48 | DE | Die Berechnung wurde abgebrochen. | Der Lösevorgang wurde abgebrochen. | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:255 | EN | Initializing domains | Preparing options | jargon: domain |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:255 | DE | Domänen werden initialisiert | Optionen werden vorbereitet | jargon: domain |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:258 | DE | Kompatibilität wird propagiert | Kompatibilität wird weitergegeben | jargon: propagate |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:260 | DE | Zurückverfolgen | Rücksprung | term: Backtrack = Rücksprung |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:261 | EN | Committing a slot | Committing a pixel | term: pixel editor has no slots |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:261 | DE | Slot wird festgelegt | Pixel wird festgelegt | term: pixel editor has no slots |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:262 | EN | Materializing checkpoint | Saving checkpoint | jargon: materialize |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:262 | DE | Prüfpunkt wird materialisiert | Zwischenstand wird gespeichert | jargon: materialize, checkpoint |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:263 | DE | Commit wird materialisiert | Ergebnis wird erstellt | jargon: commit, materialize |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs:312 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:60 | DE | Pixel links wählen | Pixel links auswählen | term: Select = auswählen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:61 | DE | Pixel rechts wählen | Pixel rechts auswählen | term: Select = auswählen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:62 | DE | Pixel darüber wählen | Pixel darüber auswählen | term: Select = auswählen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:63 | DE | Pixel darunter wählen | Pixel darunter auswählen | term: Select = auswählen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:105 | DE | "Solve", "Berechnen" | "Solve", "Lösen" | term: solve = Lösen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:109 | DE | Alle Pixel wählen | Alle Pixel auswählen | term: Select = auswählen |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:51 | DE | Leinwand-Zeiger gedrückt | Leinwand gedrückt | jargon: canvas pointer |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:52 | DE | Leinwand-Zeiger bewegt | Leinwand bewegt | jargon: canvas pointer |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:53 | DE | Leinwand-Zeiger gelöst | Leinwand losgelassen | jargon: canvas pointer; lösen collides |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:170 | DE | "Seed", "Seed" | "Seed", "Startwert" | term: Seed = Startwert |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:171 | DE | Seed ändern | Startwert ändern | term: Seed = Startwert |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:175 | DE | "Heuristic", "Heuristik" | "Heuristic", "Zellwahl" | term: Heuristic to Zellwahl |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:185 | DE | "Luby", "Luby" | "Luby", "Luby-Folge" | consistency: Luby sequence |
| 🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:191 | DE | Solver ändern | Löser ändern | term: Solver to Löser |

### 🔲️grid2d (G2D)

| File:line | Lang | Old | New | Reason |
|---|---|---|---|---|
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:564 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:568 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:600 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:618 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚦️create-rule/🧬️schema/🔣️.json:34 | DE | Eindeutige ID | Eindeutige Id | term: ID to Id (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌱️create-tile/🧬️schema/🔣️.json:32 | DE | Eindeutige ID | Eindeutige Id | term: ID to Id (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:59 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:63 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:95 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:131 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:846 | DE | Das Raster lösen, bevor das Ergebnis behalten wird. | Das Raster lösen, bevor das Ergebnis übernommen wird. | term: keep = übernehmen |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:848 | DE | Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten. | Eine Regel lockern oder eine Anheftung entfernen und erneut lösen. | term: lösen (unpin); erneut lösen |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1268 | DE | Legt die Zelle in Spalte x, Zeile y vor dem Lösen auf die angegebene Kachel fest; | Heftet die Zelle in Spalte x, Zeile y vor dem Lösen an die angegebene Kachel an; | term: user pin = anheften |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1268 | EN | Fixes the cell at column x, row y to the given tile | Pins the cell at column x, row y to the given tile | term: user pin = pin |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1269 | DE | Löst die Anheftung der Zelle in Spalte x, Zeile y, sodass | Gibt die Anheftung der Zelle in Spalte x, Zeile y frei, sodass | term: lösen (unpin) collides with solve |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1285 | DE | Lässt den Löser nur die ausgewählten Zellen kollabieren; der Rest bleibt offen. | Löst nur die ausgewählten Zellen; der Rest bleibt offen. | translation: EN says Runs the solver |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:205 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:291 | EN | Initialize domains | Prepare options | jargon: domain |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:291 | DE | Domänen initialisieren | Optionen vorbereiten | jargon: domain |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:294 | DE | Kompatibilität propagieren | Kompatibilität weitergeben | jargon: propagate |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:296 | DE | Zurückverfolgen | Rücksprung | term: Backtrack = Rücksprung |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:298 | EN | Materialize checkpoint | Save checkpoint | jargon: materialize |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:298 | DE | Checkpoint materialisieren | Zwischenstand speichern | jargon: materialize, checkpoint |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:299 | DE | Ergebnis materialisieren | Ergebnis erstellen | jargon: materialize |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:300 | DE | "Complete", "Abschließen" | "Complete", "Abgeschlossen" | consistency: Complete |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:348 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:404 | EN | Fill again. | Solve again. | consistency: Solve again |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs:404 | DE | Erneut füllen. | Erneut lösen. | consistency: Solve again |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:56 | DE | Leinwand-Zeiger gedrückt | Leinwand gedrückt | jargon: canvas pointer |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:57 | DE | Leinwand-Zeiger bewegt | Leinwand bewegt | jargon: canvas pointer |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:58 | DE | Leinwand-Zeiger gelöst | Leinwand losgelassen | jargon: canvas pointer; lösen collides |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:78 | DE | Seed ändern | Startwert ändern | term: Seed = Startwert |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:79 | DE | Solver ändern | Löser ändern | term: Solver to Löser |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:82 | DE | "Unpin Cell", "Zelle lösen" | "Unpin Cell", "Zelle freigeben" | term: lösen (unpin) collides with solve |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:88 | DE | "Release Selected", "Auswahl lösen" | "Release Selected", "Auswahl freigeben" | term: lösen (unpin) collides with solve |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:89 | DE | "Keep Preview", "Vorschau behalten" | "Keep Preview", "Vorschau übernehmen" | term: keep = übernehmen |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:127 | DE | Rasterweite setzen | Rasterfaktor setzen | term: Grid Factor |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:218 | DE | Rückschritt-Budget (leer = unbegrenzt) | Rücksprungbudget (leer = unbegrenzt) | term: Backtrack = Rücksprung |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:221 | DE | Fester Abstand | Fest | consistency: option Fixed |
| 🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:222 | DE | Geometrisches Wachstum | Geometrisch | consistency: option Geometric |

### ◻️2d (2D)

| File:line | Lang | Old | New | Reason |
|---|---|---|---|---|
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔀️change-rule/🧬️schema/🔣️.json:70 | DE | "Beziehung" | "Relation" | term: Beziehung to Relation (JSON schema) |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔀️change-rule/🧬️schema/🔣️.json:74 | DE | Beziehungsklasse | Relationsklasse | term: Beziehung to Relation (JSON schema) |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔀️change-rule/🧬️schema/🔣️.json:74 | DE | für jede Beziehung | für jede Relation | term: Beziehung to Relation (JSON schema) |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧷️change-edge-relation/🧬️schema/🔣️.json:36 | DE | "Beziehung" | "Relation" | term: Beziehung to Relation (JSON schema) |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧷️change-edge-relation/🧬️schema/🔣️.json:40 | DE | Beziehungsklasse | Relationsklasse | term: Beziehung to Relation (JSON schema) |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json:36 | DE | offenen Platz | offenen Slot | term: Platz to Slot (JSON schema) |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs:369 | DE | Dieser Steckplatz existiert nicht. | Dieser Slot existiert nicht. | term: Steckplatz to Slot |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs:372 | DE | Diese Kennung ist bereits vergeben. | Diese Id ist bereits vergeben. | term: Kennung/ID to Id |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs:380 | DE | Wähle zuerst mindestens einen Slot aus. | Zuerst mindestens einen Slot auswählen. | form: du to neutral |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs:381 | DE | Behalte mindestens eine Kachel. | Mindestens eine Kachel behalten. | form: du to neutral |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:344 | DE | "▶ Kollabiert" | "▶ Kollabieren" | grammar: progress label |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:355 | DE | "Seed", "Seed" | "Seed", "Startwert" | term: Seed = Startwert |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:359 | DE | "Decided", "Entschieden" | "Decided", "Festgelegt" | term: Decided = Festgelegt |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:155 | DE | Legt jeden gewählten Slot auf eine Kachel fest (die angegebene oder aktive), als ein Rückgängig-Schritt. | Heftet jeden gewählten Slot an eine Kachel an (die angegebene oder gewählte), als ein Rückgängig-Schritt. | term: user pin = anheften |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:155 | EN | Fixes every selected slot to one tile | Pins every selected slot to one tile | term: user pin = pin |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:155 | DE | als ein Rückgängig-Schritt | in einem rückgängig machbaren Schritt | grammar: undo step, as 3D |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:156 | DE | Lässt jedem gewählten Slot nur die genannten Kacheln und löst seine Anheftung, als ein Rückgängig-Schritt; | Schränkt jeden gewählten Slot auf die genannten Kacheln ein und gibt seine Anheftung frei, als ein Rückgängig-Schritt; | term: lösen (unpin) collides with solve |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:156 | DE | als ein Rückgängig-Schritt | in einem rückgängig machbaren Schritt | grammar: undo step, as 3D |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:157 | DE | Löst Anheftungen und Einschränkungen aller gewählten Slots als ein Rückgängig-Schritt. | Entfernt Anheftungen und Einschränkungen aller gewählten Slots als ein Rückgängig-Schritt. | term: lösen (unpin) collides with solve |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:157 | DE | als ein Rückgängig-Schritt | in einem rückgängig machbaren Schritt | grammar: undo step, as 3D |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:158 | DE | als ein Rückgängig-Schritt | in einem rückgängig machbaren Schritt | grammar: undo step, as 3D |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:170 | DE | Legt einen Slot auf die angegebene Kachel fest, ohne Angabe auf die gewählte Kachel; | Heftet einen Slot an die angegebene Kachel an, ohne Angabe an die gewählte Kachel; | term: user pin = anheften |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:170 | EN | Fixes one slot to the given tile | Pins one slot to the given tile | term: user pin = pin |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:171 | DE | Löst die Kachelanheftung eines Slots, sodass | Gibt die Kachelanheftung eines Slots frei, sodass | term: lösen (unpin) collides with solve |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs:176 | DE | ihre Kennung zeigt | ihre Id zeigt | term: Kennung to Id |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:67 | DE | Eine Regel lockern oder einen angehefteten Slot lösen und erneut starten. | Eine Regel lockern oder eine Anheftung entfernen und erneut lösen. | term: lösen (unpin); erneut lösen |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:165 | EN | Initializing domains | Preparing options | jargon: domain |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:165 | DE | Domänen werden initialisiert | Optionen werden vorbereitet | jargon: domain |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:168 | DE | Kompatibilität wird fortgepflanzt | Kompatibilität wird weitergegeben | term: one word for propagate |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:170 | DE | Zurückverfolgen | Rücksprung | term: Backtrack = Rücksprung |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:171 | DE | Slot wird festgeschrieben | Slot wird festgelegt | term: festlegen only for solver-decided |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:172 | EN | Materializing checkpoint | Saving checkpoint | jargon: materialize |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:172 | DE | Prüfpunkt wird materialisiert | Zwischenstand wird gespeichert | jargon: materialize, checkpoint |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:173 | DE | Commit wird materialisiert | Ergebnis wird erstellt | jargon: commit, materialize |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:174 | DE | "Complete", "Fertig" | "Complete", "Abgeschlossen" | consistency: Complete |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs:226 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:175 | DE | "Heuristic", "Heuristik" | "Heuristic", "Slotwahl" | term: Heuristic to Slotwahl |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:180 | DE | Rücksprung-Budget (leer: unbegrenzt) | Rücksprungbudget (leer = unbegrenzt) | term and punctuation |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:185 | DE | "Luby", "Luby" | "Luby", "Luby-Folge" | consistency: Luby sequence |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:187 | DE | Neustart-Basis (leer bei nie) | Neustart-Basis (leer = nie) | punctuation |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:209 | DE | "Seed", "Seed" | "Seed", "Startwert" | term: Seed = Startwert |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:209 | DE | Seed ändern | Startwert ändern | term: Seed = Startwert |
| ◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:210 | DE | Solver ändern | Löser ändern | term: Solver to Löser |

### 🧱️grid3d (G3D)

| File:line | Lang | Old | New | Reason |
|---|---|---|---|---|
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:285 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:289 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:321 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json:339 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-tile/🧬️schema/🔣️.json:35 | EN | "New ID" | "New Id" | term: ID to Id (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-tile/🧬️schema/🔣️.json:36 | DE | Neue ID | Neue Id | term: ID to Id (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-tile/🧬️schema/🔣️.json:40 | DE | Neue eindeutige ID | Neue eindeutige Id | term: ID to Id (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:59 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:63 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:95 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json:131 | DE | Rückschritt-Budget | Rücksprungbudget | term: Backtrack = Rücksprung (JSON schema) |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:938 | DE | Die Solver-Einstellungen sind unvollständig; bitte Zellwahl, Neustart und Anzahl der Versuche angeben. | Die Löser-Einstellungen sind unvollständig; Zellwahl, Neustart und Anzahl der Versuche angeben. | term: Solver to Löser; form |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:939 | DE | Eine Solver-Einstellung hat | Eine Löser-Einstellung hat | term: Solver to Löser |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1221 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1226 | DE | ID, Gewicht | Id, Gewicht | term: ID to Id |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1227 | DE | neue ID | neue Id | term: ID to Id |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1232 | DE | Legt die genannten oder ausgewählten Zellen auf eine Kachel fest, ohne Angabe die gewählte; | Heftet die genannten oder ausgewählten Zellen an eine Kachel an, ohne Angabe an die gewählte; | term: user pin = anheften |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1232 | EN | Fixes the named or selected cells to one tile | Pins the named or selected cells to one tile | term: user pin = pin |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:1270 | DE | Solver-Einstellungen | Löser-Einstellungen | term: Solver to Löser |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:84 | DE | "Luby", "Luby" | "Luby", "Luby-Folge" | consistency: Luby sequence |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:129 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:363 | EN | Initialize domains | Prepare options | jargon: domain |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:363 | DE | Domänen initialisieren | Optionen vorbereiten | jargon: domain |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:366 | DE | Kompatibilität propagieren | Kompatibilität weitergeben | jargon: propagate |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:368 | DE | Zurückverfolgen | Rücksprung | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:370 | EN | Materialize checkpoint | Save checkpoint | jargon: materialize |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:370 | DE | Checkpoint materialisieren | Zwischenstand speichern | jargon: materialize, checkpoint |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:371 | DE | Ergebnis materialisieren | Ergebnis erstellen | jargon: materialize |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs:424 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs:94 | DE | Seed ändern | Startwert ändern | term: Seed = Startwert |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs:98 | DE | Solver ändern | Löser ändern | term: Solver to Löser |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs:201 | DE | "Seed", "Seed" | "Seed", "Startwert" | term: Seed = Startwert |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs:214 | DE | Rückschritt-Budget (leer = unbegrenzt) | Rücksprungbudget (leer = unbegrenzt) | term: Backtrack = Rücksprung |
| 🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs:215 | DE | "Luby", "Luby" | "Luby", "Luby-Folge" | consistency: Luby sequence |

### 🧊️3d (3D)

| File:line | Lang | Old | New | Reason |
|---|---|---|---|---|
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️change-tile-media/🧬️schema/🔣️.json:217 | EN | "Child ID" | "Child Id" | term: ID to Id (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️change-tile-media/🧬️schema/🔣️.json:218 | DE | Kind-ID | Kind-Id | term: ID to Id (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖼️change-tile-media/🧬️schema/🔣️.json:239 | DE | Artefakt-ID | Artefakt-Id | term: ID to Id (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🀄️create-tile/🧬️schema/🔣️.json:281 | EN | "Child ID" | "Child Id" | term: ID to Id (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🀄️create-tile/🧬️schema/🔣️.json:282 | DE | Kind-ID | Kind-Id | term: ID to Id (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🀄️create-tile/🧬️schema/🔣️.json:303 | DE | Artefakt-ID | Artefakt-Id | term: ID to Id (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧩️create-slot/🧬️schema/🔣️.json:163 | DE | Fixierte Kachel | Angeheftete Kachel | term: pinned = angeheftet (JSON schema) |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:235 | EN | "Color", "Farbe" | "Colour", "Farbe" | spelling: EN colour |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:251 | DE | Startplatz | Start-Slot | term: Platz to Slot |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:252 | DE | Zielplatz | Ziel-Slot | term: Platz to Slot |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:284 | DE | Legt einen Slot auf die angegebene Kachel fest, ohne Angabe auf die gewählte Kachel; | Heftet einen Slot an die angegebene Kachel an, ohne Angabe an die gewählte Kachel; | term: user pin = anheften |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:284 | EN | Fixes one slot to the given tile | Pins one slot to the given tile | term: user pin = pin |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:285 | DE | Löst die Kachelanheftung eines Slots, sodass | Gibt die Kachelanheftung eines Slots frei, sodass | term: lösen (unpin) collides with solve |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:290 | DE | ihre Kennung und Regeln | ihre Id und Regeln | term: Kennung to Id |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:291 | EN | dimensions and color of a tile | dimensions and colour of a tile | spelling: EN colour |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:292 | DE | Ändert die Beziehung einer Regel | Ändert die Relation einer Regel | term: Beziehung to Relation |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:293 | DE | zu den angegebenen Plätzen und legt ihre Beziehung fest. | zu den angegebenen Slots und legt ihre Relation fest. | term: Platz/Beziehung to Slot/Relation |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔗️graph-view-and-editor/🦀️.rs:58 | DE | Solver-Einstellungen | Löser-Einstellungen | term: Solver to Löser |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔗️graph-view-and-editor/🦀️.rs:60 | DE | Wählen Sie zuerst mindestens einen Slot aus. | Zuerst mindestens einen Slot auswählen. | form: Sie to neutral |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔗️graph-view-and-editor/🦀️.rs:61 | DE | Es gibt noch nichts zu übernehmen: zuerst lösen. | Noch nichts zu übernehmen. Zuerst lösen. | consistency with 2D |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔗️graph-view-and-editor/🦀️.rs:63 | DE | Öffnen Sie ein Fenster dieses Dokuments, um den Löser zu starten. | Ein Fenster dieses Dokuments öffnen, um den Löser zu starten. | form: Sie to neutral |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:126 | DE | "Luby", "Luby" | "Luby", "Luby-Folge" | consistency: Luby sequence |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:139 | DE | Solver ändern | Löser ändern | term: Solver to Löser |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:142 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:392 | DE | Startplatz | Start-Slot | term: Platz to Slot |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:393 | DE | Zielplatz | Ziel-Slot | term: Platz to Slot |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:450 | EN | "Color", "Farbe" | "Colour", "Farbe" | spelling: EN colour |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:64 | DE | Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten. | Eine Regel lockern oder eine Anheftung entfernen und erneut lösen. | term: lösen (unpin); erneut lösen |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:154 | EN | Initializing domains | Preparing options | jargon: domain |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:154 | DE | Domänen werden initialisiert | Optionen werden vorbereitet | jargon: domain |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:157 | DE | Kompatibilität wird fortgepflanzt | Kompatibilität wird weitergegeben | term: one word for propagate |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:159 | DE | Zurückverfolgen | Rücksprung | term: Backtrack = Rücksprung |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:160 | DE | Slot wird festgeschrieben | Slot wird festgelegt | term: festlegen only for solver-decided |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:162 | DE | Commit wird materialisiert | Ergebnis wird erstellt | jargon: commit, materialize |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:163 | DE | "Complete", "Fertig" | "Complete", "Abgeschlossen" | consistency: Complete |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:215 | DE | Rückschritte | Rücksprünge | term: Backtrack = Rücksprung |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:186 | DE | "Heuristic", "Heuristik" | "Heuristic", "Slotwahl" | term: Heuristic to Slotwahl |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:191 | DE | Rücksprung-Budget (leer: unbegrenzt) | Rücksprungbudget (leer = unbegrenzt) | term and punctuation |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:196 | DE | "Luby", "Luby" | "Luby", "Luby-Folge" | consistency: Luby sequence |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:198 | DE | Neustart-Basis (leer bei nie) | Neustart-Basis (leer = nie) | punctuation |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:220 | DE | "Seed", "Seed" | "Seed", "Startwert" | term: Seed = Startwert |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:220 | DE | Seed ändern | Startwert ändern | term: Seed = Startwert |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:221 | DE | Solver ändern | Löser ändern | term: Solver to Löser |
| 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:286 | DE | "Finished", "Fertig" | "Finished", "Abgeschlossen" | consistency: Complete |

