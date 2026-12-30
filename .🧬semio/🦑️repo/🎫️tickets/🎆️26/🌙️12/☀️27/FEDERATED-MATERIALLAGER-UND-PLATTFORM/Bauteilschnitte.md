# Parametrische Bauteilschnitte

Die interaktive 3D-Detailansicht und der Typologiegenerator können ein Einzelbauteil senkrecht zu seiner lokalen X-, Y- oder Z-Achse schneiden. Der Regler setzt die Ebene zwischen 5 und 95 Prozent des Nennmaßes. Die Vorschau hält die zuletzt berechnete Ansicht sichtbar, bis der neue Schnitt bereitsteht. Der Regler lässt sich per Tastatur bedienen. Die normale Materialauswahl funktioniert auch im Schnitt.

Die Geometrie-API veröffentlicht den Vertrag unter `geometrySection` in `/api/info`. Ein Mesh-Abruf für ein Einzelbauteil akzeptiert das optionale Objekt `section` mit Achse und Position. OpenCascade schneidet die Volumenkörper vor der Triangulierung. Die Schnittflächen sind geschlossen und behalten die Stoffgruppen der betreffenden Körper. STEP-, BREP- und STL-Downloads liefern das vollständige Bauteil.

Die erste Sammeloperation pro Material erzeugte einen ungültigen Körper am Mittelstoß eines Fensters. Die korrigierte Schnittoperation bearbeitet jeden BRep-Körper einzeln und gruppiert dessen resultierende Volumenkörper anschließend für die Darstellung nach Material.

Die Testfälle in `tests/schnitt.json` prüfen Nennmaße, das analytische Halbvolumen einer Hohlplatte und die verbleibenden Materialgruppen einer Sandwichfassadenplatte. Der Three.js-Vergleich umfasst alle 14 Standardtypologien entlang jeder lokalen Achse.

Der Pakettest `20261229T230920924Z-87750-6u8km9` bestätigte alle 42 Schnitte. Der Browserlauf `20261229T230943979Z-88604-ws1xg1` prüfte Achsenwahl, Tastaturbedienung und Rückkehr zum Vollmodell. Der getrennte Betrieb mit einem Lager und zwei Plattformprozessen ist im Lauf `20261229T231034116Z-90024-ucyndo` geprüft. Die Live-Abnahme `20261229T231138794Z-91642-1gvoj9` bestätigte die Geometrie-API und das Schnittergebnis für die Hohlplatte aus Berlin. Die Bildprüfung `20261229T231138802Z-91641-jb9q1h` bestätigte bei beiden Demos auch die sichtbare Prozentanzeige direkt neben dem Schieberegler.

- [Materiallager-Demo · Berlin](http://127.0.0.1:4381/)
- [Plattform-Demo](http://127.0.0.1:4380/)
