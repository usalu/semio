"""🚰️ A crazed china washbasin rests bowl-down on two battens beside its waisted pedestal on a half pallet, black taps on the ledge and the unscrewed trap on the deck."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-washbasin"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["vitreous-china","chrome-brass","softwood"]
NOTES=text("A crazed china washbasin rests on two battens beside its waisted pedestal on a half pallet, black taps on the ledge and the unscrewed trap on the deck.","Ein Porzellanwaschbecken mit Haarrissen ruht auf zwei Kanthölzern neben seiner taillierten Säule auf einer Halbpalette, schwarze Hähne auf der Ablage, der abgeschraubte Siphon auf dem Deck.")
DECISIONS=bilingual_decisions([["White D rim over a toned belly, black cross-head taps, black pedestal hollow and shadow band, craze strokes, lime streak, plug on its chain, chip at the foot, old sealant on the wall edge.","Weißer D-Rand über getöntem Bauch, schwarze Kreuzgriffhähne, schwarze Säulenhöhlung und Schattenband, Haarrisse als Striche, Kalkspur, Stopfen an der Kette, Abplatzer am Fuß, alter Dichtstoff an der Wandkante."],["Rim, toned belly, taps as post with disc and nose, black battens, lime streak and foot chip.","Rand, getönter Bauch, Hähne als Stift mit Scheibe und Auslauf, schwarze Kanthölzer, Kalkspur und Abplatzer am Fuß."],["White rim and deck on a black base, the belly as the one tone, taps and trap as black strokes.","Weißer Rand und weißes Deck auf schwarzem Sockel, der Bauch als einziger Ton, Hähne und Siphon als schwarze Striche."],["A sign: white D rim with a black bowl, white pedestal, black belly, taps and spacer on a white pallet.","Ein Zeichen: weißer D-Rand mit schwarzer Mulde, weiße Säule, schwarzer Bauch, Hähne und Lagerholz auf weißer Palette."]],["True 600 by 480 mm basin, 670 mm pedestal and 800 by 600 by 144 mm half pallet; the pedestal stands taller than the basin.","Wahres Becken 600 mal 480 mm, Säule 670 mm und Halbpalette 800 mal 600 mal 144 mm; die Säule überragt das Becken."],["Overflow, soap recesses, tap threads, nails of the pallet; the bowl is a toned plane, not a cavity.","Überlauf, Seifenmulden, Hahngewinde, Palettennägel; die Mulde ist eine getönte Fläche, keine Höhlung."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50 skid-r pallet L y/12 2 400,0,-250,400,50 400,22,-250,400,50
50 skid-m pallet L y/12 2 400,0,0,400,50 400,22,0,400,50
50 skid-l pallet L y/12 2 400,0,250,400,50 400,22,250,400,50
50 block-0r pallet W y/12 2 50,22,-250,50,50 50,100,-250,50,50
50 block-0m pallet W y/12 2 50,22,0,50,50 50,100,0,50,50
50 block-0l pallet W y/12 2 50,22,250,50,50 50,100,250,50,50
50 block-1r pallet W y/12 2 400,22,-250,50,50 400,100,-250,50,50
50 block-1m pallet W y/12 2 400,22,0,50,50 400,100,0,50,50
50 block-1l pallet W y/12 2 400,22,250,50,50 400,100,250,50,50
50 block-2r pallet W y/12 2 750,22,-250,50,50 750,100,-250,50,50
50 block-2m pallet W y/12 2 750,22,0,50,50 750,100,0,50,50
50 block-2l pallet W y/12 2 750,22,250,50,50 750,100,250,50,50
50 void pallet K y/12 2 400,23,0,338,238 400,120,0,338,238
50 stringer-0 pallet L y/12 2 50,100,0,50,300 50,122,0,50,300
50 stringer-1 pallet L y/12 2 400,100,0,50,300 400,122,0,50,300
50 stringer-2 pallet L y/12 2 750,100,0,50,300 750,122,0,50,300
50 deck-0 pallet W y/12 2 400,122,-250,400,50 400,144,-250,400,50
50 deck-1 pallet W y/12 2 400,122,-125,400,50 400,144,-125,400,50
50 deck-2 pallet W y/12 2 400,122,0,400,50 400,144,0,400,50
50 deck-3 pallet W y/12 2 400,122,125,400,50 400,144,125,400,50
50 deck-4 pallet W y/12 2 400,122,250,400,50 400,144,250,400,50
50 batten-0 pallet L y/12 2 490,144,0,30,280 490,224,0,30,280
50 batten-1 pallet L y/12 2 660,144,0,30,280 660,224,0,30,280
50 chock-0 pallet L y/12 2 22,144,0,20,140 22,184,0,20,140
50 chock-1 pallet L y/12 2 235,144,0,20,140 235,184,0,20,140
50 rim basin W x/12 0 300,386,0,25,300 560,386,0,25,300 640,386,0,25,290 700,386,0,25,262 745,386,0,25,215 770,386,0,25,150 780,386,0,25,70
50 rim-shadow basin K x/12 0 566,375,0,14,301 641,375,0,14,291 702,375,0,14,263 747,375,0,14,216 772,375,0,14,151 782,375,0,14,70
50 ledge basin W y/12 0 352,411,0,52,270 352,426,0,52,270
50 sealant basin K y/12 0 299,392,0,3,288 299,428,0,3,262
50 belly basin L y/2 0 575,221,0,46,70 575,236,0,92,140 575,266,0,138,210 575,312,0,170,258 575,361,0,185,280
50 bowl-shadow basin K y/2 0 575,409,0,155,235 575,412,0,155,235
50 bowl basin L y/2 0 584,410,-11,144,221 584,414,-11,144,221
50 waste-grid basin K y/2 1 575,412,0,32,32 575,418,0,32,32
50 plug basin K y/2 1 520,412,62,16,16 520,421,62,16,16
50 waste basin K y/2 1 575,151,0,21,21 575,207,0,21,21 575,209,0,30,30 575,222,0,30,30
50 hot-pillar basin K y/2 1 355,426,-100,24,24 355,433,-100,24,24 355,435,-100,15,15 355,514,-100,15,15
50 hot-head-along basin K x/12 1 321,520,-100,6,7 389,520,-100,6,7
50 hot-head-across basin K z/12 1 355,520,-134,7,6 355,520,-66,7,6
50 hot-nose basin K x/2 1 362,468,-100,11,10 444,462,-100,10,10
50 hot-spout basin K y/2 1 452,430,-100,12,10 452,470,-100,12,10
50 hot-tail basin K y/2 1 355,306,-100,17,17 355,318,-100,17,17 355,320,-100,11,11 355,361,-100,11,11
50 cold-pillar basin K y/2 1 355,426,100,24,24 355,433,100,24,24 355,435,100,15,15 355,514,100,15,15
50 cold-head-along basin K x/12 1 321,520,100,6,7 389,520,100,6,7
50 cold-head-across basin K z/12 1 355,520,66,7,6 355,520,134,7,6
50 cold-nose basin K x/2 1 362,468,100,11,10 444,462,100,10,10
50 cold-spout basin K y/2 1 452,430,100,12,10 452,470,100,12,10
50 cold-tail basin K y/2 1 355,306,100,17,17 355,318,100,17,17 355,320,100,11,11 355,361,100,11,11
50 bottle trap W y/2 1 290,144,210,30,30 290,154,210,36,36 290,266,210,36,36
50 union trap K y/2 1 290,266,210,16,16 290,295,210,16,16 290,297,210,27,27 290,321,210,27,27
50 outlet trap K x/2 1 15,216,210,35,35 23,216,210,35,35 25,216,210,16,16 256,216,210,16,16
50 shell pedestal W y/5 0 130,144,0,85,116 130,232,0,70,95 130,644,0,70,95 130,814,0,97,131
50 shade pedestal K y/2 0 191,150,49,26,70 180,232,40,21,57 180,644,40,21,57 200,810,55,29,79
50 hollow pedestal L y/5 0 122,812,0,82,116 122,816,0,82,116
50 open-back pedestal K y/12 0 59,150,0,3,84 59,232,0,3,72 59,644,0,3,72 32,808,0,3,104
50 chip pedestal K y/12 0 72,144,-108,16,10 66,176,-102,5,6
100 skid-r pallet L y/12 2 400,0,-250,400,50 400,22,-250,400,50
100 skid-m pallet L y/12 2 400,0,0,400,50 400,22,0,400,50
100 skid-l pallet L y/12 2 400,0,250,400,50 400,22,250,400,50
100 block-0r pallet W y/12 2 50,22,-250,50,50 50,100,-250,50,50
100 block-0m pallet W y/12 2 50,22,0,50,50 50,100,0,50,50
100 block-0l pallet W y/12 2 50,22,250,50,50 50,100,250,50,50
100 block-1r pallet W y/12 2 400,22,-250,50,50 400,100,-250,50,50
100 block-1m pallet W y/12 2 400,22,0,50,50 400,100,0,50,50
100 block-1l pallet W y/12 2 400,22,250,50,50 400,100,250,50,50
100 block-2r pallet W y/12 2 750,22,-250,50,50 750,100,-250,50,50
100 block-2m pallet W y/12 2 750,22,0,50,50 750,100,0,50,50
100 block-2l pallet W y/12 2 750,22,250,50,50 750,100,250,50,50
100 void pallet K y/12 2 400,24,0,335,235 400,104,0,335,235
100 deck pallet W y/12 2 400,100,0,400,300 400,144,0,400,300
100 batten-0 pallet K y/12 2 490,144,0,30,280 490,224,0,30,280
100 batten-1 pallet K y/12 2 660,144,0,30,280 660,224,0,30,280
100 chock-0 pallet K y/12 2 22,144,0,20,140 22,184,0,20,140
100 chock-1 pallet K y/12 2 235,144,0,20,140 235,184,0,20,140
100 rim basin W x/12 0 300,386,0,25,300 570,386,0,25,300 690,386,0,25,265 750,386,0,25,190 780,386,0,25,80
100 rim-shadow basin K x/12 0 576,373,0,13,302 693,373,0,13,267 754,373,0,13,192 784,373,0,13,80
100 belly basin L y/2 0 575,221,0,50,80 575,250,0,120,185 575,300,0,165,250 575,361,0,185,280
100 bowl-shadow basin K y/2 0 575,407,0,155,235 575,413,0,155,235
100 bowl basin L y/2 0 588,409,-14,140,216 588,416,-14,140,216
100 waste-grid basin K y/2 1 575,412,0,30,30 575,421,0,30,30
100 hot-post basin K y/2 1 355,411,-100,18,18 355,506,-100,18,18 355,508,-100,34,34 355,526,-100,34,34
100 hot-nose basin K x/12 1 365,461,-100,10,10 465,461,-100,10,10
100 cold-post basin K y/2 1 355,411,100,18,18 355,506,100,18,18 355,508,100,34,34 355,526,100,34,34
100 cold-nose basin K x/12 1 365,461,100,10,10 465,461,100,10,10
100 bottle trap W y/2 1 290,144,210,36,36 290,268,210,36,36
100 union trap K y/2 1 290,268,210,24,24 290,321,210,24,24
100 outlet trap K x/2 1 15,216,210,16,16 256,216,210,16,16
100 shell pedestal W y/5 0 130,144,0,85,116 130,240,0,70,95 130,644,0,70,95 130,814,0,97,131
100 shade pedestal K y/2 0 193,152,50,27,72 182,240,41,22,59 182,644,41,22,59 203,808,56,30,81
100 hollow pedestal L y/5 0 120,810,0,80,112 120,818,0,80,112
100 chip pedestal K y/12 0 76,144,-106,26,14 66,198,-100,6,6
200 base pallet K y/12 2 400,0,0,392,292 400,100,0,392,292
200 deck pallet W y/12 2 400,100,0,400,300 400,144,0,400,300
200 spacer pallet K y/12 2 575,144,0,115,280 575,224,0,115,280
200 rim basin W x/12 0 300,386,0,25,300 580,386,0,25,300 720,386,0,25,240 780,386,0,25,110
200 belly basin L y/2 0 575,224,0,60,100 575,290,0,160,245 575,361,0,185,280
200 bowl basin L y/2 0 575,405,0,155,235 575,419,0,155,235
200 hot-post basin K y/12 1 355,411,-100,20,20 355,526,-100,20,20
200 hot-nose basin K x/12 1 375,446,-100,20,20 465,446,-100,20,20
200 cold-post basin K y/12 1 355,411,100,20,20 355,526,100,20,20
200 cold-nose basin K x/12 1 375,446,100,20,20 465,446,100,20,20
200 bottle trap K y/2 1 290,144,210,36,36 290,321,210,36,36
200 shell pedestal W y/5 0 130,144,0,85,116 130,300,0,70,95 130,644,0,70,95 130,814,0,97,131
200 shade pedestal K y/2 0 196,160,52,30,75 186,300,43,25,62 186,644,43,25,62 206,800,58,33,84
200 hollow pedestal K y/5 0 118,800,0,72,104 118,822,0,72,104
500 pallet pallet W y/12 2 400,0,0,400,300 400,144,0,400,300
500 spacer pallet K y/12 2 575,144,0,115,280 575,230,0,115,280
500 belly basin K y/2 0 575,230,0,110,170 575,340,0,185,280
500 rim basin W x/12 0 300,373,0,38,300 600,373,0,38,300 780,373,0,38,200
500 bowl basin K y/2 0 575,400,0,150,230 575,436,0,150,230
500 hot-tap basin K y/12 1 355,411,-100,36,36 355,526,-100,36,36
500 cold-tap basin K y/12 1 355,411,100,36,36 355,526,100,36,36
500 bottle trap K y/2 1 290,144,210,38,38 290,321,210,38,38
500 shell pedestal W y/5 0 130,144,0,78,100 130,814,0,97,131
"""
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def figure(k,s):
    plates(k,s,M,PLATES)
    if s=="50":
        stroke(k,"lime-streak","basin","W",M[0],"462,416,-92,9 562,416,-16,0")
        stroke(k,"chain","basin","K",M[1],"408,416,0,4 512,418,56,2")
        stroke(k,"craze-rim","basin","K",M[0],"690,412,205,4 738,412,120,0")
        stroke(k,"craze-shaft-a","pedestal","K",M[0],"112,540,-96,4 124,440,-96,0")
        stroke(k,"craze-shaft-b","pedestal","K",M[0],"150,400,-96,4 140,310,-96,0")
        stroke(k,"craze-belly","basin","K",M[0],"758,340,60,4 742,290,20,0")
    if s=="100":
        stroke(k,"lime-streak","basin","W",M[0],"466,418,-90,10 560,418,-18,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
