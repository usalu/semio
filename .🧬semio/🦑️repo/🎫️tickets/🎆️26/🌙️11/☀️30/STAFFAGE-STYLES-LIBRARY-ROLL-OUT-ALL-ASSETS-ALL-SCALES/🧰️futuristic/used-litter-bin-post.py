"""🧊 A hooded street bin hangs from a narrow post and pivoting carrier."""
from plant_studio import Plant
s=Plant("used-litter-bin-post","zinc-weathered","steel-rusted","🪑️objects")
s.cut("""
crystal footing base D@concrete-weathered|-.15 .15 -.60 0 -.15 .15 .018 .17|-.146 .15 -.60 0 -.15 .15 .024 .17|-.15 .15 -.60 0 -.15 .15 .030 .17|-.15 .15 -.60 0 -.15 .15 .039 .17
turn post post H|1 0 .030 1.66 .030 1.715 .026|1 0 .030 1.66 .030 1.715 .027|1 0 .030 1.66 .030 1.715 .03|1 0 .030 1.66 .030 1.715 .032
sail carrier carrier L|-.021 .021 .029 .41 .455 .41 .455 .955 .416 .955 .416 .46 .029 .46|-.021 .021 .029 .41 .455 .41 .455 .955 .416 .955 .416 .46 .029 .46|-.021 .021 .029 .41 .455 .41 .455 .955 .416 .955 .416 .46 .029 .46|-.021 .021 .029 .41 .455 .41 .455 .955 .416 .955 .416 .46 .029 .46
turn liner-body bin H|1 0 .141 .035 .154 .48 .17 .535 .175 .561 .165|1 0 .141 .035 .154 .48 .17 .535 .175 .561 .169|1 0 .141 .035 .154 .48 .17 .535 .175 .561 .172|1 0 .141 .035 .154 .48 .17 .535 .175 .561 .175
turn liner-body rim C|1 .524 .166 .531 .179 .555 .18 .565 .167|1 .524 .166 .531 .179 .555 .18 .565 .17|1 .524 .166 .531 .179 .555 .18 .565 .173|1 .524 .166 .531 .179 .555 .18 .565 .175
sail hood canopy O|-.215 .215 .020 1.13 .064 1.209 .213 1.28 .277 1.28 .465 1.174 .465 1.134 .261 1.234 .22 1.234 .067 1.159|-.215 .215 .020 1.13 .064 1.209 .213 1.28 .277 1.28 .465 1.174 .465 1.134 .261 1.234 .22 1.234 .067 1.159|-.215 .215 .020 1.13 .064 1.209 .213 1.28 .277 1.28 .465 1.174 .465 1.134 .261 1.234 .22 1.234 .067 1.159|-.215 .215 .020 1.13 .064 1.209 .213 1.28 .277 1.28 .465 1.174 .465 1.134 .261 1.234 .22 1.234 .067 1.159
crystal litter litter L@paperboard|.175 .325 .467 .536 -.07 .07 .015 .17|.175 .325 .467 .536 -.07 .07 .018 .17|.175 .325 .467 .536 -.07 .07 .023 .17|.175 .325 .467 .536 -.07 .07 .029 .17
""")
s.finish(["A hooded street bin hangs from a narrow post and pivoting carrier.","Ein überdachter Straßenkorb hängt an einem schmalen Pfosten mit Schwenkträger.","A clear disposal opening separates the conical liner and shallow canopy.","Eine freie Einwurföffnung trennt den konischen Einsatz von der flachen Haube."],[["Pivoting basket and rim","Schwenkkorb und Rand","Rivet heads","Nietköpfe"],["Raised canopy","Erhöhte Haube","Perforations","Lochung"],["Post and carrier","Pfosten und Träger","Surface pits","Oberflächennarben"],["Covered street bin","Überdachter Straßenkorb","Small litter","Kleiner Abfall"]])
