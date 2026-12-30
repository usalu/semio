# Hüllflächen im Entwurf

Die Holzbauwand liefert aus ihren Generatorparametern eine Nettofläche für den Transmissionswärmeverlust. Die Energieprüfung zählt Fenster- und Türflächen separat. Sie berechnet an der räumlich platzierten Wand, welcher Teil einer modellierten Öffnung durch ausgerichtete Fenster oder Türen abgedeckt ist. Dabei gilt die Vereinigung der Flächen in der Wandebene. Ein überlappendes Element zählt an derselben Stelle einmal zur Öffnungsabdeckung. Ein Bauteil ohne Tiefenüberschneidung schließt die Öffnung nicht.

Die Vorentwurfsübersicht und der Energie-Modus zeigen die erkannte offene Fläche. Der Energie-Modus führt zu den betroffenen Bauteilen. Die einzonige Bedarfsberechnung setzt eine geschlossene Außenhülle voraus. Die Anzeige bezieht sich auf modellierte Öffnungen der Holzbauwände. Sie stellt keine vollständige Prüfung der geschlossenen Gebäudehülle dar.

Teilvarianten ändern nur die übergebenen Parameter. Der Test ändert die Brüstungshöhe und prüft, dass Öffnungsbreite und Öffnungshöhe aus dem Bestand erhalten bleiben. Das verhindert unter anderem, dass ein zugeschnittener Wandentwurf unbemerkt auf die Öffnung der Standardwand zurückfällt.

Der sprachunabhängige Fall `tests/thermal.json` enthält eine gedrehte, räumlich versetzte Wand und ein passendes Fenster. Der Test vergleicht den Wärmeverlust mit einer unabhängigen SQLite-Rechnung, prüft Teilabdeckung, überlappende Fenster, Abstand zur Wand und das Ergebnis der nativen Energiesimulation.

Der Fall ist im Quellstand und im gebauten Paket bestanden. Der zusätzliche Test vergleicht die thermische Fläche mit der tatsächlichen triangulierten Frontfläche des OpenCascade-Körpers. Der BRep-Vergleich, der Browser- und der Föderationstest sind bestanden. `demo-huellen.mjs` hat die sechs mitgelieferten Vorentwürfe in Revision 1 über die Plattform-API neu geprüft. Je Entwurf wurden zwei bis fünf modellierte Wandöffnungen gefunden. Die erkannten freien Wandflächen betragen je nach Entwurf 1,08 oder 2,24 m². Die Prüfungen zeigen sie neben den einzonigen Energiewerten an.

## Entwurfszustand während Solver-Läufen

Puzzle 3D, WFC, Nest und Vorprüfung übernehmen Ergebnisse erst nach der Prüfung, dass die zugehörige Anfrage weiter aktiv ist. Geometrieänderungen am Entwurf brechen eine laufende Anfrage ab. Ein geänderter Titel bleibt während der Berechnung erhalten, auch wenn anschließend die WFC-Vorschau übernommen wird. Während der Übertragung eines Speicherauftrags bleibt dessen Titel fest. Der Browsertest hält die WFC-Anfrage an, ändert den Titel und gibt die Antwort danach frei. Anschließend wird die Vorschau übernommen und der Titel geprüft.

Die Demos wurden auf `2026-12-29-entwurfszustand` umgestellt. Die anschließende Zielprüfung bestätigt alle vier lokalen Dienste, 36 Bauteile aus drei Lagern und sechs geprüfte Vorentwürfe. Der öffentliche Host liefert weiterhin keine A- oder AAAA-Adresse.

- [Materiallager](http://127.0.0.1:4381/)
- [Plattform](http://127.0.0.1:4380/)
