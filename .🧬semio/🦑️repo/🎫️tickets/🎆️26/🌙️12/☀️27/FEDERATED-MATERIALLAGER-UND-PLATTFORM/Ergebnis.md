# Entwerfen mit Bestand

Stand 27.12.2026. Die [Plattform](http://127.0.0.1:4380/) bündelt die Lager [Berlin](http://127.0.0.1:4381/), [Hamburg](http://127.0.0.1:4382/) und [Leipzig](http://127.0.0.1:4383/). Die Zugangsschlüssel der Lager liegen unter `~/.mit-bestand/studio` in L0.key bis L2.key und wechseln bei jedem Start. Start, getrennter Betrieb und Tests beschreibt die [Betriebsanleitung](../../../../../../../♻️mit-bestand/betrieb/README.md).

## Demo

36 Positionen in drei Lagern, je drei Dokumente pro Position (Prüfbericht als PDF, Aufmaß als DXF, Punktwolke mit Kameraposition). Drei Entwerfende mit je zwei geprüften Vorentwürfen. Alle Bauteildaten sind fiktiv.

| Entwurf | Primärenergie kWh/(m²a) | Graue Emissionen t CO₂e | Neubauteile t CO₂e | αcr |
| --- | --- | --- | --- | --- |
| Werkhof | 262 | 0,41 | 5,02 | 18,2 |
| Markthalle | 245 | 0,78 | 9,35 | 6,8 |
| Lernhaus | 245 | 0,48 | 5,80 | 12,5 |
| Leseraum | 248 | 0,73 | 8,71 | 8,7 |
| Pavillon | 225 | 0,44 | 5,41 | 11,8 |
| Werkstatt | 225 | 0,66 | 7,92 | 8,2 |

Bei Markthalle, Leseraum und Werkstatt liegt αcr unter 10. Die Oberfläche weist dort auf Theorie II. Ordnung hin.

## Rechenansatz

- Biegung mit 1,35 g + 1,5 q, Durchbiegung mit g + q gegen L/300, Kippen und Gleiten mit 1,5 Wind und 0,9 Eigenlast
- Decken geben Auflagerkräfte an die Träger darunter weiter. Fehlende Auflager und Varianten über Bestandsmaß werden gemeldet
- Stabwerk mit N, V, My, Mz, Ausnutzung und Verzweigungslastfaktor
- Länge für die Statik aus Toleranz oder 95-%-Quantil der Verteilung

## Prüfung

Bestanden: Karte gegen d3-geo, Geometrie über STEP-Umlauf, Solver gegen Handrechnung und SQL, Föderation mit gleichzeitiger Buchung und Lagerausfall, Bedienung im Chromium, laufende Demo, sowie das eigenständige Paket mit einem Lager und zwei Plattformen in getrennten Prozessen (`getrennt.mjs`). Geprüft auf macOS. Docker, Windows und Linux wurden nicht ausgeführt.

## Offen

- entwerfen.mit-bestand.de ist nicht in Betrieb. Es fehlen Server und DNS-Zugang
- Wind wirkt nicht auf das Stabwerk, nur auf Kippen und Gleiten. Nicht erfasst sind Theorie II. Ordnung, Biegedrillknicken, Anschlüsse, Gründung und die Bemessung der Bewehrung
- Die Lagerverteilung der Decken auf Träger ist gleichmäßig. Wände erhalten keine Lasten
- Die Energiebilanz kennt eine Zone. Bauteile ohne Fläche im Entwurf, etwa der Boden, fehlen
- Nest prüft tessellierte Körper. Kurven werden in der Toleranz des Dreiecksnetzes angenähert
- Dokumente liegen in SQLite, Obergrenze 24 MB je Anfrage

Die Vorprüfungen ersetzen keinen Nachweis nach Bauordnungsrecht.
