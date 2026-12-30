# Integration in semio

| Bereich | Umsetzung |
| --- | --- |
| Puzzle 3D | Posenmathematik des Plugins, separat wählbare Ports an beiden Teilen und sechs Verbindungsparameter |
| WFC | Solver-Crate des Plugins mit gemeinsamen Bestandskontingenten, Fixierungen, Nachbarschaftsregeln und optionalem Maßabgleich an den Ports. Vorschläge lassen sich prüfen und als verbundene Anordnung übernehmen |
| Nest | Räumliche Engine des Plugins mit triangulierten OpenCascade-Körpern, Schwerkraft und Auflageregel |
| FEM 3D | Framework-Crates für Rahmenelemente, Lastkombinationen und Knicken |
| Energy | Zonenluft- und Ideal-HVAC-Crates, 8760 Stunden |
| GIS | Projektion und Kachelvorlage des GIS-Plugins |
| Typologien | OpenCascade-Volumenkörper mit Export als STEP, BREP und STL |

Die Module laufen als gemeinsames natives Programm `mit-bestand-engine` hinter der Plattform. Die semio-Fenster der Plugins sind nicht eingebettet. Der Entwurfseditor ist eine eigene Oberfläche auf denselben Rechenkernen.

## Änderung an einem gemeinsamen Modul

Die räumliche Nest-Engine brach ab, wenn ein Rundungsfehler die obere Grenze eines Freiraums unter die untere schob (`clamp`, min 3,6 und max 3,5999999999999996). Behoben in `🧊️spatial/📍️place`, abgesichert durch den Testfall `🪚️rounding`. Alle 42 Tests der Crate bestehen.
