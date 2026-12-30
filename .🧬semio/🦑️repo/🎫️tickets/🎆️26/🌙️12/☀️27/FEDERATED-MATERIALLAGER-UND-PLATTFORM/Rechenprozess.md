# Rechenprozesse in der Plattform

Der Prozessadapter liest Fortschritt und Ergebnis als einzelne JSON-Nachrichten. Er erhält UTF-8-Zeichen über die Grenzen von Datenblöcken hinweg. Eine unlesbare Nachricht, ein doppeltes Ergebnis oder eine Ausgabe über der Vertragsgrenze beendet den betreffenden Rechenprozess. Der Plattformprozess bleibt erreichbar.

Die Plattform hält einen belegten Rechenplatz bis zum Schließen des Kindprozesses. Ein Abbruch der HTTP-Verbindung erreicht den Rechenprozess über das Abbruchsignal. Nach dem Aufrufende oder nach Überschreitung der Laufzeitgrenze steht der Platz wieder zur Verfügung.

`tests/engine-transport.mjs` vergleicht die gültigen Nachrichten mit dem Vertrag über Ajv. Der Test startet echte Node-Kindprozesse für geteilte UTF-8-Zeichen, fehlerhafte Nachrichten, Prozessfehler, Ausgabegrenze, Zeitlimit und Abbruch. `tests/wfc-rezept.mjs` prüft über HTTP, dass der neue Adapter mit der bereits betriebenen nativen Engine ein WFC-Rezept berechnet. Der Test mit der neuen nativen Engine folgt im Distributionspaket.
