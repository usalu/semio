"""🖋️ The inverted oak coffee table rests on a felt pad atop a steel-legged depot table."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['veneered-chipboard', 'oak-solid', 'melamine-chipboard', 'powder-coated-steel', 'felt-blanket', 'glide-plastic']
NOTES=text(*["The inverted oak coffee table rests on a felt pad atop a steel-legged depot table.","Der umgedrehte Eichentisch liegt auf Filz auf dem stahlbeinigen Lagertisch."])
DECISIONS=bilingual_decisions([["Felt folds, glide caps and a chipped apron.","Filzfalten, Gleiter und beschädigte Kante."],["Glides and an open oak shelf.","Gleiter und offener Eichenboden."],["Two tables share a resting plane.","Zwei Tische teilen eine Auflage."],["Inverted feet and the shelf remain legible.","Umgedrehte Füße und Ablage bleiben lesbar."]],["The inverted oak coffee table rests on a felt pad atop a steel-legged depot table.","Der umgedrehte Eichentisch liegt auf Filz auf dem stahlbeinigen Lagertisch."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all depot depot-table W y/12 2 0,709,0,400,600 0,746,0,400,600
all pad blanket K y/12 4 0,746,0,360,575 0,752,0,360,575
all top table W y/12 0 0,752,0,300,550 0,777,0,300,550
all shelf shelf W y/12 0 0,1068,0,260,509 0,1088,0,260,509
all metal-00 depot-table K y/12 3 -360,0,-560,16,16 -360,714,-560,16,16
all oak-00 frame W y/6 1 -247.68,777,-497.28,29,30 -247.68,1199,-497.28,22,22
50/100 glide-00 frame K y/12 5 -247.68,1197,-497.28,22,22 -247.68,1202,-497.28,22,22
all metal-01 depot-table K y/12 3 -360,0,560,16,16 -360,714,560,16,16
all oak-01 frame W y/6 1 -247.68,777,497.28,29,30 -247.68,1199,497.28,22,22
50/100 glide-01 frame K y/12 5 -247.68,1197,497.28,22,22 -247.68,1202,497.28,22,22
all metal-10 depot-table K y/12 3 360,0,-560,16,16 360,714,-560,16,16
all oak-10 frame W y/6 1 247.68,777,-497.28,29,30 247.68,1199,-497.28,22,22
50/100 glide-10 frame K y/12 5 247.68,1197,-497.28,22,22 247.68,1202,-497.28,22,22
all metal-11 depot-table K y/12 3 360,0,560,16,16 360,714,560,16,16
all oak-11 frame W y/6 1 247.68,777,497.28,29,30 247.68,1199,497.28,22,22
50/100 glide-11 frame K y/12 5 247.68,1197,497.28,22,22 247.68,1202,497.28,22,22
50/100/200 shelf-front shelf K y/12 1 255.5,1065,0,4.5,500 255.5,1072,0,4.5,500
50 nick table K y/12 0 282,752,540.5,13,9.5 282,765,540.5,13,9.5
"""
def draw(a,s):
    plates(Kit("used-coffee-table",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-coffee-table",None,m),s,M,PLATES)
