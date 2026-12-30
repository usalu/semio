# Kontakt zwischen Plattform und Lager

Entwerfende starten die Anfrage am Bauteil. Das Lager antwortet im Postfach und die Antwort erscheint bei der Person, die die Anfrage erstellt hat. Eine Plattform kann am Lager nur Antworten auf eigene Anfragen abholen. Innerhalb der Plattform sind die Anfragen nach Benutzerkonto getrennt. Wiederholte Anfragen und Antworten mit derselben Vorgangskennung erzeugen keine Duplikate.

Anfragen und Antworten werden als Ereignisse gespeichert. Die Lagerinstanz bleibt für ihre Antworten maßgeblich. Bei einem kurzen Verbindungsabbruch hält die Plattform die zuletzt abgerufenen Antworten im Arbeitsspeicher. Ein Neustart während eines Lagerausfalls entfernt diese temporäre Kopie.

Die Föderationsprüfung deckt zwei Plattformen am selben Lager, zwei Benutzerkonten, den unberechtigten Abruf, wiederholte Übermittlung und einen Ausfall nach dem ersten Abruf ab. Der Chromium-Test sendet eine Anfrage, beantwortet sie am Lager und liest sie über ein separates Browserfenster auf der Plattform. Der Pakettest verwendet getrennte Prozesse. Alle drei Prüfungen bestanden.

Die [lokale Demo](http://127.0.0.1:4380/) läuft mit dem [aktuellen macOS-Paket](/Users/ueli/.mit-bestand/releases/2026-12-28-postfach) und den bestehenden SQLite-Dateien. Der Neustart hat die Demo-Zugangsschlüssel der Lager neu erzeugt. Die anschließende Live-Abnahme hat die Plattform, alle drei Lager, CAD-Geometrie und den Postfachzugang bestätigt. Die öffentliche Domain bleibt ohne DNS-Eintrag.
