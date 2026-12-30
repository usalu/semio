---
name: iso16757
kind: user
---

# ISO 16757 Electronic product catalogues for building services

Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility).

## English

### Status

Nothing on this page is verified against the printed standard. Some requirements of parts 2, 4 and 5 were read in published text of the standard; every other rule or limit is the program's own reading. The status of a row says which:

- **Pass:** only the ten kinds of row listed below, whose requirement was read in its clause.
- **Fail:** an entry is missing where one is needed, points to nothing, contradicts another entry or breaks one of those requirements.
- **Info:** the entries agree, but no requirement was read for them. This is no pass.
- **Unverified basis:** the row stays open, because an entry is missing, the evidence is missing or the content is outside the range of our model. The text names the field.

A pass says that the catalogue meets this one requirement, not that it conforms to ISO 16757. The report never claims conformance: the row on the IFC catalogue view always stays open.

Rows that can pass:

- Part 2: the overall space contains the product and its other spaces.
- Part 4: inherited properties of a class; a part link joins subjects of the same kind; a block link starts at a product or catalogue and ends at a block; the kind of a property agrees with the dictionary; a stored value fits the kind of its property; a controlled value stands in its list.
- Part 5: position and direction of a port; the symbolic shape lies in the XY plane; a Type 5 view has at most three elements.

### What is checked

- Catalogue (part 1): header, identifiers, references, revision and status, dictionary reference, property definitions and units, required properties, parameter domains, product indexes, article numbers, descriptive objects and selection.
- Geometry (part 2): objects, primitives, shapes, solid volume, bounding boxes, clearances and installation space, parameters bound to properties.
- Dictionary (part 4): subjects, relations without cycles, inherited properties, controlled lists, data types and units.
- Exchange (part 5): Type 5 views, symbolic geometry, ports, part number script, exchange process.
- Downloads: the catalogue as an IFC4 type library, or one geometry object as IFC4 or STEP.

Very large content is not computed: a shape with more than 10,000 nodes or 128 levels once its references are resolved, a dimension above 1,000 km, a script longer than 10,000 bytes, or script limits above 1,000,000 steps, 1,000 levels or 10 seconds. The row then stays open, and the drawing says what it leaves out. These limits belong to this application, not to the standard.

The full list, clause by clause in English and German, is [the clause register](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Not covered

- ISO-03: no complete coverage of the data model and functions of part 1.
- ISO-05: no independent schema check and no round-trip comparison of external STEP and IFC geometry (part 2).
- ISO-07: not the full template and dictionary representation of part 4.
- ISO-09: not the published IFC catalogue view of part 5. The IFC4 downloads are therefore no evidence of conformance, and the report says so in a row that never passes.

### Examples

- "Conforming catalogue": no check fails. A few rows pass, most are information, and some stay open, among them the IFC catalogue view.
- "IFC box": a small catalogue for the IFC export.
- "Broken catalogue": several checks fail.

1. Open "Broken catalogue" and select a failing row in the checks window.
2. Correct the entry it names and watch the row.

### Tests

The state of the tests changes with every run and is not written here. Run them:

- Rust: `repo run @semio-tech/norm-iso16757-rs:test`
- TypeScript: `repo run @semio-tech/norm-iso16757:test`
- Python oracle for the volumes of solids (independent of the program, no build, run in this folder): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`

## Deutsch

### Stand

Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft. Einige Anforderungen der Teile 2, 4 und 5 wurden in veröffentlichtem Text der Norm gelesen; jede andere Regel oder Grenze ist die eigene Lesart des Programms. Der Status einer Zeile sagt, was gilt:

- **Erfüllt:** nur die zehn unten genannten Arten von Zeilen, deren Anforderung in ihrem Abschnitt gelesen wurde.
- **Nicht erfüllt:** Ein nötiger Eintrag fehlt, verweist ins Leere, widerspricht einem anderen oder verletzt eine dieser Anforderungen.
- **Hinweis:** Die Einträge passen zusammen, aber dazu wurde keine Anforderung gelesen. Das ist kein "Erfüllt".
- **Ungeprüfte Grundlage:** Die Zeile bleibt offen, weil ein Eintrag oder ein Beleg fehlt oder der Inhalt außerhalb des Bereichs unseres Modells liegt. Der Text nennt das Feld.

Erfüllt heißt, dass der Katalog diese eine Anforderung einhält, nicht dass er ISO 16757 entspricht. Der Bericht behauptet nie Konformität: Die Zeile zur IFC-Katalogsicht bleibt immer offen.

Zeilen, die erfüllt sein können:

- Teil 2: Der Gesamtraum enthält das Produkt und seine übrigen Räume.
- Teil 4: geerbte Merkmale einer Klasse; eine Teil-Beziehung verbindet Begriffe derselben Art; eine Block-Beziehung beginnt bei einem Produkt oder Katalog und endet bei einem Block; die Art eines Merkmals stimmt mit dem Wörterbuch überein; ein gespeicherter Wert passt zur Art seines Merkmals; ein kontrollierter Wert steht in seiner Liste.
- Teil 5: Position und Richtung eines Anschlusses; die symbolische Form liegt in der XY-Ebene; eine Typ-5-Ansicht hat höchstens drei Elemente.

### Was geprüft wird

- Katalog (Teil 1): Kopf, Kennungen, Verweise, Revision und Status, Wörterbuchverweis, Merkmalsdefinitionen und Einheiten, Pflichtmerkmale, Parameterbereiche, Produktindizes, Artikelnummern, beschreibende Objekte und Auswahl.
- Geometrie (Teil 2): Objekte, Grundkörper, Formen, Volumen, Hüllquader, Freiräume und Einbauraum, an Merkmale gebundene Parameter.
- Wörterbuch (Teil 4): Begriffe, zyklenfreie Beziehungen, geerbte Merkmale, Wertelisten, Datentypen und Einheiten.
- Austausch (Teil 5): Typ-5-Ansichten, symbolische Geometrie, Anschlüsse, Skript der Teilenummer, Austauschprozess.
- Downloads: der Katalog als IFC4-Typbibliothek oder ein Geometrieobjekt als IFC4 oder STEP.

Sehr große Inhalte werden nicht berechnet: eine Form mit mehr als 10.000 Knoten oder 128 Ebenen nach Auflösen ihrer Verweise, ein Maß über 1.000 km ein Skript über 10.000 Byte oder Skriptgrenzen über 1.000.000 Schritten, 1.000 Ebenen oder 10 Sekunden. Die Zeile bleibt dann offen, und die Zeichnung sagt, was sie weglässt. Diese Grenzen gehören zu dieser Anwendung, nicht zur Norm.

Die vollständige Liste, Bestimmung für Bestimmung auf Deutsch und Englisch, steht im [Bestimmungsverzeichnis](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Nicht abgedeckt

- ISO-03: keine vollständige Abdeckung von Datenmodell und Funktionen des Teils 1.
- ISO-05: keine unabhängige Schemaprüfung und kein Rundlaufvergleich externer STEP- und IFC-Geometrie (Teil 2).
- ISO-07: nicht die vollständige Vorlagen- und Wörterbuchdarstellung des Teils 4.
- ISO-09: nicht die veröffentlichte IFC-Katalogsicht des Teils 5. Die IFC4-Downloads belegen daher keine Konformität, und der Bericht sagt das in einer Zeile, die nie erfüllt ist.

### Beispiele

- "Konformer Katalog": Keine Zeile ist nicht erfüllt. Wenige sind erfüllt, die meisten sind Hinweise, einige bleiben offen, darunter die zur IFC-Katalogsicht.
- "IFC-Quader": ein kleiner Katalog für den IFC-Export.
- "Fehlerhafter Katalog": Mehrere Zeilen sind nicht erfüllt.

1. "Fehlerhafter Katalog" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen.
2. Den genannten Eintrag berichtigen und die Zeile verfolgen.

### Tests

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier. So laufen sie:

- Rust: `repo run @semio-tech/norm-iso16757-rs:test`
- TypeScript: `repo run @semio-tech/norm-iso16757:test`
- Python-Orakel für die Volumen von Körpern (vom Programm unabhängig, ohne Bauen, in diesem Ordner starten): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
