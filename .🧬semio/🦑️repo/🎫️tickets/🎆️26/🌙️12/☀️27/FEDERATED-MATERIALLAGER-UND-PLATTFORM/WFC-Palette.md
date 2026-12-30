# Wiederverwendbare Palette für WFC und Puzzle 3D

Eine WFC-Lösung wird im Editor aus einer Palette parametrischer Bauteilvarianten erzeugt. Die Übernahme ersetzt die platzierten Vorkommen und erhält Prototypen, Fixierungen, Regeln und den verwendeten Startwert. Fixierte Zellen behalten beim Vergrößern oder Verkleinern des Rasters ihre Koordinate, sofern sie im neuen Raster liegen.

Bei aktivierten Ports berechnet Puzzle 3D die Anschlusslagen schon für die Vorschau. Die übernommenen Teile und Anschlusslagen fließen in Verpackungsplanung, Statik und Energie ein. Die Palette bleibt unabhängig vom Ergebnis. Sie kann eine Variante behalten, die in der übernommenen Lösung fehlt. Historische Prototypen referenzieren die passende Entwurfsrevision. Die Lösungssuche verwendet für diese Referenzen den aktuellen Bestand und berücksichtigt den Bedarfstermin.

## Abnahme

- `tests/wfc-rezept.json` enthält eine Palette mit zwei Typen, Fixierungen, eine achsbezogene Regel, eine Rasteränderung, einen früheren Bedarfstermin und eine erwartete Zuordnung.
- Der Integrationstest prüft das Koordinatenraster, die Gruppenkapazitäten, die Anschlusslage mit Three.js, die zurückgewiesene ungültige Fixierung und den erneuten Lauf nach Speichern einer Entwurfsrevision mit einem zurückgezogenen Prototyp.
- Der Browserablauf prüft die beibehaltene Fixierung und Regel nach Übernahme und erneutem Öffnen. Er berechnet einen weiteren Vorschlag mit derselben Palette und durchläuft die vorhandenen Modi Puzzle 3D, Nest, FEM 3D und Energy.
- Der Browser- und der native Integrationstest im Quellbaum waren erfolgreich. Das Paket `2026-12-29-wfc-rezept` enthält dieselben WFC-Dienstdateien und den gebauten Editor mit den Bedienelementen für Palette und Regeln. Der Paketwechsel verwendet die Bereitschaftsprüfung aller vier Demo-Dienste.
- Der native Integrationstest lief erfolgreich gegen das Distributionspaket. Beide Demos laufen mit diesem Paket. Die Live-Abnahme hat den WFC-Vertrag und die Bedienelemente sowie drei Lager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe bestätigt.
