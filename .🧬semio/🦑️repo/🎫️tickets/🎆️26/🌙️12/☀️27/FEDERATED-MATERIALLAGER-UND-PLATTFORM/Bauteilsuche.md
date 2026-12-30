# Föderierte Bauteilsuche

Oberfläche und Suche über HTTP verwenden denselben Vertrag. Freitext, Typologie, Lager, Rabattstatus, Datum, verfügbare Stückzahl, Stückpreis, Nachbearbeitung und Mindestmaße lassen sich kombinieren. Bei einer Nachbearbeitung zählt der sofort buchbare Umfang der Leistung. Die drei Mindestmaße prüfen die Untergrenze der gemeldeten Maßspanne für die jeweiligen Typologieparameter. Die Karte übernimmt die Suchauswahl.

## Abnahme

- `tests/suche.mjs` vergleicht eine kombinierte Abfrage mit einer unabhängigen SQLite-Abfrage. Der Test umfasst inaktive und offline gespeicherte Angebote, Stückpreis, datierte Verfügbarkeit, Stückzahl und Kapazität einer Leistung. Ein tatsächliches Lager und eine separate Plattform prüfen API und Zugangsgrenze.
- `tests/browser.mjs` prüft die Suche mehrerer Begriffe, Kombinationen aus Preis und Menge, das Zurücksetzen der Zusatzfilter und das Verhalten der Karte.

Der Browsertest und der eigenständige Build waren erfolgreich. Der Katalogtest bestand gegen den Quellstand und das Paket. Beim Lagerausfall blieb die gespeicherte Position in der Textsuche sichtbar. Die Abfrage mit Mindeststückzahl schloss sie während des Ausfalls aus. Die Live-Abnahme fand mit kombinierter Typologie-, Text-, Stückzahl- und Preissuche genau die Position **Atelier** in Berlin.
