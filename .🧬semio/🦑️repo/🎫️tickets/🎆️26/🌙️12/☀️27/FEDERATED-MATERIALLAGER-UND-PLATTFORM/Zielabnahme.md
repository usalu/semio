# Zielabnahme

Die aktuelle Prüfung liest die Desktop-Demo über ihre laufenden HTTP-Dienste. Sie verändert weder Bestand noch Vorentwürfe. Der Eingangsauftrag bleibt die lokal und öffentlich betreibbare Plattform mit unabhängig betriebenen Materiallagern und gemeinsamem Entwurfsworkflow.

| Anforderung | Nachweis | Stand |
| --- | --- | --- |
| Selbst hostbare getrennte Dienste, API und Datenbank | Separater Pakettest auf macOS mit zwei Plattformen und einem Lager, persistente Volumes im Compose-Entwurf | macOS geprüft. Linux, Windows und Docker ohne Laufnachweis |
| Mitarbeiterzugang, Erfassung, Standortverlauf und Angebote | Live-API der drei Lager liefert ohne Schlüssel 401. Browser-Test bedient Erfassung, Angebot und Lagerformulare | Lokal geprüft |
| Nachbearbeitung, Kapazität und Reservierung | Gleichzeitige Buchungen im Föderations- und Pakettest. Browser-Test reserviert aus der Stückliste und gibt frei | Lokal geprüft |
| Dokumente, Herkunft und Unsicherheit | Live-Bestand hat Dokumente, Quelle und Herkunftsart. Gesonderte Tests für Maßband, Herkunft und Revision | Das Maßband ist als Paket gebaut. Der Versionswechsel und die vollständige Abnahme der Nachmessung stehen aus |
| Entdecken, GIS und Kuratieren | GIS-Projektion gegen D3 Geo, sichtbare Kacheln im Browser, Filter und Kollektionen im Browser- und API-Test | Lokal geprüft |
| Parametrische Volumenkörper und CAD-Export | Sechs Typologien mit STEP-Umlauf getestet, BREP und STL erzeugt | Lokal geprüft |
| Gemeinsamer Editor mit Puzzle 3D, WFC, Nest, FEM 3D und Energy | Native Solver-Tests und Browser-Ablauf mit verbundenen Ports, WFC-Übernahme, Netzpacken, FEM und Energie | Lokal geprüft. Auflösung und Rechenannahmen stehen im Integrationsbericht |
| Demo mit mehreren Entwerfenden | Live geprüft mit drei Profilen, je mindestens zwei geprüften Vorentwürfen, drei Lagern und 36 Positionen | Lokal geprüft |
| Nachvollziehbare Vorprüfung | Live-Ergebnisse für Tragfähigkeit, Gebrauchstauglichkeit, Standsicherheit, Primärenergie und CO₂e. Rechentests vergleichen ausgewählte Ergebnisse unabhängig | Modellrechnungen im beschriebenen Umfang |
| Öffentliche Plattform unter entwerfen.mit-bestand.de | A- und AAAA-Abfragen liefern ENODATA. Zielhost und autorisierter DNS-Zugang fehlen | Offen |

Die Abnahme kann mit `zielpruefung.mjs` wiederholt werden. Die laufende Demo liefert je Lager einen echten PDF-Datensatz über die Plattform. Der Abruf erfordert die Anmeldung, die Dateimetadaten stimmen mit dem Katalog überein und die eingebetteten Bytes beginnen mit der PDF-Signatur. Sobald die öffentliche DNS-Auflösung funktioniert, ruft die Prüfung den HTTPS-Dienst ab und prüft die Plattformrolle sowie das Fehlen öffentlich ausgegebener Demo-Zugangsdaten. Die Prüfung deckt keine öffentlichen Benutzerabläufe ohne Zugangsdaten ab. `--require-measure` verlangt den Vertrag für Nachmessungen am lokalen Dienst. `--require-public` verlangt die öffentliche DNS-Auflösung und die HTTPS-Prüfung.

Das Maßband-Paket hat den Prozess-Test mit zwei Plattformen bestanden und läuft seit 05:09 Uhr lokal. Das Paket für die Nachmessung und den Dokumentimport wurde gebaut. Der Browsertest mit Nachmessung und Upload ist bestanden. Der abschließende Prozess-Test für dieses Paket und der erneute Föderationstest warten auf Speicher. Die laufende Demo bleibt erreichbar. Der Ausweichversuch über die Build-Flotte konnte nach einer Zeitüberschreitung beim Lesen des Replikationszustands keinen Worker wählen. Die gemeldeten Blocker sind `g1-m20-1114` (Speicherfreigabe) und `g1-m20-1115` (Flottenzulassung).

Auch der zweite Flottenversuch begann mit einer lokalen Kapazitätsanforderung. Die angeforderte Aufstockung auf 2.048 MB wurde nicht gewährt. Der Versuch wurde abgebrochen, damit er keinen Platz in der Warteschlange belegt.

Die autoritativen Nameserver `shades18.rzone.de` und `docks20.rzone.de` wurden am 28. Dezember 2026 direkt abgefragt. Beide liefern für A und AAAA von `entwerfen.mit-bestand.de` jeweils `ENODATA`. Für die öffentliche Abnahme werden ein erreichbarer Zielhost und der berechtigte Zugriff auf die DNS-Zone benötigt.

`paket-api.mjs` hat den Paketstand für Nachmessung und Dokumentimport mit einem Lager und zwei getrennt konfigurierten Plattformdiensten geprüft. Beide lesen das korrigierte Maß, die Herkunft und das richtige Dokument. Der Lagerdienst weist veraltete Revisionsstände und ungültige Dateimetadaten ab. Diese API-Prüfung arbeitet mit separaten Datenbanken im selben Node-Prozess. Der Test mit drei getrennten Betriebssystemprozessen steht noch aus. Der native Rechenkern ist in beiden Paketständen bytegleich. Der Wechsel der lokalen Demo auf den neuen Stand wartet auf Speicherfreigabe.

Die Kontrolle um 05:21 Uhr bestätigte erneut den laufenden Maßband-Stand mit 36 Bauteilen und sechs geprüften Vorentwürfen. Die weiter aktiven Jobs sind der Föderationstest (79372), der Pakettest mit getrennten Prozessen (38603) und der Versionswechsel (75221). Nach dem Versionswechsel prüfen `zielpruefung.mjs --require-measure --require-document` und `abnahme.mjs` die tatsächlich laufende Version. Die öffentliche Abnahme bleibt bis zur Einrichtung von Zielhost und DNS separat offen.
