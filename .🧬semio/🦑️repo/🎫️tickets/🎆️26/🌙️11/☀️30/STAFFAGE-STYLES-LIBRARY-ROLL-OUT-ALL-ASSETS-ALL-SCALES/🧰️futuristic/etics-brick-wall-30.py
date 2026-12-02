"""🧊 Masonry panel with a deep staggered insulation layer"""
from plant_studio import Plant
s=Plant("etics-brick-wall-30","solid-brick","mineral-wool","🧱️components")
s.cut("""
crystal root load-leaf H|0 .38 0 1 -.5 .5 .028 .17|0 .38 0 1 -.5 .5 .037 .17|0 .38 0 1 -.5 .5 .046 .17|0 .38 0 1 -.5 .5 .058 .17
crystal root insulation-l L|.38 .688 0 .595 -.50 -.056 .026 .16|.38 .688 0 .595 -.50 -.056 .033 .16|.38 .688 0 .595 -.50 -.056 .04 .16|.38 .688 0 .595 -.50 -.056 .05 .16
crystal root insulation-r D|.38 .688 0 .595 -.056 .5 .025 .16|.38 .688 0 .595 -.056 .5 .031 .16|.38 .688 0 .595 -.056 .5 .039 .16|.38 .688 0 .595 -.056 .5 .049 .16
crystal root header-board L|.38 .688 .595 1 -.5 .5 .022 .17|.38 .688 .595 1 -.5 .5 .03 .17|.38 .688 .595 1 -.5 .5 .038 .17|.38 .688 .595 1 -.5 .5 .046 .17
crystal root finish V@mineral-render|.688 .710 0 1 -.5 .5 .007 .15|.688 .710 0 1 -.5 .5 .007 .15|.688 .710 0 1 -.5 .5 .007 .15|.688 .710 0 1 -.5 .5 .007 .15
sail root lamination C|.494 .5 .396 .586 .666 .586 .681 .607 .415 .607|.494 .5 .396 .586 .666 .586 .681 .607 .415 .607|.494 .5 .396 .586 .666 .586 .681 .607 .415 .607|.494 .5 .396 .586 .666 .586 .681 .607 .415 .607
""")
s.finish(["Masonry panel with a deep staggered insulation layer","Mauerwerksplatte mit tiefer versetzter Dämmschicht","Deep split lower boards and a full upper course against the masonry","Tiefe geteilte Unterplatten und oberer Verband am Mauerwerk"],[["Three insulation blocks","Drei Dämmblöcke","Render grain","Putzkörnung"],["Visible staggered joint","Sichtbare versetzte Fuge","Anchor impressions","Dübelabdrücke"],["Wide board chamfers","Breite Plattenfasen","Mortar tooling","Fugenprägung"],["Broad facing planes","Breite Deckflächen","Fixing marks","Befestigungsmarken"]])
