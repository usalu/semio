# Föderierte Buchung von Nachbearbeitungen

Das Materiallager erfasst für jede Zusatzleistung die vom Betrieb festgelegte Gesamtkapazität. Die Projektion berechnet aus offenen Reservierungen separat die gebuchte Menge, die Restkapazität und eine mögliche Unterdeckung. Wird eine Leistung deaktiviert, gibt das Lager keine weiteren Einheiten frei. Betroffene Aufträge weisen auf den Kapazitätskonflikt hin. Die Freigabe einer Reservierung reduziert die gebuchte Menge, auch wenn der Betrieb das Angebot inzwischen geändert hat.

Die Plattform erzeugt einen eigenen Reservierungsschlüssel, bevor sie den Auftrag in die dauerhafte Versandwarteschlange schreibt. Wiederholungen verwenden denselben Schlüssel. Das Lager prüft die Idempotenz für den jeweiligen Auftraggeber und bestätigt die gebuchte Summe in Euro. Die Plattform zeigt den vom Lager bestätigten Betrag. Ein späterer Preiswechsel wirkt auf neue Buchungen.

## Abnahme

- `tests/leistungen.json` und `tests/leistungen.mjs` prüfen zwei getrennte Plattformen mit identischen Auftragskennungen am selben Lager. Sie prüfen außerdem Überbuchung, Freigaben, Deaktivierung und erneute Freischaltung. Eine unabhängige SQL-Berechnung in SQLite prüft die bestätigten Beträge.
- `tests/dispatch.mjs` unterbricht die HTTP-Antwort des Lagers nach dem Speichern der Reservierung. Während der Unterbrechung wird der Leistungspreis geändert. Nach dem Neustart übernimmt die Plattform den zuerst bestätigten Betrag. SQLite bestätigt, dass Reservierung und Freigabe jeweils nur einmal gespeichert wurden.
- `zielpruefung.mjs --require-service-capacity` prüft den öffentlichen API-Vertrag des Dienstes und die Kapazitätsprojektion in allen drei Demo-Lagern über die Plattform.

Föderationstest, Browsertest und eigenständiger Build waren erfolgreich. Beide Buchungstests bestanden auch gegen das eigenständige Paket. Die anschließende Abnahme auf den Demo-Ports bestätigte die Kapazitätsprojektion in drei Materiallagern mit 36 Positionen und sechs Typologien, drei Entwerfende, sechs geprüfte Vorentwürfe und den föderierten Dokumentabruf.
