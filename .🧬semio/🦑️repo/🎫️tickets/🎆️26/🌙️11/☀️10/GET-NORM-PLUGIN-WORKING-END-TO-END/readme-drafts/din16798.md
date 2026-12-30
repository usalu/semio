---
name: din16798
kind: user
---

# DIN EN 16798 Indoor environment and ventilation

Shared guide: [norm](../../README.md) (windows, selection, handles, shortcuts, utilisation colours, unverified basis, accessibility).

## English

### Status

No value has been confirmed in the text that DIN Media sells. Some limits of the German annex were read only in an excerpt republished by a reseller. A met comparison ends as "Unverified basis" when it cites a register entry marked unverified, and it can pass otherwise; a missed limit fails. A pass is not a proof of compliance.

### What is checked

- Thermal comfort (part 1): seasonal design temperatures, adaptive limits for free-running buildings, PMV and PPD, draught, local discomfort, personal fan correction and an annual series of 8,760 hourly values.
- Indoor air: outdoor air, carbon dioxide, humidity, the design routes for non-residential zones, very-low-pollution projects, purge and reduced airflow.
- Lighting and noise: entered illuminance and equipment sound levels.
- Ventilation systems (parts 3 and 5-1): design flow, filtration, heat recovery, humidification, capacity, specific fan power and annual fan electricity; duct leakage and night setback.
- Records (part 7): envelope pressure test, site wind speed and a single-zone airflow balance are reported.
- Inspection (part 17): a documented record of the inspection, its scope and its observations.

Many rows report recorded evidence without judging it; some need inputs that only an inspection or a measurement gives.

The full list, clause by clause in English and German, is [the clause register](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Not covered

- Remaining indoor environment criteria of part 1 and the national annex.
- DIN EN 16798-3:2026-10; the program checks the edition of 2017.
- The monthly method of part 5-2 (only an explicit Slovenian simplified estimate), infiltration and cellar ventilation of part 7, cooling systems of parts 9, 13 and 15, and the technical site measurements of part 17.

### Examples

- "Compliant office": no check fails; open rows name the unconfirmed value or the reason.
- "Non-compliant office": several checks of parts 1 and 3 fail.
- "Residential method 3": a dwelling designed with method 3; it promises neither result.

1. Open "Non-compliant office" and select a failing row in the checks window.
2. Change the value it names in Properties, or apply its remedy if it offers one, and watch the row.

### Tests

The state of the tests changes with every run and is not written here. Run them:

- Rust: `repo run @semio-tech/norm-din16798-rs:test`
- TypeScript: `repo run @semio-tech/norm-din16798:test`
- Python oracle (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
- Python oracle (independent of the program, no build): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🚦️names/🐍️.py"`

## Deutsch

### Stand

Kein Wert ist an dem Text bestätigt, den DIN Media verkauft. Einige Grenzwerte des deutschen Anhangs wurden nur in einem Auszug gelesen, den ein Wiederverkäufer veröffentlicht hat. Ein erfüllter Vergleich endet als "Ungeprüfte Grundlage", wenn er einen als ungeprüft gekennzeichneten Registereintrag anführt, und kann sonst bestanden sein; ein nicht eingehaltener Grenzwert ist nicht erfüllt. Ein bestandener Nachweis belegt keine Normkonformität.

### Was geprüft wird

- Thermische Behaglichkeit (Teil 1): jahreszeitliche Auslegungstemperaturen, adaptive Grenzen frei schwingender Gebäude, PMV und PPD, Zugluft, lokale Unbehaglichkeit, Korrektur für persönliche Ventilatoren und eine Jahresreihe mit 8.760 Stundenwerten.
- Raumluft: Außenluft, Kohlendioxid, Feuchte, die Auslegungswege für Nichtwohnzonen, sehr schadstoffarme Projekte, Spülung und reduzierter Volumenstrom.
- Licht und Schall: eingegebene Beleuchtungsstärke und Schallpegel der Anlagen.
- Lüftungsanlagen (Teile 3 und 5-1): Auslegungsvolumenstrom, Filterung, Wärmerückgewinnung, Befeuchtung, Leistung, spezifische Ventilatorleistung und Jahresstrom der Ventilatoren; Luftleckage der Kanäle und Nachtabsenkung.
- Aufzeichnungen (Teil 7): Differenzdruckmessung der Hülle, Windgeschwindigkeit am Standort und eine Luftbilanz für eine Zone werden ausgewiesen.
- Inspektion (Teil 17): ein dokumentierter Bericht über die Inspektion, ihren Umfang und ihre Beobachtungen.

Viele Zeilen weisen erfasste Belege aus, ohne sie zu bewerten; manche brauchen Eingaben, die nur eine Inspektion oder Messung liefert.

Die vollständige Liste, Bestimmung für Bestimmung auf Deutsch und Englisch, steht im [Bestimmungsverzeichnis](🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json).

### Nicht abgedeckt

- Die übrigen Kriterien des Innenraumklimas aus Teil 1 und dem nationalen Anhang.
- DIN EN 16798-3:2026-10; das Programm prüft die Ausgabe 2017.
- Das Monatsverfahren des Teils 5-2 (nur eine ausdrückliche slowenische Näherung), Infiltration und Kellerlüftung des Teils 7, Kühlanlagen der Teile 9, 13 und 15 sowie die technischen Messungen des Teils 17.

### Beispiele

- "Konformes Büro": Kein Nachweis ist nicht erfüllt; offene Zeilen nennen den unbestätigten Wert oder den Grund.
- "Nicht konformes Büro": Mehrere Nachweise der Teile 1 und 3 sind nicht erfüllt.
- "Wohnen Methode 3": eine nach Methode 3 ausgelegte Wohnung; sie verspricht keines der beiden Ergebnisse.

1. "Nicht konformes Büro" öffnen und im Nachweisfenster eine nicht erfüllte Zeile wählen.
2. Den genannten Wert in den Eigenschaften ändern oder die angebotene Abhilfe anwenden und die Zeile verfolgen.

### Tests

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier. So laufen sie:

- Rust: `repo run @semio-tech/norm-din16798-rs:test`
- TypeScript: `repo run @semio-tech/norm-din16798:test`
- Python-Orakel (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🌐️cross-checks/🐍️.py"`
- Python-Orakel (vom Programm unabhängig, ohne Bauen): `uv run python -I "🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🚦️names/🐍️.py"`
