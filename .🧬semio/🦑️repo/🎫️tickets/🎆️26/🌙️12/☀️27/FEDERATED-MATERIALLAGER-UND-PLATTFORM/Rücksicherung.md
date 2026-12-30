# Datensicherung und Rücksicherung

Das Paket `2026-12-29-datensicherung` enthält `betrieb/sicherung.mjs`. Der Befehl erzeugt aus einer laufenden SQLite-Dienstinstanz eine Online-Sicherung und meldet den Fortschritt der Sicherung, Prüfsummenberechnung und Rücksicherung. Das Archiv enthält die Datenbank und ein Manifest. Eine Rücksicherung prüft Dateiname, Länge, Prüfsumme, SQLite-Integrität und Ereignistabelle. Sie schreibt in ein neues Datenverzeichnis. Ein Abbruch entfernt das unvollständige Ziel. Die Dienstkonfiguration mit Zugangsdaten wird unabhängig vom Archiv verwahrt. [Node.js SQLite-Backup](https://nodejs.org/api/sqlite.html#sqlitebackupsource-db-path-options)

Der Test sichert ein laufendes Materiallager nach einer Nachmessung und startet ein Lager mit seiner Kopie. Zusätzlich wird eine laufende Plattform nach einer Kollektion und einer Reservierung gesichert und wieder gestartet, während das Originallager nicht verfügbar ist. Die wiederhergestellte Plattform zeigt Kollektion, Reservierung und den zuletzt gespeicherten Katalog. Tests verwerfen eine Kopie mit geändertem Byte, einen unzulässigen Dateinamen im Manifest und ein bereits vorhandenes Ziel. Ein gezielter Abbruch beider Kopiervorgänge hinterlässt kein neues Zielverzeichnis.

Mit dem gepackten CLI wurden die vier laufenden Demo-Datenbanken gesichert und in getrennte Verzeichnisse zurückgesichert. Die wieder geöffneten Ereignisse ergeben drei Lager mit je zwölf Positionen und sechs Vorentwürfe mit gespeicherten Statik- und Energieprüfungen. Der abschließende Build mit Fortschrittsanzeige wurde zusätzlich über Sicherung und Rücksicherung der Plattformdatei geprüft. Servercode, Frontend-Bundle und Revisionsvertrag entsprechen dem laufenden Demo-Stand bytegenau.

Der Pakettest der vorherigen Revisionsarbeit mit einem Lager und zwei getrennt gestarteten Plattformen war erfolgreich. Die Demo-Zielprüfung bestätigt den neuen Revisionsvertrag auf den laufenden Diensten. Das öffentliche DNS liefert weiterhin keine A- oder AAAA-Adresse.

- [Materiallager](http://127.0.0.1:4381/)
- [Plattform](http://127.0.0.1:4380/)
