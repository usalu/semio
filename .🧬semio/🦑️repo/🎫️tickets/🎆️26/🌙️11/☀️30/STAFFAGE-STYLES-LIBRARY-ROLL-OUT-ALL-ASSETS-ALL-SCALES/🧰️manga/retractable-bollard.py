"""🖋️ A rising steel cylinder slides out of a sectioned sleeve beside its hydraulic pack."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-grey', 'retro-film', 'pc-amber', 'cast-iron-frame', 'steel-sleeve', 'steel-hyd']
NOTES=text(*["A rising steel cylinder slides out of a sectioned sleeve beside its hydraulic pack.","Ein Stahlzylinder fährt aus einer geschnittenen Hülse neben dem Hydraulikaggregat."])
DECISIONS=bilingual_decisions([["Reflective rings, beacon, hoses and pump cap.","Reflexringe, Leuchte, Leitungen und Pumpenkappe."],["Hydraulic piston and shaft bands.","Hydraulikkolben und Schaftbänder."],["Sleeve, lifting rod and head.","Hülse, Hubstange und Kopf."],["Raised post and buried housing remain distinct.","Hochgefahrener Pfosten und unterirdisches Gehäuse bleiben getrennt."]],["A rising steel cylinder slides out of a sectioned sleeve beside its hydraulic pack.","Ein Stahlzylinder fährt aus einer geschnittenen Hülse neben dem Hydraulikaggregat."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bottom sleeve W y/12 4 0,-1250,0,150,147 0,-1229,0,150,147
all wall-0 sleeve W y/12 4 -142,-1234,0,9,145 -142,-12,0,9,145
all wall-1 sleeve W y/12 4 142,-1234,0,9,145 142,-12,0,9,145
all collar sleeve K y/2 3 0,-17,0,200,200 0,10,0,200,200 0,23,0,162,162
all ram hydraulic K y/2 5 0,-1242,0,54,54 0,-672,0,54,54
all piston hydraulic W y/2 5 0,-679,0,32,32 0,-270,0,32,32
all power sleeve W y/7 5 261.5,-940,0,98.5,84 261.5,-711,0,98.5,84
all pipe sleeve K y/12 5 154.5,-893,0,19.5,13 154.5,-875,0,19.5,13
all shaft shaft W y/2 0 0,-1150,0,92,92 0,-1123,0,100,100 0,-11,0,100,100 0,0,0,94,94
all band shaft K y/2 1 0,-142,0,101,101 0,-105,0,101,101
50/100/200 light shaft W y/2 2 0,-89,0,101,101 0,-72,0,101,101
50/100 pump-cap sleeve K y/2 5 267,-714,0,30,30 267,-694,0,26,26
50 hose sleeve K y/12 5 191,-782,-34,47,4 191,-772,-34,47,4
"""
def draw(a,s):
    plates(Kit("retractable-bollard",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("retractable-bollard",None,m),s,M,PLATES)
