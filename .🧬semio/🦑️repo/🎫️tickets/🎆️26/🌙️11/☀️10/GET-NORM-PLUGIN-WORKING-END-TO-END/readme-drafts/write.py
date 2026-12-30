# -*- coding: utf-8 -*-
"""📝️ Writes the READMEs of the five norms without one; `--place <norm>` copies a draft into the norm folder."""
import pathlib, sys, glob, shutil

HERE = pathlib.Path(__file__).parent
S = "🏅️standards/🔖️1/🪆️subsets/✳️any"
TRACE = S + "/🧭️spec-trace/🔣️.json"

def tests(n, oracles, german):
    head = ("The state of the tests changes with every run and is not written here. Run them:" if not german
            else "Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier. So laufen sie:")
    other = "Python oracle (independent of the program, no build)" if not german else "Python-Orakel (vom Programm unabhängig, ohne Bauen)"
    lines = [head, "", f"- Rust: `repo run @semio-tech/norm-{n}-rs:test`", f"- TypeScript: `repo run @semio-tech/norm-{n}:test`"]
    lines += [f"- {other}: `uv run python -I \"{S}/{o}\"`" for o in oracles]
    return "\n".join(lines)

def page(n, title, en, de, oracles):
    def body(t, german):
        h = ("### Status", "### What is checked", "### Not covered", "### Examples", "### Tests") if not german else ("### Stand", "### Was geprüft wird", "### Nicht abgedeckt", "### Beispiele", "### Tests")
        full = (f"The full list, clause by clause in English and German, is [the clause register]({TRACE})." if not german
                else f"Die vollständige Liste, Bestimmung für Bestimmung auf Deutsch und Englisch, steht im [Bestimmungsverzeichnis]({TRACE}).")
        return "\n\n".join([h[0], t["status"], h[1], t["checks"], full, h[2], t["not"], h[3], t["examples"], h[4], tests(n, oracles, german)])
    guide = f"Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility)."
    return "\n".join(["---", f"name: {n}", "kind: user", "---", "", f"# {title}", "", guide, "", "## English", "", body(en, False), "", "## Deutsch", "", body(de, True), ""])

P = {}
CROSS = "🔮️oracles/🌐️cross-checks/🐍️.py"

P["din4108"] = ("DIN 4108 Thermal insulation", {
"status": "Nothing on this page is verified against the printed standard: every DIN 4108 entry in the value register is marked unverified, and many limits exist only in the program. A met comparison with such a value ends as \"Unverified basis\"; a failing check stays failed. Only rows that need no unconfirmed number can pass, for example the airtightness test cases after GModG §26 and recorded findings of an installation inspection. A pass, or a report without failures, is not a proof of compliance.",
"checks": """- Envelope elements: minimum thermal resistance and areal mass (DIN 4108-2:2013-02 Table 3), minimum surface temperature factor (§6.2), U-value of layered and inhomogeneous constructions (DIN EN ISO 6946), design thermal conductivity of known materials (DIN 4108-4) and application type of insulation (DIN 4108-10, selected materials). The program compares the total resistance including the surface resistances with the minimum of Table 3; whether the standard means this has not been checked, and it may be on the unsafe side.
- Zones: summer heat protection by the solar gain index (DIN 4108-2 §8.3) for the supported cases.
- Moisture (DIN 4108-3): the condensation and drying balance with fixed boundary conditions for the layer stack, and design cases for walls, floor slabs, roofs, attic ceilings and driving rain.
- Airtightness (DIN 4108-7, DIN 4108-11, GModG §26): entered n50 value, building, zone and sample pressure tests, airtightness concept, installation inspections and adhesive evidence.
- Mould (DIN/TS 4108-8): duration of high surface humidity and steady room humidity.
- Thermal bridges (Beiblatt 2): flat surcharge for category A or B details and selected detail cases.

Most of the moisture, roof, airtightness and thermal bridge rows are design cases: they are checked only when the case and its evidence are entered in the model.""",
"not": """- DIN 4108-2:2026-05 changed requirements and methods; its tables are not implemented. The program records for which rooms sections 5, 6 and 8 apply.
- No complete automatic assessment of roofs: the layers are not classified from the model.
- No complete assessment of DIN 4108-7:2026-04 and DIN 4108-11:2026-08, and no complete mould assessment after DIN/TS 4108-8.
- The corrigendum to Beiblatt 2 (2025-02) is covered only by the linked detail cases."""},
{
"status": "Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft: Jeder Eintrag zu DIN 4108 im Werteregister ist als ungeprüft gekennzeichnet, und viele Grenzwerte stehen nur im Programm. Ein erfüllter Vergleich mit einem solchen Wert endet als \"Ungeprüfte Grundlage\"; ein nicht erfüllter Nachweis bleibt nicht erfüllt. Erfüllt sein können nur Zeilen, die keine unbestätigte Zahl brauchen, zum Beispiel die Luftdichtheitsmessungen nach GModG §26 und erfasste Befunde einer Sichtprüfung des Einbaus. Ein erfüllter Nachweis oder ein Bericht ohne Fehler ist kein Nachweis der Normkonformität.",
"checks": """- Hüllbauteile: Mindestwärmedurchlasswiderstand und flächenbezogene Masse (DIN 4108-2:2013-02 Tabelle 3), Mindesttemperaturfaktor der Oberfläche (§6.2), U-Wert geschichteter und inhomogener Aufbauten (DIN EN ISO 6946), Bemessungswert der Wärmeleitfähigkeit bekannter Baustoffe (DIN 4108-4) und Anwendungstyp von Dämmstoffen (DIN 4108-10, ausgewählte Stoffe). Das Programm vergleicht den Wärmedurchgangswiderstand einschließlich der Übergangswiderstände mit dem Mindestwert der Tabelle 3; ob die Norm das meint, ist nicht geprüft, und es kann auf der unsicheren Seite liegen.
- Zonen: sommerlicher Wärmeschutz über den Sonneneintragskennwert (DIN 4108-2 §8.3) für die unterstützten Fälle.
- Feuchte (DIN 4108-3): Tauwasser- und Verdunstungsbilanz mit festen Randbedingungen für den Schichtaufbau sowie Nachweisfälle für Wände, Bodenplatten, Dächer, Geschossdecken zum Dachraum und Schlagregen.
- Luftdichtheit (DIN 4108-7, DIN 4108-11, GModG §26): eingegebener n50-Wert, Messungen an Gebäude, Zone und Stichprobe, Luftdichtheitskonzept, Einbauprüfungen und Klebstoffnachweise.
- Schimmel (DIN/TS 4108-8): Dauer hoher Oberflächenfeuchte und stationäre Raumluftfeuchte.
- Wärmebrücken (Beiblatt 2): pauschaler Zuschlag für Details der Kategorie A oder B und ausgewählte Detailfälle.

Die meisten Zeilen zu Feuchte, Dach, Luftdichtheit und Wärmebrücken sind Nachweisfälle: Sie werden nur geprüft, wenn der Fall und seine Belege im Modell eingetragen sind.""",
"not": """- DIN 4108-2:2026-05 ändert Anforderungen und Verfahren; ihre Tabellen sind nicht umgesetzt. Das Programm erfasst, für welche Räume die Abschnitte 5, 6 und 8 gelten.
- Keine vollständige automatische Beurteilung von Dächern: Die Schichten werden nicht aus dem Modell eingeordnet.
- Keine vollständige Beurteilung nach DIN 4108-7:2026-04 und DIN 4108-11:2026-08 und keine vollständige Schimmelbeurteilung nach DIN/TS 4108-8.
- Die Berichtigung zum Beiblatt 2 (2025-02) ist nur in den verknüpften Detailfällen abgedeckt."""},
[CROSS])
P["din4108"][1]["examples"] = """- "Compliant ETICS dwelling": no check fails; checks with unconfirmed values stay open, so the report does not claim compliance.
- "Failing thin insulation": the north wall is too weakly insulated; among other rows its surface temperature factor fails.

1. Open "Failing thin insulation" and select a failing row in the checks window.
2. Make the insulation layer of the wall thicker in Properties and watch the rows of this wall change."""
P["din4108"][2]["examples"] = """- "Regelgerechtes WDVS-Wohnhaus": Kein Nachweis ist nicht erfüllt; Nachweise mit unbestätigten Werten bleiben offen, der Bericht behauptet daher keine Konformität.
- "Versagende Dämmung": Die Nordwand ist zu schwach gedämmt; unter anderem ist ihr Temperaturfaktor nicht erfüllt.

1. "Versagende Dämmung" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen.
2. Die Dämmschicht der Wand in den Eigenschaften dicker machen und die Zeilen dieser Wand verfolgen."""

P["din16798"] = ("DIN EN 16798 Indoor environment and ventilation", {
"status": "Nothing on this page is verified against the printed standard: every DIN EN 16798 entry in the value register is marked unverified, and further limits exist only in the program. Most met comparisons therefore end as \"Unverified basis\"; a failing check stays failed. A few rows can read as passing, for example the outdoor air row of a zone for some design routes. A pass is not a proof of compliance.",
"checks": """- Thermal comfort (part 1): seasonal design temperatures, adaptive limits for free-running buildings, PMV and PPD, draught, local discomfort, personal fan correction and an annual series of 8,760 hourly values.
- Indoor air: outdoor air, carbon dioxide, humidity, the design routes for non-residential zones, very-low-pollution projects, purge and reduced airflow.
- Lighting and noise: entered illuminance and equipment sound levels.
- Ventilation systems (parts 3 and 5-1): design flow, filtration, heat recovery, humidification, capacity, specific fan power and annual fan electricity; duct leakage.
- Records (part 7): envelope pressure test, site wind speed and a single-zone airflow balance are reported.
- Inspection (part 17): a documented record of the inspection, its scope and its observations.

Many rows report recorded evidence without judging it; some need inputs that only an inspection or a measurement gives.""",
"not": """- Remaining indoor environment criteria of part 1 and the national annex.
- DIN EN 16798-3:2026-10; the program checks the edition of 2017.
- The monthly method of part 5-2 (only an explicit Slovenian simplified estimate), infiltration and cellar ventilation of part 7, cooling systems of parts 9, 13 and 15, and the technical site measurements of part 17."""},
{
"status": "Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft: Jeder Eintrag zu DIN EN 16798 im Werteregister ist als ungeprüft gekennzeichnet, und weitere Grenzwerte stehen nur im Programm. Die meisten erfüllten Vergleiche enden daher als \"Ungeprüfte Grundlage\"; ein nicht erfüllter Nachweis bleibt nicht erfüllt. Wenige Zeilen können als erfüllt erscheinen, zum Beispiel die Außenluftzeile einer Zone bei manchen Auslegungswegen. Ein erfüllter Nachweis ist kein Nachweis der Normkonformität.",
"checks": """- Thermische Behaglichkeit (Teil 1): jahreszeitliche Auslegungstemperaturen, adaptive Grenzen frei schwingender Gebäude, PMV und PPD, Zugluft, lokale Unbehaglichkeit, Korrektur für persönliche Ventilatoren und eine Jahresreihe mit 8.760 Stundenwerten.
- Raumluft: Außenluft, Kohlendioxid, Feuchte, die Auslegungswege für Nichtwohnzonen, sehr schadstoffarme Projekte, Spülung und reduzierter Volumenstrom.
- Licht und Schall: eingegebene Beleuchtungsstärke und Schallpegel der Anlagen.
- Lüftungsanlagen (Teile 3 und 5-1): Auslegungsvolumenstrom, Filterung, Wärmerückgewinnung, Befeuchtung, Leistung, spezifische Ventilatorleistung und Jahresstrom der Ventilatoren; Luftleckage der Kanäle.
- Aufzeichnungen (Teil 7): Differenzdruckmessung der Hülle, Windgeschwindigkeit am Standort und eine Luftbilanz für eine Zone werden ausgewiesen.
- Inspektion (Teil 17): ein dokumentierter Bericht über die Inspektion, ihren Umfang und ihre Beobachtungen.

Viele Zeilen weisen erfasste Belege aus, ohne sie zu bewerten; manche brauchen Eingaben, die nur eine Inspektion oder Messung liefert.""",
"not": """- Die übrigen Kriterien des Innenraumklimas aus Teil 1 und dem nationalen Anhang.
- DIN EN 16798-3:2026-10; das Programm prüft die Ausgabe 2017.
- Das Monatsverfahren des Teils 5-2 (nur eine ausdrückliche slowenische Näherung), Infiltration und Kellerlüftung des Teils 7, Kühlanlagen der Teile 9, 13 und 15 sowie die technischen Messungen des Teils 17."""},
[CROSS, "📚️examples/🧪️tests/🚦️names/🐍️.py"])
P["din16798"][1]["examples"] = """- "Compliant office": no check fails; open rows name the unconfirmed value or the reason.
- "Non-compliant office": several checks of parts 1 and 3 fail.
- "Residential method 3": a dwelling designed with method 3; it promises neither result.

1. Open "Non-compliant office" and select a failing row in the checks window.
2. Change the value it names in Properties, or apply its remedy if it offers one, and watch the row."""
P["din16798"][2]["examples"] = """- "Konformes Büro": Kein Nachweis ist nicht erfüllt; offene Zeilen nennen den unbestätigten Wert oder den Grund.
- "Nicht konformes Büro": Mehrere Nachweise der Teile 1 und 3 sind nicht erfüllt.
- "Wohnen Methode 3": eine nach Methode 3 ausgelegte Wohnung; sie verspricht keines der beiden Ergebnisse.

1. "Nicht konformes Büro" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen.
2. Den genannten Wert in den Eigenschaften ändern oder die angebotene Abhilfe anwenden und die Zeile verfolgen."""

P["din18599"] = ("DIN V 18599 Energy performance of buildings", {
"status": "Nothing on this page is verified against the printed standard, and every DIN V 18599 entry in the value register is marked unverified (these entries are the program's own comparison values). The energy balance is a simplified monthly model; it does not replace an energy certificate. Some rows, among them the envelope limit H'T and the primary energy of a home, can read as passing although the coded limits are not entered as confirmed values and the reference building is simplified: do not read that as a proof. A failing check stays failed.",
"checks": """- Building, zones and climate: reference areas, volume and climate data.
- Statutory limits (GModG): primary energy against the reference building (§§20–21), transmission heat loss H'T of homes (Annex 1), mean U-values of non-residential buildings (Annex 3), reference envelope and reference systems, energy carriers (Annex 4).
- Balance: heating, cooling, domestic hot water, lighting, ventilation and automation; heating demand, lighting power, system efficiency, cooling and hot water are shown beside a reference or the program's own comparison value as information, without a verdict.
- Recorded evidence: thermal bridges, specific fan power, air treatment, daylight area, room index, photovoltaics, wind and cogeneration.""",
"not": """- The reference plant leaves out the solar hot water system and the electricity of the extract fan.
- The temperature correction factors behind H'T have not been compared with the printed standard.
- No complete generation and allocation method of part 9, no comparison of the usage profiles of part 10 with all published tables, no separate system indicators of part 3.
- DIN/TS 18599-1 and -2 of 2025 and Supplement 1 of 2026 are not implemented."""},
{
"status": "Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft, und jeder Eintrag zu DIN V 18599 im Werteregister ist als ungeprüft gekennzeichnet (diese Einträge sind eigene Vergleichswerte des Programms). Die Energiebilanz ist ein vereinfachtes Monatsmodell; sie ersetzt keinen Energieausweis. Manche Zeilen, darunter die Hüllengrenze H'T und die Primärenergie eines Wohnhauses, können als erfüllt erscheinen, obwohl die programmierten Grenzwerte nicht als bestätigte Werte eingetragen sind und das Referenzgebäude vereinfacht ist: Das ist kein Nachweis. Ein nicht erfüllter Nachweis bleibt nicht erfüllt.",
"checks": """- Gebäude, Zonen und Klima: Bezugsflächen, Volumen und Klimadaten.
- Gesetzliche Grenzen (GModG): Primärenergie gegen das Referenzgebäude (§§20–21), Transmissionswärmeverlust H'T von Wohngebäuden (Anlage 1), mittlere U-Werte von Nichtwohngebäuden (Anlage 3), Referenzhülle und Referenzanlagen, Energieträger (Anlage 4).
- Bilanz: Heizung, Kühlung, Trinkwarmwasser, Beleuchtung, Lüftung und Automation; Heizwärmebedarf, Beleuchtungsleistung, Anlagenwirkungsgrad, Kühlung und Warmwasser stehen als Information ohne Urteil neben einer Referenz oder einem eigenen Vergleichswert des Programms.
- Erfasste Belege: Wärmebrücken, spezifische Ventilatorleistung, Luftaufbereitung, Tageslichtfläche, Raumindex, Photovoltaik, Wind und Kraft-Wärme-Kopplung.""",
"not": """- Die Referenzanlage lässt die solare Warmwasserbereitung und den Strom des Abluftventilators weg.
- Die Temperatur-Korrekturfaktoren hinter H'T sind nicht mit der gedruckten Norm verglichen.
- Kein vollständiges Erzeugungs- und Anrechnungsverfahren des Teils 9, kein Abgleich der Nutzungsprofile des Teils 10 mit allen veröffentlichten Tabellen, keine eigenen Anlagenkennwerte des Teils 3.
- DIN/TS 18599-1 und -2 von 2025 und das Beiblatt 1 von 2026 sind nicht umgesetzt."""},
[CROSS, "🔮️oracles/⚖️compliance/🐍️.py"])
P["din18599"][1]["examples"] = """- "Compliant Detached House", "Compliant Two-Zone House" and "Demo": no check fails.
- "Non-Compliant Detached House": H'T and primary energy fail.
- "Cooled Office (non-compliant)": at least two checks fail.

1. Open "Demo" and raise the thermal bridge surcharge from 0.03 to 0.15 W/(m²·K).
2. The row for H'T changes to failing."""
P["din18599"][2]["examples"] = """- "Konformes freistehendes Wohnhaus", "Konformes Zwei-Zonen-Haus" und "Demo": Kein Nachweis ist nicht erfüllt.
- "Nicht konformes freistehendes Wohnhaus": H'T und Primärenergie sind nicht erfüllt.
- "Gekühltes Büro (nicht konform)": Mindestens zwei Nachweise sind nicht erfüllt.

1. "Demo" öffnen und den Wärmebrückenzuschlag von 0,03 auf 0,15 W/(m²·K) erhöhen.
2. Die Zeile zu H'T wird nicht erfüllt."""

P["iso16757"] = ("ISO 16757 Electronic product catalogues for building services", {
"status": "Nothing on this page is verified against the printed standard, and the value register has no entry for ISO 16757: a rule or limit in the program is only the program's reading. Rows that compare entries of the catalogue with each other can pass or fail; rows that would need a confirmed rule stay open as \"Unverified basis\". A pass says that the catalogue is consistent in this respect, not that it conforms to ISO 16757.",
"checks": """- Catalogue (part 1): header, identifiers, references, revision and status, dictionary reference, property definitions and units, required properties, parameter domains, product indexes, article numbers, descriptive objects and selection.
- Geometry (part 2): objects, primitives, shapes, solid volume, bounding boxes, clearances and installation space, parameters bound to properties.
- Dictionary (part 4): subjects, relations without cycles, inherited properties, controlled lists, data types and units.
- Exchange (part 5): Type 5 views, symbolic geometry, ports, part number script, exchange process.
- IFC: the editor exports the catalogue as an IFC4 type library, or one geometry object.""",
"not": """- ISO-03: no complete coverage of the data model and functions of part 1.
- ISO-05: no independent schema check and no round-trip comparison of external STEP and IFC geometry (part 2).
- ISO-07: not the full template and dictionary representation of part 4.
- ISO-09: not the published IFC catalogue view of part 5. The IFC4 downloads are therefore no evidence of conformance, and the report says so in a row that never passes."""},
{
"status": "Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft, und das Werteregister hat keinen Eintrag zu ISO 16757: Eine Regel oder Grenze im Programm ist nur die Lesart des Programms. Zeilen, die Einträge des Katalogs miteinander vergleichen, können erfüllt oder nicht erfüllt sein; Zeilen, die eine bestätigte Regel brauchten, bleiben als \"Ungeprüfte Grundlage\" offen. Erfüllt heißt, dass der Katalog in diesem Punkt stimmig ist, nicht dass er ISO 16757 entspricht.",
"checks": """- Katalog (Teil 1): Kopf, Kennungen, Verweise, Revision und Status, Wörterbuchverweis, Merkmalsdefinitionen und Einheiten, Pflichtmerkmale, Parameterbereiche, Produktindizes, Artikelnummern, beschreibende Objekte und Auswahl.
- Geometrie (Teil 2): Objekte, Grundkörper, Formen, Volumen, Hüllquader, Freiräume und Einbauraum, an Merkmale gebundene Parameter.
- Wörterbuch (Teil 4): Begriffe, zyklenfreie Beziehungen, geerbte Merkmale, Wertelisten, Datentypen und Einheiten.
- Austausch (Teil 5): Typ-5-Ansichten, symbolische Geometrie, Anschlüsse, Skript der Teilenummer, Austauschprozess.
- IFC: Der Editor exportiert den Katalog als IFC4-Typbibliothek oder ein Geometrieobjekt.""",
"not": """- ISO-03: keine vollständige Abdeckung von Datenmodell und Funktionen des Teils 1.
- ISO-05: keine unabhängige Schemaprüfung und kein Rundlaufvergleich externer STEP- und IFC-Geometrie (Teil 2).
- ISO-07: nicht die vollständige Vorlagen- und Wörterbuchdarstellung des Teils 4.
- ISO-09: nicht die veröffentlichte IFC-Katalogsicht des Teils 5. Die IFC4-Downloads belegen daher keine Konformität, und der Bericht sagt das in einer Zeile, die nie erfüllt ist."""},
[CROSS])
P["iso16757"][1]["examples"] = """- "Conforming catalogue": no check fails; rows without confirmed basis or evidence stay open.
- "IFC box": a small catalogue for the IFC export.
- "Broken catalogue": checks fail.

1. Open "Broken catalogue" and select a failing row in the checks window.
2. Correct the entry it names and watch the row."""
P["iso16757"][2]["examples"] = """- "Konformer Katalog": Kein Nachweis ist nicht erfüllt; Zeilen ohne bestätigte Grundlage oder Beleg bleiben offen.
- "IFC-Quader": ein kleiner Katalog für den IFC-Export.
- "Fehlerhafter Katalog": Nachweise sind nicht erfüllt.

1. "Fehlerhafter Katalog" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen.
2. Den genannten Eintrag berichtigen und die Zeile verfolgen."""

P["vdi3805"] = ("VDI 3805 Product data exchange in building services", {
"status": "No printed VDI 3805 sheet has been read and the value register has no entry for VDI 3805: every limit, code list and record rule in the program is only the program's own. Such a row stays open as \"Unverified basis\" with its value and limit, also when the entry lies outside it, because the sheet may allow it. A check fails when entries contradict each other, physics or a definition, or one of the published corrections. A pass says no more than that the entries are consistent in this respect.",
"checks": """- File and records (sheet 1): header, order and fields of records, unique ids, titles, accessories, components, geometry and connections, record count and references.
- Product sheets: mandatory attributes, coded values, ranges, curves, edition and publication status.
- Selected values: kvs and valve curve (sheet 2), output and temperatures of heat generators (3), pump data and Q-H curve (4), radiator output, exponent and size (6).
- Published corrections of single record types, among them sheets 4, 5, 18, 20, 21, 22, 23, 24, 27, 29 and 32.
- For many further sheets only the identity and scope of the edition are recorded.""",
"not": """- No complete record validation for any sheet group: the record definitions need the licensed sheets or authoritative product files.
- The record format of sheet 100 (systems) and several functions of sheet 29.
- No statement that a catalogue can be exchanged without errors."""},
{
"status": "Kein gedrucktes Blatt der VDI 3805 wurde gelesen, und das Werteregister hat keinen Eintrag zu VDI 3805: Jeder Grenzwert, jede Codeliste und jede Satzregel im Programm stammt nur aus dem Programm. Eine solche Zeile bleibt als \"Ungeprüfte Grundlage\" mit Wert und Grenze offen, auch wenn der Eintrag außerhalb liegt, denn das Blatt kann ihn zulassen. Nicht erfüllt ist ein Nachweis, wenn Einträge einander, der Physik, einer Definition oder einer veröffentlichten Berichtigung widersprechen. Erfüllt heißt nur, dass die Einträge in diesem Punkt stimmig sind.",
"checks": """- Datei und Sätze (Blatt 1): Kopf, Reihenfolge und Felder der Sätze, eindeutige Kennungen, Titel, Zubehör, Komponenten, Geometrie und Anschlüsse, Satzanzahl und Verweise.
- Produktblätter: Pflichtmerkmale, codierte Werte, Bereiche, Kennlinien, Ausgabe und Veröffentlichungsstand.
- Ausgewählte Werte: kvs und Ventilkennlinie (Blatt 2), Leistung und Temperaturen von Wärmeerzeugern (3), Pumpendaten und Q-H-Kennlinie (4), Leistung, Exponent und Maße von Heizkörpern (6).
- Veröffentlichte Berichtigungen einzelner Satzarten, unter anderem der Blätter 4, 5, 18, 20, 21, 22, 23, 24, 27, 29 und 32.
- Für viele weitere Blätter sind nur Kennung und Geltungsbereich der Ausgabe erfasst.""",
"not": """- Für keine Blattgruppe eine vollständige Satzprüfung: Die Satzbeschreibungen brauchen die lizenzierten Blätter oder maßgebende Produktdateien.
- Das Satzformat des Blatts 100 (Systeme) und mehrere Funktionen des Blatts 29.
- Keine Aussage, dass sich ein Katalog fehlerfrei austauschen lässt."""},
[CROSS, "🔮️oracles/🏷️example-names/🐍️.py"])
P["vdi3805"][1]["examples"] = """- One example per sheet for sheets 3 to 8, 16, 19, 22, 53 and 60, and "Demo"; their names say the sheet.
- The examples named "nonconforming", "incorrect record count" or "missing record header" contain the fault their name or text says; the row for it fails.

1. Open "Blatt 6 nonconforming" and select the failing row.
2. Correct the value it names, or apply its remedy, and watch the row."""
P["vdi3805"][2]["examples"] = """- Je ein Beispiel für die Blätter 3 bis 8, 16, 19, 22, 53 und 60 sowie "Demo"; die Namen nennen das Blatt.
- Die Beispiele mit "nicht konform", "falsche Datensatzanzahl" oder "ohne Satzkopf" enthalten den genannten Fehler; die Zeile dazu ist nicht erfüllt.

1. "Blatt 6 nicht konform" öffnen und die nicht erfüllte Zeile wählen.
2. Den genannten Wert berichtigen oder die Abhilfe anwenden und die Zeile verfolgen."""

for n, (title, en, de, oracles) in P.items():
    (HERE / f"{n}.md").write_text(page(n, title, en, de, oracles), encoding="utf8")
if "--place" in sys.argv:
    root = HERE.parents[7] / "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
    for n in sys.argv[sys.argv.index("--place") + 1:]:
        target, = (p for p in root.iterdir() if p.name.endswith(n))
        assert not (target / "README.md").exists(), n
        shutil.copy(HERE / f"{n}.md", target / "README.md")
        print("placed", n)
