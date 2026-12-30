# Angebotspreise im Materiallager

Lagerteams bearbeiten den Listenpreis einer vorhandenen Position und den Rabatt in Prozent. Eine neue Preisrevision hält Datum, Mitarbeitende, vorherige und aktuelle Beträge und den optionalen Änderungsgrund fest. Die erwartete Preisrevision verhindert, dass parallele Bearbeitungen einen inzwischen gespeicherten Stand überschreiben.

Die Plattform übernimmt den veröffentlichten Preis beim nächsten Katalogabruf und verwendet ganze Cent je Stück für Anzeige, Suche und Reservierung. Bei einem Listenpreis von 19,95 € mit 15 % Rabatt beträgt der rabattierte Stückpreis 16,96 € und der Gesamtpreis für drei Stück 50,88 €. Frühere Aufträge behalten ihre bestätigte Summe. Ein offener Dialog mit dem früheren Preis erfordert eine erneute Freigabe.

## Abnahme

- `tests/angebotspreis.json` enthält den Preisfall, fehlerhafte Dezimalstellen und die erwartete Rundung. Der vorherige Build kennt den Preisbefehl nicht.
- Der Integrationstest prüft Rechte, gleichzeitige Bearbeitung, Audit im Lager, föderierte Preisgrenzen, Abweisung eines veralteten Angebots und die unveränderte Summe eines früheren Auftrags. SQLite rechnet Stück- und Gesamtpreis unabhängig nach.
- Nach einem Neustart beider Dienste mit den bestehenden SQLite-Dateien enthält der Preisverlauf dieselbe Revision. Ein erneuter Aufruf mit derselben Anfragekennung erzeugt keinen weiteren Eintrag. Beide Aufträge behalten ihre jeweilige bestätigte Summe.
- Die Cent-Arithmetik stimmt in 202.101 Kombinationen von Listenpreis und Rabatt mit einer unabhängigen Ganzzahlrechnung überein. Summen außerhalb des darstellbaren Cent-Bereichs werden abgewiesen.
- Der Browsertest ändert den Preis im Materiallager, liest den Verlauf und prüft den Gesamtpreis im Reservierungsdialog der Plattform.
- Das gebaute Paket wurde zusätzlich in einer isolierten Browser-Instanz mit beiden Frontends geprüft. Der Listenpreis wurde von 140,00 € auf 19,95 € mit 15 % Rabatt geändert. Der Lagerverlauf zeigte die Änderung und den Grund. Die Plattform zeigte 16,96 € je Fenster und im bestätigten Testauftrag 50,88 € für drei Fenster.
- Der vollständige Browsertest war erfolgreich. Beide lokalen Demos laufen mit `2026-12-29-angebotspreise`. Die Live-Abnahme hat unter anderem drei Lager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe bestätigt.
