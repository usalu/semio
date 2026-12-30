# Mengenabgleich bei bestehender Reservierung

Lagerteams erfassen die aktuell nutzbaren Stücke einer Position, einschließlich der reservierten Stücke, die sich noch am Lager befinden. Die erwartete Zählrevision und der erwartete Stand der bisherigen Übergaben schützen vor gleichzeitigem Überschreiben des Zählstands. Der Zählverlauf zeigt alte und neue Menge und kann einen Änderungsgrund enthalten.

Ein Fehlbestand kann erfasst werden, während Aufträge offen bleiben. Abholbereite Aufträge erhalten Vorrang vor Aufträgen in Vorbereitung und sonstigen Reservierungen. Innerhalb eines Status zählt die Erfassungsreihenfolge. Der Bestand berücksichtigt weiterhin bereits übergebene Stücke. Ohne freie Stücke sind keine weiteren Reservierungen möglich. Ein betroffener Auftrag zeigt den Fehlbestand an und kann nach Wiederherstellung des Bestands weiterbearbeitet werden.

Der allgemeine Katalog zeigt die aktuelle Stückzahl am Lager sowie die freie Menge. Reservierungsdaten werden nur an die zugehörigen Plattformen und Profile übermittelt. Der Entwurf zeigt in seiner Stückliste die Fehlmenge seiner Reservierungen.

## Abnahme

- `tests/mengenabgleich.json` beschreibt einen früh gebuchten Auftrag mit zwei Stücken und einen später abholbereiten Auftrag mit vier Stücken. Von fünf gezählten Stücken bleibt für den ersten Auftrag ein Stück fehlend.
- Das HTTP-Testszenario prüft Berechtigung und Revisionskonflikte, den Schutz bestehender Aufträge, die Sperre zusätzlicher Buchungen und der betroffenen Übergabe, die Erfüllung des gedeckten Auftrags, die Freigabe und ausverkaufte Positionen. SQLite rechnet die verfügbare Menge und den Fehlbestand unabhängig nach.
- Der Browsertest erfasst einen Fehlbestand aus dem Materiallager und überprüft die Meldung in der Reservierungsübersicht der Plattform.
- Im isolierten Test mit dem gebauten Programm wurden zwei Fenster reserviert und anschließend nur ein nutzbares Fenster gezählt. Das Lager zeigte null freie und ein fehlendes Stück. Die Plattform zeigte die Fehlmenge beim selben Auftrag mit seiner unveränderten bestätigten Summe.
- Die bestehende Abnahme zu Vorbereitung, Übergabe und Mandantentrennung war nach der Änderung ebenfalls erfolgreich.
- Der vollständige Browsertest und die Paketprüfung waren erfolgreich. Beide lokalen Demos laufen mit `2026-12-29-lagerzaehlung`. Die Live-Abnahme hat den neuen Betriebsvertrag sowie drei Lager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe bestätigt.
