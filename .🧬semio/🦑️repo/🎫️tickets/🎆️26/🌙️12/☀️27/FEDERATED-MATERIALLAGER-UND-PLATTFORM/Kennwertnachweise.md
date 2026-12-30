# Kennwertnachweise zwischen Lager und Entwurf

Betreibende können U-Wert, Elastizitätsmodul, Biegetragfähigkeit und Emissionskennwerte je Position mit gesicherter, hergeleiteter oder geschätzter Herkunft revidieren. Der Nachweis nennt Quelle und optional Dokument mit Fundstelle. Das Ereignis führt den vorherigen und den neuen Wert. Das Materiallager weist Änderungen auf Grundlage einer veralteten Revision zurück.

Die Plattform speichert die Originalwerte, die Provenienz und die optional abgeleiteten Werte für die jeweilige Entwurfsvariante. Der Editor und die Stückliste zeigen aktuellere Kennwertrevisionen an. Das Dokument kann direkt im Editor geöffnet werden, solange das Lager die Position freigibt. Nach Übernahme eines aktuelleren Lagerstands muss die Vorprüfung neu berechnet werden. Frühere Entwurfsrevisionen behalten ihre Kennwerte und Quellen.

## Abnahme

- `tests/kennwerte.mjs` prüft den Lagerzugang, ungültige Fundstellen, Revisionskonflikte, unveränderte historische Entwürfe, eine Kopie auf Basis des alten Nachweises und aktualisierte Statik- und Energieergebnisse. SQLite prüft die gespeicherten Quellen und den Wärmeverlustkoeffizienten `UA` aus U-Wert und Fläche.
- `tests/browser.mjs` revidiert einen Kennwert im Materiallager und übernimmt den aktuellen Lagerstand im Editor. Der Browser öffnet den im neuen Nachweis zitierten Prüfbericht direkt aus dem Entwurf und prüft nach dem Speichern beide Revisionsnummern.

Der Browsertest, der Aufmaßtest und der Stücklistentest waren erfolgreich. Der Kennwerttest bestand gegen den Quellstand und das eigenständige Paket. Die Live-Abnahme bestätigte die Kennwertrevisionen im API-Vertrag, drei Materiallager, 36 Bauteilpositionen und sechs geprüfte Vorentwürfe.
