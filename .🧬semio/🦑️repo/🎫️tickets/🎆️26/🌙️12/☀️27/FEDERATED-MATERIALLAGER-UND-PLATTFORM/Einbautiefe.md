# Maßachsen und Einbautiefe

Maßangaben für stehende Bauteile heißen Breite, Höhe und Dicke. Beim Fenster bezeichnet der dritte Eingabewert die Rahmentiefe. Bauteile mit Längsachse verwenden Länge, Breite und Höhe. Das Typologieschema steuert Erfassung, Eigenschaften, Maßverteilung und Entwurfsparameter. Die Schnittwahl benennt die räumlich wirksame Achse. Bei einem stehenden Bauteil verläuft die örtliche Z-Achse nach oben und die örtliche Y-Achse in die Tiefe.

Die Suche nach maximaler Einbautiefe berücksichtigt stehende Bauteile. Maßgeblich ist die Obergrenze des gemeldeten Tiefenbereichs. Beim Kastenfenster ergibt sie sich aus der doppelten Rahmentiefe plus Kastenabstand. Die BRep-Abmessungen, die Detailansicht und die Suche verwenden dieselbe Berechnung. Die Mindestmaßfilter greifen weiterhin auf die Untergrenzen der jeweils erfassten Maße zu.

Beim Einfügen in den Entwurf bleibt der ursprüngliche Tiefenwert als Teil der Bestandsgrundlage erhalten. Eine ausgedehnte Kastentiefe erscheint in der Vorprüfung gegenüber der gespeicherten Grundlage und in der Stückliste gegenüber dem aktuellen Lagerbestand als Maßüberschreitung.

Die Tests vergleichen Tiefenfilter und Maßüberschreitung mit unabhängig berechneten SQLite-Ergebnissen. Der Föderationstest `20261229T231553120Z-98379-7k0wid` prüfte das vorhandene Kastenfenster aus Moabit mit 29 und 30 cm maximaler Einbautiefe. Der Lauf `20261229T231611263Z-98861-syv1ry` verglich geänderte Kastentiefen in der Entwurfsprüfung und Stückliste. Der Paketlauf `20261229T231553126Z-98381-lfiyxn` bestätigte den Betrieb eines Lagers mit zwei getrennt gestarteten Plattformen.

Der Browserlauf `20261229T231809076Z-2217-7to7qy` bestätigte die Suchgrenze, die Beschriftung der Fenstermaße und die Darstellung der Einbaumaße auf der Suchkarte. Die Live-Abnahme `20261229T231819008Z-2510-j42e3l` bestätigte das Verhalten für den föderierten Bestand und die übrigen Funktionen der laufenden Freigabe `2026-12-29-einbaumasse`. Die Browseraufnahme `20261229T231819008Z-2511-3klh10` prüfte die Kartendarstellung am vorhandenen Kastenfenster `B108`.

- [Materiallager-Demo · Berlin](http://127.0.0.1:4381/)
- [Plattform-Demo](http://127.0.0.1:4380/)
