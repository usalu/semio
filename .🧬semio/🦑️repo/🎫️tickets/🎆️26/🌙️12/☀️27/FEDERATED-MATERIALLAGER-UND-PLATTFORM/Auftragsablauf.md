# Vorbereitung, Abholung und Übergabe

Das Materiallager führt den Auftrag von der Reservierung über die Vorbereitung zur Abholbereitschaft und Übergabe. Status, Zeit und Hinweise stehen in einem dauerhaften Verlauf. Die Plattform speichert den zuletzt bestätigten Stand. Die beiden Frontends zeigen offene und abgeschlossene Aufträge. Auf neuere Statusmeldungen prüft das Frontend, solange die Auftragsseite sichtbar ist.

Der Lagerdienst prüft die Revision und den erlaubten Statuswechsel. Abholbereitschaft und Übergabe setzen den Ausbau voraus. Bei Abholbereitschaft wird die Nachbearbeitungskapazität wieder frei. Erfordert ein Auftrag weitere Bearbeitung, wird er erneut auf die Kapazität angerechnet. Nach Übergabe bleibt die Stückzahl im Bestand ausgebucht und wird in der Entwurfsstückliste als geliefert angerechnet. Eine Freigabe gibt die Stückzahl in den Bestand zurück und erhält den vollständigen Lagerverlauf.

## Abnahme

- `tests/auftraege.mjs` prüft erlaubte und unerlaubte Übergänge, wiederholte Übermittlung, Schutz zwischen Plattformen sowie zwischen den Entwerfenden einer Plattform, Kapazitäts- und Bestandsbilanz und die Wiederaufnahme nach einem Ausfall. SQLite prüft die Zahl der gespeicherten Übergänge unabhängig.
- `tests/browser.mjs` reserviert ein Bauteil in der Plattform, bereitet es im Materiallager vor und bucht dessen Übergabe. Die Plattform zeigt den abgeschlossenen Auftrag nach dem Abruf im Hintergrund.

Der Browsertest war erfolgreich. Der API-Test bestand gegen den Quellstand und das eigenständige Paket. Versandwiederholung, Leistungsbuchung und Stückliste wurden ebenfalls geprüft. Die Live-Abnahme bestätigte die Bereitstellung des Auftragsvertrags in beiden Anwendungen. In den laufenden Demos zeigt der fiktive Auftrag **Altbau Moabit** im Materiallager Berlin und im Plattformprofil **Mira Engel** die Abholbereitschaft mit Verlauf.
