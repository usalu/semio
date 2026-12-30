# Lagerprojektion

Das Lager spielt beim Start die SQLite-Ereignisse in ihrer gespeicherten Reihenfolge ab. Nach jedem erfolgreichen Schreibvorgang übernimmt es das neue Ereignis in die Projektion. Bestand, Aufträge, Nachrichten und Dateien lesen denselben Stand. Eine Antwort mit Dokumentmetadaten arbeitet auf einer eigenen Darstellung und verändert die Projektion nicht.

`tests/lagerprojektion.mjs` vergleicht jeden Zwischenschritt mit dem Neustart aus denselben Ereignissen und prüft die verfügbaren, reservierten und abgeholten Mengen mit einer unabhängigen SQLite-Abfrage. Die gespeicherten Zwischensichten bleiben nach weiteren Buchungen, Antworten und Dateianhängen unverändert. Die Integrationstests für Mengenabgleich, Zustellung nach einem verlorenen Beleg und Dateitransfer sind bestanden.

Ein lokaler Vergleich mit 500 Positionen und 20.500 Ereignissen benötigte für 20 Zugriffe mit vollständigem Neuaufbau ungefähr 49 ms. Die wiederholten Zugriffe auf die bereits berechnete Projektion lagen unter einer Millisekunde. Gemessen wurde die Projektion im Node-Prozess ohne HTTP-Übertragung und Serialisierung.
