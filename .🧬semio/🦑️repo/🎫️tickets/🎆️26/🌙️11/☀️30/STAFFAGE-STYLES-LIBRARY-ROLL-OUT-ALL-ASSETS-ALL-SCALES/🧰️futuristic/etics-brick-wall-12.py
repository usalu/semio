"""🧊 Masonry panel with a slim insulation layer"""
from plant_studio import Plant
s=Plant("etics-brick-wall-12","solid-brick","mineral-wool","🧱️components")
s.cut("""
crystal root masonry H|0 .38 0 1 -.50 .50 .024 .14|0 .38 0 1 -.50 .50 .032 .14|0 .38 0 1 -.50 .50 .041 .14|0 .38 0 1 -.50 .50 .053 .14
crystal root lower-board L|.38 .508 0 .428 -.5 .5 .018 .17|.38 .508 0 .428 -.5 .5 .022 .17|.38 .508 0 .428 -.5 .5 .027 .17|.38 .508 0 .428 -.5 .5 .032 .17
crystal root upper-board D|.38 .508 .428 1 -.5 .5 .02 .17|.38 .508 .428 1 -.5 .5 .025 .17|.38 .508 .428 1 -.5 .5 .032 .17|.38 .508 .428 1 -.5 .5 .039 .17
crystal root render V@mineral-render|.508 .53 0 1 -.5 .5 .007 .14|.508 .53 0 1 -.5 .5 .007 .14|.508 .53 0 1 -.5 .5 .007 .14|.508 .53 0 1 -.5 .5 .007 .14
sail root tie C@etics-anchor|-.502 -.496 .32 .54 .51 .54 .51 .558 .325 .558|-.502 -.496 .32 .54 .51 .54 .51 .558 .325 .558|-.501 -.496 .32 .54 .51 .54 .51 .558 .325 .558|-
sail root bed-joint D|-.5 -.491 .018 .328 .357 .328 .374 .342 .035 .342|-.5 -.491 .018 .328 .357 .328 .374 .342 .035 .342|-.5 -.491 .018 .328 .357 .328 .374 .342 .035 .342|-.5 -.491 .018 .328 .357 .328 .374 .342 .035 .342
""")
s.finish(["Masonry panel with a slim insulation layer","Mauerwerksplatte mit schlanker Dämmschicht","Thin outer finish across two sections of mineral wool","Dünne Außenschicht über zwei Mineralwollfeldern"],[["Visible plate tie and bed joint","Sichtbarer Plattendübel und Lagerfuge","Mortar pores","Mörtelporen"],["Wider masonry chamfer","Breitere Mauerwerksfase","Anchor head marks","Dübelkopfmarken"],["Broader mineral wool wedges","Breitere Dämmkeile","Grain marks","Kornmarken"],["Two-course insulation profile","Zweifeldriges Dämmprofil","Anchor tie","Plattendübel"]])
