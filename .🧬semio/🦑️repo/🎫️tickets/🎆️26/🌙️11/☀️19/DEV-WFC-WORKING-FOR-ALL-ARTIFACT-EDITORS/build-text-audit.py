import os, re, csv, collections
ROOT = "/Users/ueli/Documents/semio"
ART = os.path.join(ROOT, "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts")
TICKET = os.path.dirname(os.path.abspath(__file__))
EDITORS = [("🖼️bitmap", "BMP"), ("🔲️grid2d", "G2D"), ("◻️2d", "2D"), ("🧱️grid3d", "G3D"), ("🧊️3d", "3D")]
ALL = None
R = [
 ("DE", "Wähle zuerst mindestens einen Slot aus.", "Zuerst mindestens einen Slot auswählen.", "form: du to neutral", {"2D"}),
 ("DE", "Wählen Sie zuerst mindestens einen Slot aus.", "Zuerst mindestens einen Slot auswählen.", "form: Sie to neutral", {"3D"}),
 ("DE", "Behalte mindestens eine Kachel.", "Mindestens eine Kachel behalten.", "form: du to neutral", ALL),
 ("DE", "Öffnen Sie ein Fenster dieses Dokuments, um den Löser zu starten.", "Ein Fenster dieses Dokuments öffnen, um den Löser zu starten.", "form: Sie to neutral", ALL),
 ("DE", "Die Solver-Einstellungen sind unvollständig; bitte Zellwahl, Neustart und Anzahl der Versuche angeben.", "Die Löser-Einstellungen sind unvollständig; Zellwahl, Neustart und Anzahl der Versuche angeben.", "term: Solver to Löser; form", {"G3D"}),
 ("DE", "Solver-Einstellungen", "Löser-Einstellungen", "term: Solver to Löser", ALL),
 ("DE", "Eine Solver-Einstellung hat", "Eine Löser-Einstellung hat", "term: Solver to Löser", ALL),
 ("DE", "Solver ändern", "Löser ändern", "term: Solver to Löser", ALL),
 ("DE", "Dieser Steckplatz existiert nicht.", "Dieser Slot existiert nicht.", "term: Steckplatz to Slot", ALL),
 ("DE", "Startplatz", "Start-Slot", "term: Platz to Slot", ALL),
 ("DE", "Zielplatz", "Ziel-Slot", "term: Platz to Slot", ALL),
 ("DE", "zu den angegebenen Plätzen und legt ihre Beziehung fest.", "zu den angegebenen Slots und legt ihre Relation fest.", "term: Platz/Beziehung to Slot/Relation", ALL),
 ("DE", "Ändert die Beziehung einer Regel", "Ändert die Relation einer Regel", "term: Beziehung to Relation", ALL),
 ("EN", "Committing a slot", "Committing a pixel", "term: pixel editor has no slots", {"BMP"}),
 ("DE", "Slot wird festgelegt", "Pixel wird festgelegt", "term: pixel editor has no slots", {"BMP"}),
 ("DE", "Slot wird festgeschrieben", "Slot wird festgelegt", "term: festlegen only for solver-decided", ALL),
 ("DE", "Kompatibilität wird propagiert", "Kompatibilität wird weitergegeben", "jargon: propagate", ALL),
 ("DE", "Kompatibilität wird fortgepflanzt", "Kompatibilität wird weitergegeben", "term: one word for propagate", ALL),
 ("DE", "Kompatibilität propagieren", "Kompatibilität weitergeben", "jargon: propagate", ALL),
 ("EN", "Initializing domains", "Preparing options", "jargon: domain", {"BMP", "2D", "3D"}),
 ("DE", "Domänen werden initialisiert", "Optionen werden vorbereitet", "jargon: domain", {"BMP", "2D", "3D"}),
 ("EN", "Initialize domains", "Prepare options", "jargon: domain", {"G2D", "G3D"}),
 ("DE", "Domänen initialisieren", "Optionen vorbereiten", "jargon: domain", {"G2D", "G3D"}),
 ("EN", "Materializing checkpoint", "Saving checkpoint", "jargon: materialize", {"BMP", "2D"}),
 ("DE", "Prüfpunkt wird materialisiert", "Zwischenstand wird gespeichert", "jargon: materialize, checkpoint", {"BMP", "2D"}),
 ("EN", "Materialize checkpoint", "Save checkpoint", "jargon: materialize", {"G2D", "G3D"}),
 ("DE", "Checkpoint materialisieren", "Zwischenstand speichern", "jargon: materialize, checkpoint", {"G2D", "G3D"}),
 ("DE", "Commit wird materialisiert", "Ergebnis wird erstellt", "jargon: commit, materialize", {"BMP", "2D", "3D"}),
 ("DE", "Ergebnis materialisieren", "Ergebnis erstellen", "jargon: materialize", {"G2D", "G3D"}),
 ("DE", "Zurückverfolgen", "Rücksprung", "term: Backtrack = Rücksprung", ALL),
 ("DE", "Rückschritte", "Rücksprünge", "term: Backtrack = Rücksprung", ALL),
 ("DE", "Rückschritt-Budget (leer = unbegrenzt)", "Rücksprungbudget (leer = unbegrenzt)", "term: Backtrack = Rücksprung", {"G2D", "G3D"}),
 ("DE", "Rücksprung-Budget (leer: unbegrenzt)", "Rücksprungbudget (leer = unbegrenzt)", "term and punctuation", {"2D", "3D"}),
 ("DE", "Neustart-Basis (leer bei nie)", "Neustart-Basis (leer = nie)", "punctuation", ALL),
 ("DE", "Fester Abstand", "Fest", "consistency: option Fixed", {"G2D"}),
 ("DE", "Geometrisches Wachstum", "Geometrisch", "consistency: option Geometric", {"G2D"}),
 ("DE", ", \"Luby\")", ", \"Luby-Folge\")", "consistency: Luby sequence", ALL),
 ("DE", ", \"Seed\")", ", \"Startwert\")", "term: Seed = Startwert", ALL),
 ("DE", "Seed ändern", "Startwert ändern", "term: Seed = Startwert", ALL),
 ("DE", "Diese Kennung ist bereits vergeben.", "Diese Id ist bereits vergeben.", "term: Kennung/ID to Id", ALL),
 ("DE", "ihre Kennung zeigt", "ihre Id zeigt", "term: Kennung to Id", ALL),
 ("DE", "ihre Kennung und Regeln", "ihre Id und Regeln", "term: Kennung to Id", ALL),
 ("DE", "ID, Gewicht", "Id, Gewicht", "term: ID to Id", ALL),
 ("DE", "neue ID", "neue Id", "term: ID to Id", ALL),
 ("DE", ", \"Heuristik\")", ", \"Zellwahl\")", "term: Heuristic to Zellwahl", {"BMP"}),
 ("DE", ", \"Heuristik\")", ", \"Slotwahl\")", "term: Heuristic to Slotwahl", {"2D", "3D"}),
 ("DE", "die Heuristik zur Zellwahl", "die Zellwahl", "term: Heuristic", {"BMP"}),
 ("DE", "Rasterweite setzen", "Rasterfaktor setzen", "term: Grid Factor", {"G2D"}),
 ("DE", ", \"Abschließen\")", ", \"Abgeschlossen\")", "consistency: Complete", {"G2D"}),
 ("DE", ", \"Fertig\")", ", \"Abgeschlossen\")", "consistency: Complete", {"2D", "3D"}),
 ("DE", ", \"Vorschau behalten\")", ", \"Vorschau übernehmen\")", "term: keep = übernehmen", {"G2D"}),
 ("DE", "bis es angeheftet wird, das Dokument ändert sich nicht.", "bis es übernommen wird, das Dokument ändert sich nicht.", "term: pin is not keep", {"BMP"}),
 ("DE", "bis es behalten wird.", "bis es übernommen wird.", "term: keep = übernehmen", {"BMP"}),
 ("DE", "das Dokument ändert sich nicht, Ergebnis behalten übernimmt es.", "das Dokument ändert sich nicht, erst „Ergebnis übernehmen“ schreibt es hinein.", "term: keep = übernehmen", {"BMP"}),
 ("DE", "Das Raster lösen, bevor das Ergebnis behalten wird.", "Das Raster lösen, bevor das Ergebnis übernommen wird.", "term: keep = übernehmen", {"G2D"}),
 ("DE", ", \"Berechnen\")", ", \"Lösen\")", "term: solve = Lösen", {"BMP"}),
 ("DE", "für die Berechnung.", "zum Lösen.", "term: solve = Lösen", {"BMP"}),
 ("DE", "Eine neue Berechnung wurde gestartet.", "Ein neuer Lösevorgang wurde gestartet.", "term: solve = Lösen", {"BMP"}),
 ("DE", "Die Berechnung wurde abgebrochen.", "Der Lösevorgang wurde abgebrochen.", "term: solve = Lösen", {"BMP"}),
 ("DE", "Der gespeicherte Lösungsstand", "Der gespeicherte Zustand", "term: checkpoint = gespeicherter Zustand", {"BMP"}),
 ("DE", "seit dem gespeicherten Stand geändert", "seit dem gespeicherten Zustand geändert", "term: checkpoint = gespeicherter Zustand", {"BMP"}),
 ("DE", "Legt die angegebenen Ausgabepixel (sonst die gewählten) vor dem Lösen auf eine Palettenfarbe fest und hebt", "Heftet die angegebenen Ausgabepixel (sonst die gewählten) vor dem Lösen an eine Palettenfarbe an und hebt", "term: user pin = anheften, festlegen only solver", {"BMP"}),
 ("EN", "Fixes the given output pixels", "Pins the given output pixels", "term: user pin = pin", {"BMP"}),
 ("DE", "Legt die Zelle in Spalte x, Zeile y vor dem Lösen auf die angegebene Kachel fest;", "Heftet die Zelle in Spalte x, Zeile y vor dem Lösen an die angegebene Kachel an;", "term: user pin = anheften", {"G2D"}),
 ("EN", "Fixes the cell at column x, row y to the given tile", "Pins the cell at column x, row y to the given tile", "term: user pin = pin", {"G2D"}),
 ("DE", "Legt einen Slot auf die angegebene Kachel fest, ohne Angabe auf die gewählte Kachel;", "Heftet einen Slot an die angegebene Kachel an, ohne Angabe an die gewählte Kachel;", "term: user pin = anheften", {"2D", "3D"}),
 ("EN", "Fixes one slot to the given tile", "Pins one slot to the given tile", "term: user pin = pin", {"2D", "3D"}),
 ("DE", "Legt jeden gewählten Slot auf eine Kachel fest (die angegebene oder aktive), als ein Rückgängig-Schritt.", "Heftet jeden gewählten Slot an eine Kachel an (die angegebene oder gewählte), als ein Rückgängig-Schritt.", "term: user pin = anheften", {"2D"}),
 ("EN", "Fixes every selected slot to one tile", "Pins every selected slot to one tile", "term: user pin = pin", {"2D"}),
 ("DE", "Legt die genannten oder ausgewählten Zellen auf eine Kachel fest, ohne Angabe die gewählte;", "Heftet die genannten oder ausgewählten Zellen an eine Kachel an, ohne Angabe an die gewählte;", "term: user pin = anheften", {"G3D"}),
 ("EN", "Fixes the named or selected cells to one tile", "Pins the named or selected cells to one tile", "term: user pin = pin", {"G3D"}),
 ("DE", "Löst die Anheftung der Zelle in Spalte x, Zeile y, sodass", "Gibt die Anheftung der Zelle in Spalte x, Zeile y frei, sodass", "term: lösen (unpin) collides with solve", {"G2D"}),
 ("DE", "Löst die Kachelanheftung eines Slots, sodass", "Gibt die Kachelanheftung eines Slots frei, sodass", "term: lösen (unpin) collides with solve", {"2D", "3D"}),
 ("DE", "Lässt jedem gewählten Slot nur die genannten Kacheln und löst seine Anheftung, als ein Rückgängig-Schritt;", "Schränkt jeden gewählten Slot auf die genannten Kacheln ein und gibt seine Anheftung frei, als ein Rückgängig-Schritt;", "term: lösen (unpin) collides with solve", {"2D"}),
 ("DE", "Löst Anheftungen und Einschränkungen aller gewählten Slots als ein Rückgängig-Schritt.", "Entfernt Anheftungen und Einschränkungen aller gewählten Slots als ein Rückgängig-Schritt.", "term: lösen (unpin) collides with solve", {"2D"}),
 ("DE", "Löst Anheftungen und Einschränkungen der angegebenen Ausgabepixel", "Entfernt Anheftungen und Einschränkungen der angegebenen Ausgabepixel", "term: lösen (unpin) collides with solve", {"BMP"}),
 ("DE", ", \"Zelle lösen\")", ", \"Zelle freigeben\")", "term: lösen (unpin) collides with solve", {"G2D"}),
 ("DE", ", \"Auswahl lösen\")", ", \"Auswahl freigeben\")", "term: lösen (unpin) collides with solve", {"G2D"}),
 ("DE", "Lässt den Löser nur die ausgewählten Zellen kollabieren; der Rest bleibt offen.", "Löst nur die ausgewählten Zellen; der Rest bleibt offen.", "translation: EN says Runs the solver", {"G2D"}),
 ("DE", "Eine Regel lockern oder einen angehefteten Slot lösen und erneut starten.", "Eine Regel lockern oder eine Anheftung entfernen und erneut lösen.", "term: lösen (unpin); erneut lösen", {"2D"}),
 ("DE", "Eine Regel lockern oder eine angeheftete Zelle lösen und erneut starten.", "Eine Regel lockern oder eine Anheftung entfernen und erneut lösen.", "term: lösen (unpin); erneut lösen", {"G2D", "3D"}),
 ("DE", ", \"Entschieden\")", ", \"Festgelegt\")", "term: Decided = Festgelegt", {"2D"}),
 ("DE", "\"▶ Kollabiert\"", "\"▶ Kollabieren\"", "grammar: progress label", {"2D"}),
 ("DE", "Es gibt noch nichts zu übernehmen: zuerst lösen.", "Noch nichts zu übernehmen. Zuerst lösen.", "consistency with 2D", {"3D"}),
 ("EN", "Fill again.", "Solve again.", "consistency: Solve again", {"G2D"}),
 ("DE", "Erneut füllen.", "Erneut lösen.", "consistency: Solve again", {"G2D"}),
 ("EN", "\"Color\", \"Farbe\"", "\"Colour\", \"Farbe\"", "spelling: EN colour", {"3D"}),
 ("EN", "dimensions and color of a tile", "dimensions and colour of a tile", "spelling: EN colour", {"3D"}),
 ("DE", "Pixel links wählen", "Pixel links auswählen", "term: Select = auswählen", {"BMP"}),
 ("DE", "Pixel rechts wählen", "Pixel rechts auswählen", "term: Select = auswählen", {"BMP"}),
 ("DE", "Pixel darüber wählen", "Pixel darüber auswählen", "term: Select = auswählen", {"BMP"}),
 ("DE", "Pixel darunter wählen", "Pixel darunter auswählen", "term: Select = auswählen", {"BMP"}),
 ("DE", "Alle Pixel wählen", "Alle Pixel auswählen", "term: Select = auswählen", {"BMP"}),
 ("DE", "Leinwand-Zeiger gedrückt", "Leinwand gedrückt", "jargon: canvas pointer", {"BMP", "G2D"}),
 ("DE", "Leinwand-Zeiger bewegt", "Leinwand bewegt", "jargon: canvas pointer", {"BMP", "G2D"}),
 ("DE", "Leinwand-Zeiger gelöst", "Leinwand losgelassen", "jargon: canvas pointer; lösen collides", {"BMP", "G2D"}),
 ("DE", "als ein Rückgängig-Schritt", "in einem rückgängig machbaren Schritt", "grammar: undo step, as 3D", ALL),
 ("DE", "Rückschritt-Budget", "Rücksprungbudget", "term: Backtrack = Rücksprung (JSON schema)", ALL),
 ("DE", "Heuristik", "Zellwahl", "term: Heuristic to Zellwahl (JSON schema)", {"BMP"}),
 ("DE", "\"Beziehung\"", "\"Relation\"", "term: Beziehung to Relation (JSON schema)", {"2D", "3D"}),
 ("DE", "Beziehungsklasse", "Relationsklasse", "term: Beziehung to Relation (JSON schema)", {"2D", "3D"}),
 ("DE", "für jede Beziehung", "für jede Relation", "term: Beziehung to Relation (JSON schema)", {"2D", "3D"}),
 ("DE", "offenen Platz", "offenen Slot", "term: Platz to Slot (JSON schema)", {"2D"}),
 ("DE", "Fixierte Kachel", "Angeheftete Kachel", "term: pinned = angeheftet (JSON schema)", {"3D"}),
 ("EN", "\"New ID\"", "\"New Id\"", "term: ID to Id (JSON schema)", {"G3D"}),
 ("DE", "Neue ID", "Neue Id", "term: ID to Id (JSON schema)", {"G3D"}),
 ("DE", "Neue eindeutige ID", "Neue eindeutige Id", "term: ID to Id (JSON schema)", {"G3D"}),
 ("EN", "\"Child ID\"", "\"Child Id\"", "term: ID to Id (JSON schema)", {"3D"}),
 ("DE", "Kind-ID", "Kind-Id", "term: ID to Id (JSON schema)", {"3D"}),
 ("DE", "Artefakt-ID", "Artefakt-Id", "term: ID to Id (JSON schema)", {"3D"}),
 ("DE", "Eindeutige ID", "Eindeutige Id", "term: ID to Id (JSON schema)", {"G2D"}),
]

TERMS = [
 ("Solver", "Löser", "replaces \"Solver\" (Solver-Einstellungen, Solver ändern)"),
 ("Slot", "Slot", "replaces \"Steckplatz\", \"Platz\", \"Startplatz\", \"Zielplatz\" (cells: Zelle; pixels: Pixel)"),
 ("Tile", "Kachel", "kept; already consistent in all five editors"),
 ("Pin (user action)", "anheften, Anheftung, angeheftet", "replaces \"festlegen\", \"fixieren\" for user pins; \"Angeheftet\" stays the pinned state"),
 ("Unpin / release", "freigeben, entfernen", "replaces \"lösen\" in the unpin sense, which collides with solve"),
 ("Fixed by solver", "festgelegt", "only for slots/cells the solver decided (Decided, Commit slot)"),
 ("Keep (result)", "übernehmen", "replaces \"behalten\" for a solve or fill result (behalten stays for candidates and tiles)"),
 ("Solve", "lösen, Lösung, Lösevorgang", "replaces \"Berechnen\", \"Berechnung\", \"Lösungsstand\""),
 ("Backtrack", "Rücksprung, Rücksprünge, Rücksprungbudget", "replaces \"Zurückverfolgen\", \"Rückschritt(e)\""),
 ("Seed", "Startwert", "replaces \"Seed\" (labels and \"Seed ändern\")"),
 ("ID", "Id", "replaces \"Kennung\" and \"ID\""),
 ("Heuristic", "Zellwahl (bitmap, grids), Slotwahl (slot editors)", "replaces \"Heuristik\""),
 ("Propagate", "weitergeben", "replaces \"propagieren\", \"propagiert\", \"fortgepflanzt\""),
 ("Domain", "Optionen", "replaces \"Domänen\" (CSP jargon)"),
 ("Materialize", "speichern, erstellen", "replaces \"materialisieren\" (progress steps)"),
 ("Checkpoint", "Zwischenstand, gespeicherter Zustand", "replaces \"Checkpoint\", \"Prüfpunkt\", \"Lösungsstand\""),
 ("Relation", "Relation", "replaces \"Beziehung\""),
 ("Grid factor", "Rasterfaktor", "replaces \"Rasterweite\""),
 ("Select", "auswählen", "replaces \"wählen\" for the Select action (wählen stays for Arm)"),
 ("Complete", "Abgeschlossen", "replaces \"Fertig\", \"Abschließen\""),
 ("Form of address", "neutral (infinitive, noun, third person)", "replaces the few \"Wähle\"/\"Behalte\" (du) and \"Wählen Sie\"/\"Öffnen Sie\" (Sie); see the counts below"),
]

def in_test(lines, i):
    return any("#[cfg(test)]" in l for l in lines[:i])

rows = []; per_rule = collections.Counter()
for folder, ab in EDITORS:
    base = os.path.join(ART, folder)
    for r, d, f in os.walk(base):
        if any(x in r for x in ("/target", "/node_modules", "🧪", "/tests", "/test")):
            continue
        for x in sorted(f):
            p = os.path.join(r, x)
            if not (x.endswith(".json") or (x.endswith(".rs") and "/✏️editor" in p)):
                continue
            lines = open(p, encoding="utf-8").read().split("\n")
            for i, line in enumerate(lines):
                if "#[cfg(test)]" in line:
                    break
                for idx, (lang, old, new, why, scope) in enumerate(R):
                    if scope is not None and ab not in scope:
                        continue
                    if old == new or old not in line:
                        continue
                    shown_old, shown_new = old, new
                    if old.startswith(", \""):
                        pre = line[:line.find(old)]
                        m = re.search(r'"((?:[^"\\]|\\.)*)"\s*$', pre)
                        en = m.group(1) if m else ""
                        shown_old, shown_new = f'"{en}", "{old[3:-2]}"', f'"{en}", "{new[3:-2]}"'
                    rows.append((ab, os.path.relpath(p, ART) + ":" + str(i + 1), lang, shown_old, shown_new, why))
                    per_rule[idx] += 1
                    line = line.replace(old, new)
unmatched = [R[i][1] for i in range(len(R)) if R[i][1] != R[i][2] and per_rule[i] == 0]
texts = collections.Counter(); uniq = collections.defaultdict(set)
with open(os.path.join(TICKET, "🗑️generated", "texts.tsv"), encoding="utf-8") as fh:
    for rec in list(csv.reader(fh, delimiter="\t"))[1:]:
        texts[rec[0]] += 1; uniq[rec[0]].add((rec[3], rec[4]))
print("unmatched rules:", unmatched)
print("replacement rows:", len(rows))
out = []
A = out.append
A("# Text audit: wfc artifact editors (EN / DE)\n")
A("Scope: user-visible texts of the five WFC editors (Rust `native()`/`word()`/refusal tables and JSON schema labels) under `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/` (BMP = 🖼️bitmap, G2D = 🔲️grid2d, 2D = ◻️2d, G3D = 🧱️grid3d, 3D = 🧊️3d), non-test Rust sources under `✏️editor`. File paths below are relative to that artifacts folder. Extraction: Rust pairs by `collect-texts.py` (`🗑️generated/texts.tsv`); JSON pairs by an inline regex scan (745 en/de pairs, 114 files, 1490 strings) over the five editor folders.\n")
A("## Counts\n")
A("| Editor | Rust text pairs (occurrences) | Unique Rust EN/DE pairs | Proposed replacements (rows, Rust and JSON) |")
A("|---|---|---|---|")
names = {"BMP": "🖼️bitmap", "G2D": "🔲️grid2d", "2D": "◻️2d", "G3D": "🧱️grid3d", "3D": "🧊️3d"}
for ab in ["BMP", "G2D", "2D", "G3D", "3D"]:
    ed = [e for e in EDITORS if e[1] == ab][0][0]
    A(f"| {names[ab]} ({ab}) | {texts[ed]} | {len(uniq[ed])} | {sum(1 for r in rows if r[0] == ab)} |")
A("\nJSON schema labels (not in the counts above): 745 en/de pairs (1490 strings), 247 unique pairs, in 114 files under the five editor folders.\n")
A(f"Total replacement rows: {len(rows)}. Each row is one exact string replacement; a source line can carry several rows, and the label rows show the EN text of their pair for context.\n")
A("## Recommended form of address\n")
A("Recommendation: neutral German (infinitive, noun phrase, third person), as the framework does. Counted in `🧰️framework/🛍️products/💻️os` over 968 German strings (regex classification): 960 neutral, 4 du (for example \"Melde dich an\"), 4 Sie (for example \"Ihre Änderung\"). In the five editors: 2 du imperatives (2D: \"Wähle\", \"Behalte\") and 2 Sie imperatives (3D: \"Wählen Sie\", \"Öffnen Sie\"); the rest is neutral. The regex count is approximate; the decision does not depend on the exact numbers.\n")
A("## Term table\n")
A("| English | German | What it replaces |")
A("|---|---|---|")
for en, de, what in TERMS:
    A(f"| {en} | {de} | {what} |")
A("\nFixed decisions kept: pinned = \"Angeheftet\", pin = \"Anheften\", \"festgelegt\" only for solver decisions, \"ß\" is used (no \"ss\" for \"ß\" found).\n")
A("## Checks without a change\n")
A("- No missing or identical EN/DE pairs apart from names (Id, Slot, Tile, Status, Problem, Graph, Relation, Luby, Index, Alpha, Zoom, X, Y).")
A("- No ASCII umlaut substitutes (ae, oe, ue) and no \"ss\" for \"ß\" found in the German texts.")
A("- Refusal notices of 2D and 3D use the same German for the same situation (checkpoint loss, stale document, solver stopped, too large).")
A("- G2D notices use the raw solver codes `wfc-…` as keys (not `wfc.grid2d.…` notice ids). `validate-notices.ts` reports 32 of them as syntax errors. This is a code change, not a text change, so it is not in the table below.")
A("- Not changed, for a decision: \"Set Hover\" / \"Hover festlegen\" (3D, G3D: jargon for the pointer state), \"Weighted entropy\", \"Luby\", \"Base64\", \"Observations\", \"Fault: {0}\" and the EN \"empty\" versus \"blank\" wording of the backtrack budget.\n")
A("## Proposed replacements per editor\n")
A("Lang is EN or DE. Rules are applied in order per line; a rule with a scope only fires for its editor.\n")
for ab in ["BMP", "G2D", "2D", "G3D", "3D"]:
    A(f"### {names[ab]} ({ab})\n")
    rs = [r for r in rows if r[0] == ab]
    if not rs:
        A("No change.\n"); continue
    A("| File:line | Lang | Old | New | Reason |")
    A("|---|---|---|---|---|")
    for _, loc, lang, old, new, why in rs:
        A(f"| {loc} | {lang} | {old.replace('|', '/')} | {new.replace('|', '/')} | {why} |")
    A("")
open(os.path.join(TICKET, "text-audit.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")
print("wrote text-audit.md")
