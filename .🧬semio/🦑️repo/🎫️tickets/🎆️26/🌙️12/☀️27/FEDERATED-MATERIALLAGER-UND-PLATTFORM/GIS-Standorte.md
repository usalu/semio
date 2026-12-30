# Datumsbezogene Standortkarte

Die Bauteilebene wählt für jedes Bauteil den Standort, dessen Zeitfenster das gewählte Datum enthält. Bei überlappenden Fenstern gilt der neuere Beginn. Bei gleichem Beginn entscheidet die Reihenfolge der Erfassung. Ein Bauteil ohne gültigen, georeferenzierten Standort erscheint für diesen Tag ohne Marker.

Marker zählen Positionen, Stücke und die zum gewählten Datum abholbare Menge. Offline-Bestände werden gekennzeichnet und zählen zur bekannten Stückzahl. Einen Standort auf der Bauteilebene auszuwählen filtert die Bauteilliste anhand von Lager und Koordinaten. Der gewählte Standort und das Datum bleiben über der Liste sichtbar und können entfernt werden. Der GeoJSON-Export enthält Ebene, Datum, Koordinaten, Lagerkennung, Mengen und Offline-Status sowie eine gezeichnete Messlinie.

Der sprachunabhängige Fall `tests/standort.json` enthält überlappende Zeitfenster, einen Standort ohne eigenes Zeitfenster, zukünftige Abholung und einen Offline-Bestand. `tests/map.mjs` gleicht die Standortauswahl mit SQLite sowie Projektion und Weglänge mit D3 ab. Der GIS-Test und der Browsertest für Depotebene, Standortauswahl und Rückkehr zur Gesamtliste sind bestanden. Die Bauteilansicht und die Karte verwenden dieselbe Auswahlregel für den aktuellen Standort.

Der Paketstand `2026-12-29-gis-standorte` läuft lokal. Die API-Zielprüfung hat alle vier Ports, den Team-Zugang und die drei Lagereinbindungen erneut geprüft. Die Domain `entwerfen.mit-bestand.de` liefert weiterhin keine A- oder AAAA-Adresse.

- [Materiallager](http://127.0.0.1:4381/)
- [Plattform](http://127.0.0.1:4380/)

## Gemeinsamer Quellstand

Der Status der Build-Flotte meldet den nativen Linux- und Windows-Worker offline. Die nachgelagerte Wartungsmeldung vom 29. Dezember führt Teile von mit-bestand unter den lokal vorhandenen, noch nicht replizierten Dateien dieses Rechners auf. Deshalb wird der Quellstand bei einer späteren Abnahme auf einem anderen Rechner zuerst abgeglichen. Der lokale Build und seine Testdaten sind weiterhin vorhanden.
