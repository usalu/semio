# Binäre Dokumente im Materiallager und auf der Plattform

Das Materiallager nimmt Uploads mit Team-Zugang bis 128 MiB an. Es speichert die Binärdatei abschnittsweise in SQLite und hängt die geprüften Metadaten nach vollständiger Übertragung an die Position. Abgebrochene Übertragungen veröffentlichen keinen Anhang. Der Bestand listet Metadaten und Dateigröße. Bereits im Demo-Bestand vorhandene Dokumente können über dieselbe Download-Oberfläche geöffnet werden.

Für den Download startet die Plattform eine authentifizierte Anfrage an das zuständige Materiallager. Gibt das Lager die Position zurück, fließt die Datei als Binärantwort zum Browser. Bei einem zurückgezogenen Angebot verweigert das Lager den Abruf über die Föderation. Im Browser erscheinen Fortschritt und Abbruch für Upload und Download. Der heruntergeladene Name stammt aus den gespeicherten Metadaten.

Der HTTP-Test überträgt 19 MiB, vergleicht den SHA-256-Wert der empfangenen Bytes, prüft die Rechte des Team- und Föderationszugangs, wiederholt dieselbe Request-ID und prüft einen nicht mehr angebotenen Anhang. Die erweiterte Prüfung unterbricht einen Upload nach Beginn der Speicherung und prüft das Entfernen der unveröffentlichten Dateiabschnitte. Sie öffnet zusätzlich eine zurückgesicherte Lagerdatenbank und liest dieselben 19 MiB erneut. Der Browserfall lädt einen Anhang im Lager hoch und prüft den Dateinamen beim Download.

Metadaten-, Föderations- und Browsertests sowie die Paketprüfung mit 19 MiB, unterbrochenem Upload und Rücksicherung sind bestanden. Das Paket `2026-12-29-dokumentstrom` läuft in der lokalen Demo. Die Zielprüfung hat auf der laufenden Plattform die Binärdatei eines vorhandenen Prüfberichts aus jedem der drei Lager mit den Katalogdaten verglichen. Alle vier lokalen Dienste antworten. Der öffentliche Host liefert weiterhin keine A- oder AAAA-Adresse.

- [Materiallager](http://127.0.0.1:4381/)
- [Plattform](http://127.0.0.1:4380/)
