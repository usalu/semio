# Konflikte vor der WFC-Suche

Der Editor vergleicht die benötigten Rasterzellen mit den verfügbaren Einheiten der Palette. Parametrische Varianten derselben Lagerposition teilen eine Menge. Fixierungen mit zu wenig Bestand, widersprüchliche Nachbarn und durch Fixierungen blockierte Zellen erscheinen mit ihren Rasterkoordinaten. Bei direkt benachbarten Fixierungen nennt der Editor die Portpassung, eine Nachbarschaftsregel oder die Vorgabe zu unterschiedlichen Nachbarn. Die Hinweise erscheinen beim Bearbeiten des Rasters.

Der Dienst verwendet dieselbe Vorprüfung an der Schnittstelle für WFC. Wenn sie einen Konflikt beweist, meldet der Dienst die festgestellten Probleme und überspringt den nativen Suchlauf. Globale Konflikte können weiterhin erst während der Suche sichtbar werden.

Der native Solver übernimmt die Raster- und Palettengrenzen aus dem Vertrag. Er prüft Nachbarschaftsausschlüsse über einen Index, einschließlich der aus den Geometrieports abgeleiteten Ausschlüsse. Ein Raster kann bis zu 256 Zellen und eine Palette bis zu 256 Varianten enthalten.

## Abnahme

- `tests/wfc-konflikte.json` enthält dieselbe Lagerposition in mehreren Varianten, inkompatible fixierte Ports, eine blockierte Zelle und Grenzfälle mit 256 Rasterzellen beziehungsweise Varianten.
- SQLite ermittelt die verfügbare Gesamtzahl aus eindeutigen Lagerpositionen unabhängig. Der Schnittstellentest prüft auch den Fehler als HTTP- und NDJSON-Antwort und eine gültige Lösung über der bisherigen nativen Grenze.
- Für 400 kleine Rasterfälle vergleicht der Test die Konfliktmeldungen mit der vollständigen Aufzählung aller möglichen Zuordnungen. Eine gemeldete Unvereinbarkeit darf in keinem dieser Fälle eine zulässige Lösung verdecken.
- Der Browsertest erzeugt einen sichtbaren Fehlbestand, verkleinert anschließend das Raster und führt den Vorschlag bis zu den anschließenden Entwurfsmodi aus.
- Ein lokaler Lauf mit 256 Rasterzellen und 98.688 Portregeln erzeugte vor und nach der Umstellung auf einen Zahlenindex dieselben zwei Konflikte. Sechs Läufe benötigten vorher 17–27 ms und danach 3–12 ms. Ein separater Lauf erzeugte aus 256 unterschiedlich dimensionierten Bauteilen 97.920 eindeutige Portregeln in 1–8 ms. Die Messwerte stammen vom lokalen Node-Prozess.

## Paketbau

Der erste native Paketbau stoppte bei 6,1 GiB freiem Speicherplatz. Die Cache-Vorschau konnte keinen nennenswerten Platz freigeben. Die Zusammenfassung bytegleicher, unveränderlicher Dateien in bereits gebauten mit-bestand-Paketen gab rund 2,3 GiB frei. Pfade, Dateiinhalte und Zugriffsmodi blieben erhalten.

Beim Versuch, von der wartenden Auslagerung auf lokale Kompilierung umzusteigen, wurde der zweite Lauf abgebrochen, nachdem er wieder Fortschritt gemacht hatte. Der folgende Lauf mit lokalem Rechnen auf dem direkten NFS-Speicher entpackte sieben Crates in neun Minuten. Der Versuch wurde während `cargo fetch` beendet. Ein zunächst lokal erzeugtes, dynamisch wachsendes APFS-Abbild ließ sich auf demselben Speichervolume einbinden und stellt 19 GiB bereit. Der Lauf `20261229T214511256Z-94168-gk8khv` hat auf dem Abbild alle 41 fehlenden Crates geladen. Der Scheduler konnte den Lauf mit drei Compiler-Aufträgen in 878 Sekunden nicht zulassen. Der folgende Lauf verwendet denselben Cache mit einem Compiler-Auftrag. Die laufende Demo und ihre Datenbanken bleiben an ihren bisherigen Orten.

Der Frontend-Build und der vollständige Browserlauf aus dem Quellbaum bestanden mit der Engine des laufenden Pakets `2026-12-29-wfc-rezept`. Der Browserlauf umfasst den sichtbaren Fehlbestand und den wieder freigegebenen Vorschlag. Die Vorprüfung gegen SQLite und die vollständige Aufzählung bestanden ebenfalls.

Der Lauf `20261229T220037640Z-23395-4jt1ey` hält Spur `p27067`. Um 22:30 UTC hatte er 380 Compiler-Einheiten begonnen. Die letzte Engine-Einheit wartet auf eine Erweiterung ihres Speicherkontingents von 2.441 MB auf 4.096 MB. Der Build-Blocker ist `g1-m20-1145`. `abnahme-wfc-paket.mjs` wartet auf den Abschlussnachweis, paketiert die dort ausgewiesene Engine und führt anschließend native API-Tests sowie Browserprüfungen gegen das Paket aus. Der Paketwechsel folgt nach der Abnahme.

Das native Paket `2026-12-29-bauteiltypologien` läuft in beiden Demos. Pakettests bestätigten die 400 Konfliktdiagnosen sowie gültige Rezepte mit mehr als 64 Zellen und bis zu 256 Varianten. Die strikte Live-Abnahme `20261229T225651028Z-64449-q9u2fx` hat WFC-Rezept und Konfliktdiagnosen geprüft.
