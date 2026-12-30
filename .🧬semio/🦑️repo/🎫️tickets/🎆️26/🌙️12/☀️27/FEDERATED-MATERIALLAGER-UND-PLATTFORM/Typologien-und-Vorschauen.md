# Parametrische Typologien und 3D-Vorschauen

Der Katalog enthält jetzt 14 Typologien. Neu sind Spannbeton-Hohlplatten, Stahlbetonunterzüge, Brettschichtholzträger, Brettsperrholzwände, Ziegelmauerwerkswände, Stahlhohlprofile, Trapezbleche und Beton-Sandwichfassadenplatten.

Die Generatoren bilden Hohlkammern, Bewehrung, Lamellen, Holzlagen, Mauerwerksverband und Fugen, Profilwände und Bohrungen, Blechfalze sowie Fassadenschichten als BRep-Körper ab. Die Ersttypologien verwenden dieselbe Darstellung. Verglasung, Dichtung und Abstandhalter sowie Holz, Beton, Stahl, Dämmung und Beschläge haben jeweils eigene Oberflächen. In der 3D-Detailansicht kann ein Material einzeln sichtbar gemacht werden. Die Auswahl verändert weder das Bauteil noch seinen CAD-Export.

Achsen, Wiederholrichtung, Bauteilrolle, Öffnungen und Querschnitt folgen derselben Typologiedefinition. Decken und Träger gehen entsprechend ihrer Rolle in den Lastabtrag ein. Schichtenwände mit Öffnungen gehen in die Hüllflächenbilanz ein. Die dargestellten Modelle sind fiktive Bestandsbeispiele.

Die Demodaten ergänzen die drei vorhandenen Lager um acht Bestandspositionen. Die bestehenden Positionen und Vorentwürfe behalten ihre Kennungen. Die Bestandsprobe mit Kopien der laufenden Datenbanken hat 44 Positionen, 14 Typologien, drei Profile und sechs geprüfte Vorentwürfe wiederhergestellt. Ein zweiter Start erzeugt keine doppelten Positionen.

`tests/typologien-detailliert.mjs` prüft die Materialgruppen aller 14 Typologien, die geschlossenen Körper der acht neuen Familien im STEP-Umlauf und ihre Abmessungen mit Three.js. Analytische Volumina für Hohlplatte und Trapezblech sowie eine geänderte Profilvariante ergänzen die Prüfung.

Der native WFC-Build endete erfolgreich. Die erste Paketautomatik suchte die Engine in einem Protokoll, das die Compiler-Artefaktzeile nur im Terminal ausgab. Die Paketierung liest jetzt den vollständigen Build-Beleg und prüft dessen Prüfsumme sowie die Prüfsumme der ausgewiesenen Engine.

Die lokale Freigabe `2026-12-29-bauteiltypologien` ist auf beiden Demo-Oberflächen aktiv. Die Live-Abnahme `20261229T225651028Z-64449-q9u2fx` bestätigte 44 Positionen, 14 Typologien, drei Lager, drei Entwerfende und sechs geprüfte Vorentwürfe. Für alle acht neuen Typologien wurden geschlossene Körper mit Materialgruppen über die Geometrie-API geprüft.

Der Chromium-Test `20261229T225516355Z-61382-2ra3mw` prüfte die Materialauswahl mit einem Pixelvergleich an der Brettsperrholzwand sowie die anschließenden Lager- und Plattformabläufe. Der Integrationslauf `20261229T225345950Z-58743-gvl4d5` testete neue Typologien über Föderation, WFC, Platzierung, Lastabtrag, FEM, Energie, Nesting und STEP-Export. Der Prozesslauf `20261229T225440630Z-60239-3s0grj` prüfte ein Lager mit zwei unabhängig gestarteten Plattformen.

- [Materiallager-Demo · Berlin](http://127.0.0.1:4381/)
- [Plattform-Demo](http://127.0.0.1:4380/)
