# Lagerverbindungen und zuletzt bestätigter Bestand

Eine Suche für ein einzelnes Materiallager stößt nur dessen Synchronisation an. Mehrere gleichzeitige Aufrufe teilen die laufende Abfrage je Lager. Bei einer lagerübergreifenden Suche können die Lager unabhängig antworten und ihre zuletzt bestätigten Bestände aktualisieren.

Entdecken nennt ausgefallene Lager mit dem Datum der letzten erfolgreichen Abfrage. Ist ein Lager erstmals offline, wird der fehlende Bestand ausdrücklich angezeigt. Beim erneuten Prüfen bleiben Such- und Kartenfilter erhalten. Gespeicherte Positionen lassen sich wiederfinden und für einen Entwurf vormerken. Sie zählen während eines Ausfalls als unverfügbar. Die Bestätigung einer Reservierung bleibt beim Lager.

## Abnahme

- `tests/verbund.json` beschreibt einen laufenden Abruf, ein unerreichbares Lager ohne vorherigen Katalogstand, seine Rückkehr und einen späteren Ausfall.
- `tests/verbund.mjs` simuliert den Ausfall über einen HTTP-Proxy. Der alte Build wartet bei der Suche im erreichbaren Lager auf den Timeout der übrigen Lager. Der neue Build liefert den Katalog des erreichbaren Lagers, während der andere Abruf noch läuft. SQLite zählt die nach dem Ausfall verfügbaren Mengen unabhängig nach.
- `tests/browser.mjs` prüft das Offline-Signal, den sichtbaren Zeitstempel, die ausgeblendete Reservierung und die erneute Abfrage nach der Wiederaufnahme des zweiten Demo-Lagers.
- Der vollständige Browsertest und der Ausfalltest gegen das gebaute Distributionspaket waren erfolgreich. Die Live-Abnahme des Pakets `2026-12-29-lagerverbindungen` hat die Suche für ein einzelnes Lager und dessen Zeitstempel sowie beide Frontends, drei Lager, 36 Positionen und sechs geprüfte Vorentwürfe bestätigt.
