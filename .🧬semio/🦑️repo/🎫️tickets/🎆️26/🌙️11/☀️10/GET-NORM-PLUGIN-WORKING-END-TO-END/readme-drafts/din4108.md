---
name: din4108
kind: user
---

# DIN 4108 Thermal insulation

Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility).

## English

### Status

Nothing on this page is verified against the printed standard: every DIN 4108 value is unconfirmed, whether it stands in the value register or only in the program. A met comparison with such a value ends as "Unverified basis"; a comparison that is not met fails. Exception: the U-value, the U-value with thermal bridges and the heat loss of a zone are compared with values derived from Table 3; these rows stay "Unverified basis" even when the value is exceeded. Only design cases that need no unconfirmed number can pass: the airtightness tests after GModG §26, comparisons with a limit entered for the product, and recorded findings, for example of an installation inspection. No row on the minimum thermal resistance, surface temperature, summer heat, moisture balance or U-value can pass at present. A pass, or a report without failures, is not a proof of compliance.

### What is checked

- Envelope elements: minimum thermal resistance (DIN 4108-2:2013-02 Table 3), minimum surface temperature factor (§6.2), U-value of inhomogeneous constructions or constructions with ΔU corrections (DIN EN ISO 6946), entered thermal conductivity against the design value of known materials (DIN 4108-4) and application type of insulation for its position (DIN 4108-10). The areal mass only selects the column of Table 3 and is not a requirement of its own. The property classes after DIN 4108-10 stay open.
- Table 3 is compared with the thermal resistance of the layers alone, without the surface resistances. This reading is on the safe side and still has to be confirmed in print.
- Zones: summer heat protection by the solar gain index (DIN 4108-2 §8.3) for the supported cases, and the heat loss of the opaque elements against the loss at the resistances of Table 3. No clause that demands the second comparison is known.
- Moisture (DIN 4108-3): the condensation and drying balance with fixed boundary conditions for walls and roofs against outside air, and design cases for walls, floor slabs, roofs, attic ceilings and driving rain.
- Airtightness (DIN 4108-7, DIN 4108-11, GModG §26): the entered n50 value fails above its limit (1.5 with, 3.0 without mechanical ventilation) and otherwise stays open until a pressure test is recorded; design cases cover building, zone and sample pressure tests, airtightness concept, installation inspections and adhesive evidence.
- Mould (DIN/TS 4108-8): duration of high surface humidity and steady room humidity.
- Thermal bridges (Beiblatt 2): calculated surcharge against the flat rate of the category, and selected detail cases. A design case compares the coldest point of a junction with the 2013 limits (DIN 4108-2).

Most of the moisture, roof, airtightness and thermal bridge rows are design cases: they are checked only when the case and its evidence are entered in the model.

The full list, clause by clause in English and German, is [the clause register](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Not covered

- DIN 4108-2:2026-05 changed requirements and methods; its tables are not implemented. The program records for which rooms sections 5, 6 and 8 apply.
- No complete automatic assessment of roofs: the layers are not classified from the model.
- No complete assessment of DIN 4108-7:2026-04 and DIN 4108-11:2026-08, and no complete mould assessment after DIN/TS 4108-8.
- The corrigendum to Beiblatt 2 (2025-02) is covered only by the linked detail cases.
- Opaque doors have no limit in the program; their rows stay open.
- Elements with very many segment combinations are outside the range of the program: above 32 sections the moisture balance stays open, above 4096 combinations the resistance and U-value rows do. These are limits of the program, not of the standard.

### Examples

- "Compliant ETICS dwelling": no check fails; checks with unconfirmed values stay open, so the report does not claim compliance.
- "Failing thin insulation": the north wall is too weakly insulated; its thermal resistance after Table 3 and its surface temperature factor fail, among other rows.

1. Open "Failing thin insulation" and select a failing row in the checks window.
2. Make the insulation layer of the wall thicker in Properties and watch the rows of this wall change.

### Tests

The state of the tests changes with every run and is not written here. Run them:

- Rust: `repo run @semio-tech/norm-din4108-rs:test`
- TypeScript: `repo run @semio-tech/norm-din4108:test`
- Python cross-check of the stored test values (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`

## Deutsch

### Stand

Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft: Jeder Wert zu DIN 4108 ist unbestätigt, ob er im Werteregister oder nur im Programm steht. Ein erfüllter Vergleich mit einem solchen Wert endet als "Ungeprüfte Grundlage"; ein nicht eingehaltener Vergleich ist nicht erfüllt. Ausnahme: Der U-Wert, der U-Wert mit Wärmebrücken und der Wärmeverlust einer Zone werden mit Werten verglichen, die aus Tabelle 3 abgeleitet sind; diese Zeilen bleiben auch bei Überschreitung "Ungeprüfte Grundlage". Erfüllt sein können nur Nachweisfälle, die keine unbestätigte Zahl brauchen: die Luftdichtheitsmessungen nach GModG §26, Vergleiche mit einem für das Produkt eingegebenen Grenzwert und erfasste Befunde, zum Beispiel einer Prüfung des Einbaus. Keine Zeile zu Mindestwärmedurchlasswiderstand, Oberflächentemperatur, sommerlichem Wärmeschutz, Feuchtebilanz oder U-Wert kann derzeit erfüllt sein. Ein erfüllter Nachweis oder ein Bericht ohne Fehler ist kein Nachweis der Normkonformität.

### Was geprüft wird

- Hüllbauteile: Mindestwärmedurchlasswiderstand (DIN 4108-2:2013-02 Tabelle 3), Mindesttemperaturfaktor der Oberfläche (§6.2), U-Wert inhomogener Aufbauten oder von Aufbauten mit ΔU-Korrekturen (DIN EN ISO 6946), eingegebene Wärmeleitfähigkeit gegenüber dem Bemessungswert bekannter Baustoffe (DIN 4108-4) und Anwendungstyp von Dämmstoffen für ihre Lage (DIN 4108-10). Die flächenbezogene Masse wählt nur die Spalte der Tabelle 3 und ist keine eigene Anforderung. Die Eigenschaftsklassen nach DIN 4108-10 bleiben offen.
- Mit Tabelle 3 wird der Wärmedurchlasswiderstand der Schichten allein verglichen, ohne die Wärmeübergangswiderstände. Diese Lesart liegt auf der sicheren Seite und ist noch am Druck zu bestätigen.
- Zonen: sommerlicher Wärmeschutz über den Sonneneintragskennwert (DIN 4108-2 §8.3) für die unterstützten Fälle und der Wärmeverlust der opaken Bauteile gegenüber dem Verlust bei den Widerständen der Tabelle 3. Für den zweiten Vergleich ist keine Bestimmung bekannt, die ihn fordert.
- Feuchte (DIN 4108-3): Tauwasser- und Verdunstungsbilanz mit festen Randbedingungen für Wände und Dächer gegen Außenluft sowie Nachweisfälle für Wände, Bodenplatten, Dächer, Geschossdecken zum Dachraum und Schlagregen.
- Luftdichtheit (DIN 4108-7, DIN 4108-11, GModG §26): Der eingegebene n50-Wert ist oberhalb des Grenzwerts (1,5 mit, 3,0 ohne raumlufttechnische Anlage) nicht erfüllt und bleibt sonst offen, bis eine Differenzdruckmessung erfasst ist; Nachweisfälle gibt es für Messungen an Gebäude, Zone und Stichprobe, Luftdichtheitskonzept, Einbauprüfungen und Klebstoffnachweise.
- Schimmel (DIN/TS 4108-8): Dauer hoher Oberflächenfeuchte und stationäre Raumluftfeuchte.
- Wärmebrücken (Beiblatt 2): berechneter Zuschlag gegenüber dem Pauschalwert der Kategorie und ausgewählte Detailfälle. Ein Nachweisfall vergleicht den ungünstigsten Punkt eines Anschlusses mit den Grenzwerten von 2013 (DIN 4108-2).

Die meisten Zeilen zu Feuchte, Dach, Luftdichtheit und Wärmebrücken sind Nachweisfälle: Sie werden nur geprüft, wenn der Fall und seine Belege im Modell eingetragen sind.

Die vollständige Liste, Bestimmung für Bestimmung auf Deutsch und Englisch, steht im [Bestimmungsverzeichnis](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Nicht abgedeckt

- DIN 4108-2:2026-05 ändert Anforderungen und Verfahren; ihre Tabellen sind nicht umgesetzt. Das Programm erfasst, für welche Räume die Abschnitte 5, 6 und 8 gelten.
- Keine vollständige automatische Beurteilung von Dächern: Die Schichten werden nicht aus dem Modell eingeordnet.
- Keine vollständige Beurteilung nach DIN 4108-7:2026-04 und DIN 4108-11:2026-08 und keine vollständige Schimmelbeurteilung nach DIN/TS 4108-8.
- Die Berichtigung zum Beiblatt 2 (2025-02) ist nur in den verknüpften Detailfällen abgedeckt.
- Für opake Türen enthält das Programm keinen Grenzwert; ihre Zeilen bleiben offen.
- Bauteile mit sehr vielen Abschnittskombinationen liegen außerhalb des Bereichs des Programms: Über 32 Schnitten bleibt die Feuchtebilanz offen, über 4096 Kombinationen bleiben es die Zeilen zu Widerstand und U-Wert. Das sind Grenzen des Programms, nicht der Norm.

### Beispiele

- "Regelgerechtes WDVS-Wohnhaus": Kein Nachweis ist nicht erfüllt; Nachweise mit unbestätigten Werten bleiben offen, der Bericht behauptet daher keine Konformität.
- "Versagende Dämmung": Die Nordwand ist zu schwach gedämmt; unter anderem sind ihr Wärmedurchlasswiderstand nach Tabelle 3 und ihr Temperaturfaktor nicht erfüllt.

1. "Versagende Dämmung" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen.
2. Die Dämmschicht der Wand in den Eigenschaften dicker machen und die Zeilen dieser Wand verfolgen.

### Tests

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier. So laufen sie:

- Rust: `repo run @semio-tech/norm-din4108-rs:test`
- TypeScript: `repo run @semio-tech/norm-din4108:test`
- Python-Gegenrechnung der gespeicherten Prüfwerte (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
