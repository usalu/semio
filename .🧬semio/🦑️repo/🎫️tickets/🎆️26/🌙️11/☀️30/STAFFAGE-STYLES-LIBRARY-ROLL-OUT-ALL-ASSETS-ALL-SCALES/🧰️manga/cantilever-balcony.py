"""🖋️ A slab crosses the insulated wall through a narrow break; a steel post rises at the free edge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete', 'steel', 'mineral-wool', 'render', 'break-module']
NOTES=text(*["A slab crosses the insulated wall through a narrow break; a steel post rises at the free edge.","Eine Platte quert die Dämmung durch einen schmalen Anschluss; am freien Rand steht ein Stahlpfosten."])
DECISIONS=bilingual_decisions([["Connection rods, base plate and anchors.","Anschlussstäbe, Fußplatte und Anker."],["Separated thermal break and upstand.","Getrenntes Dämmelement und Geländerfuß."],["Thin anchored upright at the slab tip.","Schlanker Pfosten am Plattenende."],["Wall stub, projecting slab and rail.","Wandstummel, Kragplatte und Geländer."]],["A slab crosses the insulated wall through a narrow break; a steel post rises at the free edge.","Eine Platte quert die Dämmung durch einen schmalen Anschluss; am freien Rand steht ein Stahlpfosten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all inner-slab slab L y/12 0 -196,0,0,104,500 -196,200,0,104,500
all isolation slab D y/12 4 -46,30,0,46,497 -46,172,0,46,497
all cantilever slab W x/12 0 0,101,0,100,500 1170,101,0,90,500 1500,100,0,80,500
all post-base railing D y/12 1 1380,178,0,66,80 1380,193,0,66,80
all post railing W y/12 1 1380,190,0,19,20 1380,1268,0,19,20
all rail railing K z/2 1 1380,1278,-500,22,22 1380,1278,500,22,22
all knee railing W z/2 1 1380,743,-497,13,13 1380,743,497,13,13
50/100 bolt1334-1 railing K y/5 1 1334,192,-59,6,6 1334,204,-59,6,6
50/100 bolt1427-1 railing K y/5 1 1427,192,-59,6,6 1427,204,-59,6,6
50/100 bolt1334-119 railing K y/5 1 1334,192,59,6,6 1334,204,59,6,6
50/100 bolt1427-119 railing K y/5 1 1427,192,59,6,6 1427,204,59,6,6
50/100 rod1 slab K x/2 1 -142,140,-399,7,7 84,140,-399,7,7
50/100 rod216 slab K x/2 1 -142,140,-184,7,7 84,140,-184,7,7
50/100 rod424 slab K x/2 1 -142,140,24,7,7 84,140,24,7,7
50/100 rod639 slab K x/2 1 -142,140,239,7,7 84,140,239,7,7
50/100 rod821 slab K x/2 1 -142,140,421,7,7 84,140,421,7,7
"""
def draw(a,s):
    plates(Kit("cantilever-balcony",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("cantilever-balcony",None,m),s,M,PLATES)
