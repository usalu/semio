# Transportplanung im Entwurfseditor

Nest erhält die realen Bauteilgeometrien und Stückzahlen aus dem gemeinsamen Entwurf. Die Ansicht zeigt die Anordnung im konfigurierten Laderaum mit Länge, Breite, Höhe, Abstand, Drehbarkeit und Startwert. Ergebnisse mit offenen Stücken bleiben sichtbar. Aus der Transportansicht lässt sich die Geometrie der platzierten Stücke exportieren.

Der Packplan ist Teil der gespeicherten Entwurfsrevision. Die Transportpositionen gelangen weder in die Bauwerksanordnung noch in die Eingaben für FEM 3D oder Energy. Änderungen an Stückzahlen, Bauteilgeometrien und Ladeparametern geben die Neuberechnung frei. Bloße Änderungen an den Positionen des Bauwerks lassen die Transportplanung gültig. Die Plattform berechnet den Packplan für die in der Revision gespeicherten Geometrien und Einstellungen selbst.

## Abnahme

- `tests/layout.mjs` prüft Portverbindungen, WFC-Raster sowie vollständige und partielle Packanordnungen. Three.js liefert die unabhängige Referenz für Position und Orientierung.
- `tests/transport.mjs` startet Materiallager und Plattform mit getrennten Konfigurationen. Der Test prüft eine echte partielle Beladung, vermisst die transportierten OpenCascade-Netze mit Three.js, verwirft ein vom Client mitgeschicktes Ergebnis und liest Entwurfs- und Transportpositionen nach dem Neustart.
- `tests/browser.mjs` durchläuft Puzzle 3D, WFC, Nest, FEM 3D und Energy. Er prüft die Portverbindung nach dem Packen, die Neuberechnung nach dem Hinzufügen eines Bauteils und die Wiederherstellung der Transportansicht nach erneutem Öffnen.

Geometrietest, Neustarttest, Browsertest und eigenständiger Build waren erfolgreich. Der Neustarttest wies gegen den Quellstand und gegen das gebaute Paket eine Teilbeladung von einem von zwei Stücken und erhaltene Puzzle-3D-Verbindungen nach. Die Reservierungs- und Versandtests bestanden weiterhin.

Nach dem Versionswechsel beantworteten Plattform und drei Materiallager ihre Bereitschaftsproben. Die laufende Plattform berechnete aus einer föderierten Stahlbetonrippendecke eine vollständige Ein-Stück-Beladung. Alle sechs geprüften Beispielentwürfe waren weiterhin abrufbar.
