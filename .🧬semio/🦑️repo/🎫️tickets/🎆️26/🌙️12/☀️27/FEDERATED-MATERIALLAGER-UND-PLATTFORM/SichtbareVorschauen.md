# Geometrievorschauen im sichtbaren Bereich

In Katalogen und Entwurfsübersichten werden OpenCascade-Netze erst in der Nähe des sichtbaren Ausschnitts geladen. Geöffnete Detailansichten und der Editor erhalten Vorrang. Identische Formen teilen einen Abruf. Ausstehende Arbeiten werden beim Wegscrollen freigegeben, wenn keine weitere Ansicht sie benötigt. Bereits geöffnete Vorschauen zeigen den Fortschritt und lassen sich abbrechen oder erneut laden.

Der Geometriedienst liefert Cache-Treffer ohne Umweg über die laufende Rechenwarteschlange. Abgebrochene Anfragen werden aus der Warteschlange entfernt. Die Reihenfolge für ausstehende BRep- und Netzerzeugung bleibt seriell.

## Abnahme

- `tests/vorschau.mjs` prüft Priorität, gemeinsam verwendete Abrufe, das Abbrechen unbeobachteter Arbeit und den Cache. SQLite zählt die unabhängige Zahl eindeutiger Abrufe nach.
- `tests/geometriewarteschlange.mjs` prüft einen Cache-Treffer bei 32 Anfragen sowie Abbruch und einen anschließenden erneuten Aufbau. Three.js prüft die Netzausdehnung.
- `tests/browser.mjs` hat beim Öffnen des Demo-Katalogs mit 36 Positionen neun Geometrieanfragen für den sichtbaren Ausschnitt und seine unmittelbare Umgebung erfasst. Nach dem Scrollen war die letzte Vorschau verfügbar. Der weitere Browserablauf einschließlich Entwerfen und Prüfen war erfolgreich.
- Die Archivversion `2026-12-29-sichtbare-vorschauen` hat den Geometriewarteschlangentest bestanden. Die Live-Abnahme hat beide Frontends, alle drei Lager, 36 Positionen und sechs geprüfte Vorentwürfe bestätigt. Die Vorschaubilder stammen aus diesem Build.
