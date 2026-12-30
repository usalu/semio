# Kartenquellen im Plattformbetrieb

Eine Plattform kann ihre GIS-Grundkarte aus einem eigenen XYZ-Verzeichnis oder von einem HTTPS-Kacheldienst laden. Das Verzeichnis kommt aus der Dienstkonfiguration und wird im öffentlichen Vertrag durch einen relativen Kachelpfad repräsentiert. HTTPS-Kacheln ruft der Browser direkt vom konfigurierten Ursprung ab. Der Dezimalgrad-Rasterhintergrund arbeitet ohne externe Dienste. Bei fehlenden Kacheln bleibt der Ausschnitt erhalten und kann erneut geladen werden.

Die Quellenangabe erscheint an der Karte. Die Demo nutzt den Standard-Endpunkt von OpenStreetMap. Es werden nur Kacheln des sichtbaren Ausschnitts abgerufen. [Kachelrichtlinie der OpenStreetMap Foundation](https://operations.osmfoundation.org/policies/tiles/).

## Abnahme

- `tests/kartenquelle.mjs` prüft die Konfiguration, den veröffentlichten Vertrag, PNG-Abruf, HEAD, ETag und 304, fehlende oder außerhalb der Grenzen liegende Kacheln sowie die CSP bei HTTPS-Quellen. D3 prüft die Projektion und die Vergrößerung oberhalb des Kachelzooms unabhängig.
- `tests/map.mjs` prüft Lage und Distanz gegen D3 und den Datumsbezug gegen SQLite.
- `tests/browser.mjs` unterbricht einen Kacheldienst, wählt bei sichtbarem Gradnetz einen datierten Bauteilstandort und lädt danach den Hintergrund neu. Der Standortfilter bleibt gesetzt.

GIS-Test, Browsertest und eigenständiger Build waren erfolgreich. Der Test für Kartenquellen, lokalen Abruf und Überzoom bestand gegen den Quellstand und gegen das Paket. Die Live-Abnahme bestätigte die konfigurierte Demo-Kartenquelle, drei Materiallager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe. Der synthetische Kachelausfall wurde im Browsertest geprüft.
