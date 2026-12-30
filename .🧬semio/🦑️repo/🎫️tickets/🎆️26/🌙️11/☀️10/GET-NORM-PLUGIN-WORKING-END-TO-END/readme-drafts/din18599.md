---
name: din18599
kind: user
---

# DIN V 18599 Energy performance of buildings

Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility).

## English

### Status

Nothing on this page is verified against the printed standard, and every DIN V 18599 entry in the value register is marked unverified (the statutory limits, the temperature correction factors and the program's own comparison values). The energy balance is a simplified monthly model; it does not replace an energy certificate. The rows for H'T and for the mean U-values therefore stay open when the limit is met, and fail when it is exceeded, unless an uncertain temperature correction factor could turn the result. The primary energy row always stays open because the reference plant is incomplete.

### What is checked

- Building, zones and climate: reference areas, volume and climate data.
- Statutory limits (GModG): primary energy against the reference building (§§20–21), transmission heat loss H'T of homes (Annex 1), mean U-values of non-residential buildings (Annex 3), reference envelope and reference systems, energy carriers (Annex 4).
- Balance: heating, cooling, domestic hot water, lighting, ventilation and automation; heating demand, lighting power, system efficiency, cooling and hot water are shown beside a reference or the program's own comparison value as information, without a verdict.
- Recorded evidence: thermal bridges, specific fan power, air treatment, daylight area, room index, photovoltaics, wind and cogeneration.

The full list, clause by clause in English and German, is [the clause register](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Not covered

- Requirements for work on existing buildings: with the construction state "Existing building", a value above a limit for new buildings leaves the row open instead of failing, and the primary energy is compared with the factor you enter.
- The reference plant leaves out the solar hot water system and the electricity of the extract fan.
- The temperature correction factors behind H'T have not been compared with the printed standard.
- No complete generation and allocation method of part 9, no comparison of the usage profiles of part 10 with all published tables, no separate system indicators of part 3.
- DIN/TS 18599-1 and -2 of 2025 and Supplement 1 of 2026 are not implemented.

### Examples

- "Compliant Detached House", "Compliant Two-Zone House" and "Demo": no check fails, but rows stay open, so none of them is reported as compliant.
- "Non-Compliant Detached House": H'T fails.
- "Cooled Office (non-compliant)": the mean U-values of the opaque and of the transparent components (Annex 3) fail.

1. Open "Demo" and raise the thermal bridge surcharge from 0.03 to 0.15 W/(m²·K).
2. The row for H'T changes from unverified to failing: 0.359 W/(m²·K) against a limit of 0.342 W/(m²·K).

### Tests

The state of the tests changes with every run and is not written here. Run them:

- Rust: `repo run @semio-tech/norm-din18599-rs:test`
- TypeScript: `repo run @semio-tech/norm-din18599:test`
- Python oracle (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
- Python oracle (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py"`

## Deutsch

### Stand

Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft, und jeder Eintrag zu DIN V 18599 im Werteregister ist als ungeprüft gekennzeichnet (die gesetzlichen Grenzwerte, die Temperatur-Korrekturfaktoren und die eigenen Vergleichswerte des Programms). Die Energiebilanz ist ein vereinfachtes Monatsmodell; sie ersetzt keinen Energieausweis. Die Zeilen zu H'T und zu den mittleren U-Werten bleiben deshalb offen, wenn der Grenzwert eingehalten ist, und sind nicht erfüllt, wenn er überschritten ist, es sei denn, ein unsicherer Temperatur-Korrekturfaktor könnte das Ergebnis umkehren. Die Zeile zur Primärenergie bleibt immer offen, weil die Referenzanlage unvollständig ist.

### Was geprüft wird

- Gebäude, Zonen und Klima: Bezugsflächen, Volumen und Klimadaten.
- Gesetzliche Grenzen (GModG): Primärenergie gegen das Referenzgebäude (§§20–21), Transmissionswärmeverlust H'T von Wohngebäuden (Anlage 1), mittlere U-Werte von Nichtwohngebäuden (Anlage 3), Referenzhülle und Referenzanlagen, Energieträger (Anlage 4).
- Bilanz: Heizung, Kühlung, Trinkwarmwasser, Beleuchtung, Lüftung und Automation; Heizwärmebedarf, Beleuchtungsleistung, Anlagenwirkungsgrad, Kühlung und Warmwasser stehen als Information ohne Urteil neben einer Referenz oder einem eigenen Vergleichswert des Programms.
- Erfasste Belege: Wärmebrücken, spezifische Ventilatorleistung, Luftaufbereitung, Tageslichtfläche, Raumindex, Photovoltaik, Wind und Kraft-Wärme-Kopplung.

Die vollständige Liste, Bestimmung für Bestimmung auf Deutsch und Englisch, steht im [Bestimmungsverzeichnis](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Nicht abgedeckt

- Anforderungen an Arbeiten im Bestand: Beim Bauzustand "Bestandsgebäude" bleibt eine Zeile offen, statt nicht erfüllt zu sein, wenn ein Wert einen Grenzwert für Neubauten überschreitet, und die Primärenergie wird mit dem eingetragenen Faktor verglichen.
- Die Referenzanlage lässt die solare Warmwasserbereitung und den Strom des Abluftventilators weg.
- Die Temperatur-Korrekturfaktoren hinter H'T sind nicht mit der gedruckten Norm verglichen.
- Kein vollständiges Erzeugungs- und Anrechnungsverfahren des Teils 9, kein Abgleich der Nutzungsprofile des Teils 10 mit allen veröffentlichten Tabellen, keine eigenen Anlagenkennwerte des Teils 3.
- DIN/TS 18599-1 und -2 von 2025 und das Beiblatt 1 von 2026 sind nicht umgesetzt.

### Beispiele

- "Konformes freistehendes Wohnhaus", "Konformes Zwei-Zonen-Haus" und "Demo": Kein Nachweis ist nicht erfüllt, aber einzelne Zeilen bleiben offen; deshalb gilt keines der Beispiele insgesamt als erfüllt.
- "Nicht konformes freistehendes Wohnhaus": H'T ist nicht erfüllt.
- "Gekühltes Büro (nicht konform)": Die mittleren U-Werte der opaken und der transparenten Bauteile (Anlage 3) sind nicht erfüllt.

1. "Demo" öffnen und den Wärmebrückenzuschlag von 0,03 auf 0,15 W/(m²·K) erhöhen.
2. Die Zeile zu H'T wechselt von ungeprüft zu nicht erfüllt: 0,359 W/(m²·K) bei einem Grenzwert von 0,342 W/(m²·K).

### Tests

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier. So laufen sie:

- Rust: `repo run @semio-tech/norm-din18599-rs:test`
- TypeScript: `repo run @semio-tech/norm-din18599:test`
- Python-Orakel (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
- Python-Orakel (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance/🐍️.py"`
