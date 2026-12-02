"""🪑 A low concrete block carries three recessed-ended timber seat battens."""
from plant_studio import Plant
s=Plant("used-concrete-bench-block","concrete-weathered","robinia-greyed","🛋️furniture")
s.cut("""
crystal block monolith H|0 2.002 0 .405 -.252 .25 .047 .13|0 2.002 0 .406 -.252 .25 .056 .16|0 2.002 0 .407 -.252 .25 .067 .19|0 2.002 0 .408 -.252 .25 .08 .22
crystal battens near-batten L|.20 1.80 .405 .450 -.224 -.09 .012 .12|.20 1.80 .401 .450 -.224 -.09 .016 .16|.20 1.80 .395 .450 -.224 -.09 .022 .19|.20 1.80 .385 .450 -.224 -.09 .03 .23
crystal battens middle-batten C|.20 1.80 .405 .450 -.073 .069 .012 .12|.20 1.80 .401 .450 -.073 .069 .016 .16|.20 1.80 .395 .450 -.073 .069 .022 .19|.20 1.80 .385 .450 -.073 .069 .03 .23
crystal battens far-batten L|.20 1.80 .405 .450 .087 .224 .012 .12|.20 1.80 .401 .450 .087 .224 .016 .16|.20 1.80 .395 .450 .087 .224 .022 .19|.20 1.80 .385 .450 .087 .224 .03 .23
crystal block corner-scar O@algae-biofilm|.042 .262 .047 .089 -.254 -.244 .012 .12|.04 .27 .047 .094 -.254 -.244 .016 .16|.038 .28 .047 .103 -.254 -.244 .02 .19|-
""")
s.finish(["A low concrete block carries three recessed-ended timber seat battens.","Ein niedriger Betonblock trägt drei zurückgesetzte Sitzleisten aus Holz.","The long solid base projects beyond the narrow timber overlay at both ends.","Der lange massive Sockel ragt an beiden Enden über die schmale Holzauflage hinaus."],[["Three slats and stained corner","Drei Latten und verfärbte Ecke","Aggregate grains","Gesteinskörner"],["Timber overlay above bevel","Holzauflage über Fase","Bolt caps","Schraubenkappen"],["Long cropped seat and solid base","Verkürzte Sitzauflage und massiver Fuß","Surface chips","Abplatzungen"],["Low single block with bright crest","Niedriger Einzelblock mit heller Krone","Patina","Patina"]])
