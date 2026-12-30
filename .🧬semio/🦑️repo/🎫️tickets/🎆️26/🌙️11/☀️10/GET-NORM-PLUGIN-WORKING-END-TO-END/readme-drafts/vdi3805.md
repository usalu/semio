---
name: vdi3805
kind: user
---

# VDI 3805 Product data exchange in building services

Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility).

## English

### Status

No printed VDI 3805 sheet has been read and the value register holds no verified value for VDI 3805: every limit, code list and record rule in the program is only the program's own. Such a row stays open as "Unverified basis" with its value and limit, also when the entry lies outside it, because the sheet may allow it. A check fails when entries contradict each other, physics or a definition, or one of the published corrections, when a reference leads nowhere, and when a product belongs to a sheet that is not published or, in strict mode, only historical. The order of file date and correction date is only information. A pass says no more than that the entries are consistent in this respect.

### What is checked

- File and records (sheet 1): header, order and fields of records, unique ids, titles, accessories, components, geometry and connections, record count and references.
- Product sheets: mandatory attributes, coded values, ranges, curves, edition and publication status.
- Selected values: kvs and valve curve (sheet 2), output and temperatures of heat generators (3), pump data and Q-H curve (4), radiator output, exponent and size (6).
- Published corrections of single record types, of sheets 2, 4, 5, 18, 20, 21, 22, 23, 24, 26, 27, 29 and 32.
- For many further sheets only the identity and scope of the edition are recorded.

The full list, clause by clause in English and German, is [the clause register](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Not covered

- No complete record validation for any sheet group: the record definitions need the licensed sheets or authoritative product files.
- The record format of sheet 100 (systems) and several functions of sheet 29.
- No statement that a catalogue can be exchanged without errors.
- Very large files: beyond 2,000 products, 20,000 records or 50,000 curve points, among other bounds of this program, no check runs and one open row names the field. The scene draws the first 500 products and says so.

### Examples

- One example without a failing row for each of sheets 3 to 8, 16, 19, 22, 53 and 60, and "Demo" (valve, sheet 2).
- One example with exactly one failing row for each of these sheets except 22: the output of the radiator (6), the return temperature of the heat generator (3), the efficiency of the pump (4), otherwise the record count. In the examples named "missing record header" too, the record count fails; the missing record stays open.
- "Nonconforming Valve Dataset" has four failing rows: record count, geometry reference, valve authority and a historical sheet.

1. Open "Blatt 6 nonconforming" and select the failing row.
2. Correct the value it names, or apply its remedy, and watch the row.

### Tests

The state of the tests changes with every run and is not written here. Run them:

- Rust: `repo run @semio-tech/norm-vdi3805-rs:test`
- TypeScript: `repo run @semio-tech/norm-vdi3805:test`
- Python oracle (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
- Python oracle (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🏷️example-names/🐍️.py"`

## Deutsch

### Stand

Kein gedrucktes Blatt der VDI 3805 wurde gelesen, und das Werteregister enthält keinen geprüften Wert zu VDI 3805: Jeder Grenzwert, jede Codeliste und jede Satzregel im Programm stammt nur aus dem Programm. Eine solche Zeile bleibt als "Ungeprüfte Grundlage" mit Wert und Grenze offen, auch wenn der Eintrag außerhalb liegt, denn das Blatt kann ihn zulassen. Nicht erfüllt ist ein Nachweis, wenn Einträge einander, der Physik, einer Definition oder einer veröffentlichten Berichtigung widersprechen, wenn ein Verweis ins Leere führt und wenn ein Produkt zu einem Blatt gehört, das nicht veröffentlicht oder, im strengen Modus, nur historisch ist. Die Reihenfolge von Dateidatum und Berichtigungsstand ist nur eine Information. Erfüllt heißt nur, dass die Einträge in diesem Punkt stimmig sind.

### Was geprüft wird

- Datei und Sätze (Blatt 1): Kopf, Reihenfolge und Felder der Sätze, eindeutige Kennungen, Titel, Zubehör, Komponenten, Geometrie und Anschlüsse, Satzanzahl und Verweise.
- Produktblätter: Pflichtmerkmale, codierte Werte, Bereiche, Kennlinien, Ausgabe und Veröffentlichungsstand.
- Ausgewählte Werte: kvs und Ventilkennlinie (Blatt 2), Leistung und Temperaturen von Wärmeerzeugern (3), Pumpendaten und Q-H-Kennlinie (4), Leistung, Exponent und Maße von Heizkörpern (6).
- Veröffentlichte Berichtigungen einzelner Satzarten, und zwar der Blätter 2, 4, 5, 18, 20, 21, 22, 23, 24, 26, 27, 29 und 32.
- Für viele weitere Blätter sind nur Kennung und Geltungsbereich der Ausgabe erfasst.

Die vollständige Liste, Bestimmung für Bestimmung auf Deutsch und Englisch, steht im [Bestimmungsverzeichnis](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Nicht abgedeckt

- Für keine Blattgruppe eine vollständige Satzprüfung: Die Satzbeschreibungen brauchen die lizenzierten Blätter oder maßgebende Produktdateien.
- Das Satzformat des Blatts 100 (Systeme) und mehrere Funktionen des Blatts 29.
- Keine Aussage, dass sich ein Katalog fehlerfrei austauschen lässt.
- Sehr große Dateien: Über 2.000 Produkten, 20.000 Datensätzen oder 50.000 Kennlinienpunkten, neben weiteren Grenzen dieses Programms, läuft kein Nachweis, und eine offene Zeile nennt das Feld. Die Szene zeichnet die ersten 500 Produkte und sagt es.

### Beispiele

- Je ein Beispiel ohne nicht erfüllte Zeile für die Blätter 3 bis 8, 16, 19, 22, 53 und 60 sowie "Demo" (Ventil, Blatt 2).
- Je ein Beispiel mit genau einer nicht erfüllten Zeile für diese Blätter außer 22: die Leistung des Heizkörpers (6), die Rücklauftemperatur des Wärmeerzeugers (3), der Wirkungsgrad der Pumpe (4), sonst die Satzanzahl. Auch in den Beispielen "ohne Satzkopf" ist die Satzanzahl nicht erfüllt; der fehlende Satz bleibt offen.
- "Nicht-konformer Ventildatensatz" hat vier nicht erfüllte Zeilen: Satzanzahl, Geometrieverweis, Ventilautorität und ein historisches Blatt.

1. "Blatt 6 nicht konform" öffnen und die nicht erfüllte Zeile wählen.
2. Den genannten Wert berichtigen oder die Abhilfe anwenden und die Zeile verfolgen.

### Tests

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier. So laufen sie:

- Rust: `repo run @semio-tech/norm-vdi3805-rs:test`
- TypeScript: `repo run @semio-tech/norm-vdi3805:test`
- Python-Orakel (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
- Python-Orakel (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🏷️example-names/🐍️.py"`
