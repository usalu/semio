# Auftragsstand bei unterbrochener Lagerverbindung

Die Plattform schreibt eine geänderte Fehlmenge aus der letzten bestätigten Lagerantwort in das Ereignisprotokoll. Eine geänderte Fehlmenge kann auch bei unveränderter Auftragsrevision eintreten. Gleichzeitige Statusabfragen desselben Profils teilen den laufenden Abruf. Ältere Auftragsrevisionen werden verworfen.

Bei Verbindungsverlust bleibt die letzte bestätigte Fehlmenge sichtbar. Die Oberfläche kennzeichnet den Auftrag als offline. Nach erneuter Verbindung ersetzt die aktuelle Lagerantwort die gespeicherte Beobachtung.

`tests/sicherung.mjs` stellt eine Plattformdatenbank nach dem Verlust der Lagerverbindung wieder her, bestätigt die gespeicherte Fehlmenge und prüft ihre Korrektur nach Wiederverbindung mit dem Lager. Die Sicherung und Wiederherstellung im Test arbeiten auf getrennten Datenverzeichnissen.
