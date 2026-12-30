# Revisionsgebundener Export der Vorprüfung

Die Plattform stellt die Vorprüfung einer gespeicherten Entwurfsrevision als JSON bereit. Der Export enthält Werte und Einheiten, Bauteilpositionen, Herkunft und Fundstellen, Wetterstunden, Last- und Modellannahmen sowie die Ergebnisse der Statik- und Energievorprüfung. Eingabewerte und Ergebnissätze kommen aus derselben Revision. Ein späterer Entwurf bleibt als eigene geprüfte oder ungeprüfte Revision adressierbar.

Der Abruf setzt den Schlüssel des Entwurfsprofils voraus. Dokumente erscheinen als zitierfähige Metadaten ohne Dateiinhalte. Der API-Vertrag und die Exportnutzung stehen in `betrieb/README.md`.

## Abnahme

- `tests/vorpruefung.mjs` prüft die Besitzergrenze, getrennte Entwurfsrevisionen, den Vergleich aller gespeicherten Ergebnisse mit einer erneuten Berechnung aus dem Export und die Kohlenstoffmenge gegen eine unabhängige SQLite-Berechnung.
- `tests/browser.mjs` lädt die geprüfte Vorprüfung aus der Entwurfsübersicht als Datei herunter und liest Schema und Klimadaten daraus.

Browsertest, API-Test und Paket-Build waren erfolgreich. Eine erneute Berechnung mit der Exportdatei aus der Live-Demo reproduzierte alle gespeicherten Ergebnisse der Markthalle, einschließlich des FEM-3D-Stabwerks und der Energievorprüfung mit 8.760 Wetterstunden.
