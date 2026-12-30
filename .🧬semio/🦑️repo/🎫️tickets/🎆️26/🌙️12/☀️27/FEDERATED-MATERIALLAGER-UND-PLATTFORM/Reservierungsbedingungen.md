# Reservierung mit bestätigten Preisen und Bauteilangaben

Die direkte Reservierung und die Reservierung aus einer Entwurfsstückliste verwenden dieselbe Preisberechnung. Die Vorschau berücksichtigt Stückzahl, Rabatt und ausgewählte Nachbearbeitungen. Ausgewählte Leistungen begrenzen die Stückzahl anhand ihrer verfügbaren Kapazität. Die Preise und die Revisionen für Aufmaß und Kennwerte werden beim Bestätigen mitgesendet.

Das Materiallager vergleicht die Bedingungen innerhalb desselben Befehls, der den Bestand reserviert. Bei einer Abweichung wird kein Auftrag gebucht. Die Plattform verwirft den Buchungsversuch, aktualisiert den sichtbaren Stand und überlässt die erneute Bestätigung den Entwerfenden. Die gespeicherten Entwurfsgrundlagen und Vorprüfungen behalten dabei ihre Referenzen auf historische Revisionen.

## Abnahme

- `tests/reservierungsbedingungen.json` definiert Preis-, Aufmaß- und Kennwertänderungen zwischen Erstansicht und Buchung. Der vorherige Build bestätigt den überholten Preis. Der aktuelle Dienst weist alle drei Änderungen über die föderierte Schnittstelle mit HTTP 412 zurück.
- Der Integrationstest bestätigt nach dem Preiswechsel auch den Lagerbestand, die Kapazität und die Wiederholung der ursprünglichen Anfrage. SQLite berechnet unabhängig den Betrag des bestätigten Auftrags.
- Der Browserablauf ändert den Werkstattpreis bei geöffnetem Reservierungsdialog und prüft den Konflikthinweis, den erneuten Gesamtpreis und den Bestandsabgang nach ausdrücklicher Bestätigung.
- Der erste vollständige Browsertest deckte nach einer Direktbuchung einen zweiten Aufruf im Formular-Handler auf. Nach der Korrektur bestand der gesamte Ablauf, einschließlich der Einzelbuchung und des Neuladens mit einer zuvor abgelehnten Anfrage.
- Das Distributionspaket `2026-12-29-bestellfreigabe` hat den Reservierungsintegrationstest bestanden. Beide Demos laufen mit diesem Paket. Die Live-Abnahme hat die Vertragsfelder in beiden APIs, den Gesamtpreis im gebauten Frontend sowie drei Lager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe bestätigt.
