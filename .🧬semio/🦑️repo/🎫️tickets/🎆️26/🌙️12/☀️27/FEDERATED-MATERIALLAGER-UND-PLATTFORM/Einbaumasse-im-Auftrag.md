# Einbaumaße im Auftrag

Bei einer Entwurfsreservierung bestimmt die Plattform aus der gespeicherten Entwurfsrevision die jeweils größten Einbaumaße der Vorkommen für die reservierte Bestandsposition. Die Maße beschreiben den Bedarf dieser Position im Entwurf. Die Zuordnung einzelner Ausführungsvarianten zu einzelnen Stücken erfolgt gesondert. Das Lager vergleicht die Maße mit seinem Bestand zum Buchungszeitpunkt und bestätigt die Gegenüberstellung. Das Auftragsereignis bewahrt beide Maßsätze. Plattform und Materiallager zeigen die bestätigte Gegenüberstellung auch im abgeschlossenen Auftrag.

Der Vertrag `orderFit` ist über die Info-API beider Dienste abrufbar. Die Plattform sendet die berechneten Maße. Der Entwurfsname und die Entwurfskennung bleiben in der Plattform. Preise, Nachbearbeitungen und Bestandsrevisionen folgen den bestehenden Reservierungsbedingungen. Bei einem Wiederholungsversuch mit demselben Schlüssel kommt derselbe Lagerbeleg zurück.

Der Prozesslauf `20261229T232227402Z-9135-1h72op` startete ein Lager und zwei getrennte Plattformen. Der Reservierungstest `20261229T232227405Z-9138-6ys122` verglich die vergrößerte Einbautiefe eines Fensters mit einer unabhängigen SQLite-Berechnung und prüfte den Beleg in beiden Diensten. Der Ausfalltest `20261229T232325084Z-10688-yvmy2j` prüfte denselben Beleg nach verlorener Lagerantwort, Preisänderung und Plattformneustart. Der Browsertest `20261229T232227460Z-9137-e5fntc` bestätigte die Buchungsansicht, die Plattformreservierung und den abgeschlossenen Lagerauftrag.

Die Browseraufnahme `20261229T232402132Z-11733-ciez1t` zeigt am Moabiter Kastenfenster den Vergleich von 38 cm im Entwurf mit 30 cm im Bestand. Sie verwendete isolierte Demo-Daten. Die laufende Freigabe `2026-12-29-einbaumasse-auftrag` wurde über HTTP mit dem veröffentlichten Vertrag aller vier Dienste geprüft.

- [Materiallager-Demo · Berlin](http://127.0.0.1:4381/)
- [Plattform-Demo](http://127.0.0.1:4380/)
