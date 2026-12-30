"""🚪️ A steel fire door stands shut in its black portal on a pallet, screwed to a white timber transport frame: a tall white slab, the closer box and its scissor arm at the top hinge corner, a black lever, scratches as pen strokes and rust creeping up from the bottom edge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-fire-door"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["coated-sheet-steel","closer-aluminium","zinc-plated-steel","black-polyamide","old-mortar","pallet-softwood","sawn-softwood"]
NOTES=text("A steel fire door stands shut in its black portal on a pallet, screwed to a white timber transport frame: a tall white slab, the closer box and its scissor arm at the top hinge corner, a black lever, scratches as pen strokes and rust creeping up from the bottom edge.","Eine Stahl-Feuerschutztür steht geschlossen in ihrer schwarzen Zarge auf einer Palette, an ein weißes hölzernes Transportgestell geschraubt: eine hohe weiße Platte, Schließerkasten und Scherengestänge an der oberen Bandecke, ein schwarzer Drücker, Kratzer als Federstriche und Rost, der von der Unterkante hochkriecht.")
DECISIONS=bilingual_decisions([["White leaf with a toned far face in a black portal; dark closer box over its black under side, black arm, link and shoe, black hinge knuckles, lever plates and round levers on both faces; three parallel scratches and two single ones as tapered strokes, rust as a dark band with two toned blooms along the bottom edge, the torn notice as a toned plate with two teeth, four black fixing holes, toned mortar lumps on both jambs and the head; white posts and rails, toned braces and cleats, pallet of white boards and blocks over toned bearers and a black void.","Weißes Türblatt mit getönter Rückseite in schwarzer Zarge; dunkler Schließerkasten über schwarzer Unterseite, schwarzer Arm, Lenker und Gleitschuh, schwarze Bandrollen, Drückerschilder und runde Drücker auf beiden Seiten; drei parallele und zwei einzelne Kratzer als spitze Striche, Rost als dunkles Band mit zwei getönten Blüten an der Unterkante, das abgerissene Schild als getönte Platte mit zwei Zacken, vier schwarze Befestigungslöcher, getönte Mörtelreste an beiden Holmen und am Kämpfer; weiße Pfosten und Riegel, getönte Streben und Knaggen, Palette aus weißen Brettern und Klötzen über getönten Kufen und schwarzem Hohlraum."],["One white leaf plate with a toned far face in the black portal, black closer box, arm and link, black lever plates and levers, two heavy scratches, one toned rust band, the notice as a toned plate, white mortar lumps on the lock jamb and the head; white posts and rails, black braces and cleats, pallet with one deck.","Eine weiße Blattplatte mit getönter Rückseite in der schwarzen Zarge, schwarzer Schließerkasten, Arm und Lenker, schwarze Drückerschilder und Drücker, zwei kräftige Kratzer, ein getöntes Rostband, das Schild als getönte Platte, weiße Mörtelreste am Schlossholm und am Kämpfer; weiße Pfosten und Riegel, schwarze Streben und Knaggen, Palette mit einem Deck."],["White leaf in a black portal before white posts and top rail that part it from the black braces, black closer box with arm and link, black levers, the rusty bottom edge as a black band; white deck on a black base.","Weißes Blatt in schwarzer Zarge vor weißen Pfosten und oberem Riegel, die sie von den schwarzen Streben trennen, schwarzer Schließerkasten mit Arm und Lenker, schwarze Drücker, die rostige Unterkante als schwarzes Band; weißes Deck auf schwarzem Sockel."],["A sign: white leaf in a black portal, black closer block at the hinge corner, black posts, rail and braces on a white pallet.","Ein Zeichen: weißes Blatt in schwarzer Zarge, schwarzer Schließerblock an der Bandecke, schwarze Pfosten, Riegel und Streben auf weißer Palette."]],["True 985 by 1985 mm leaf in a 1084 by 2042 mm portal on a 1200 by 800 by 144 mm pallet, the transport frame 2250 mm high; the slab is twice as high as wide, the closer arm reaches 215 mm out of the pull face.","Wahres Blatt 985 mal 1985 mm in einer Zarge 1084 mal 2042 mm auf einer Palette 1200 mal 800 mal 144 mm, das Transportgestell 2250 mm hoch; die Platte ist doppelt so hoch wie breit, der Schließerarm ragt 215 mm aus der Zugseite."],["Frame rebate and seal, approval plate, key cylinder, closer spindle and elbow pin, screws, pallet nails; from 1:100 on hinges and fixing holes, from 1:200 on lever plates, notice, scratches and mortar.","Zargenfalz und Dichtung, Zulassungsschild, Schließzylinder, Schließerachse und Gelenkbolzen, Schrauben, Palettennägel; ab 1:100 Bänder und Befestigungslöcher, ab 1:200 Drückerschilder, Schild, Kratzer und Mörtel."])
VOLUME_DECISIONS=DECISIONS
BARS="""
50/100 runner-right pallet L 5 0 1200 0 22 -400 -300
50/100 runner-centre pallet L 5 0 1200 0 22 -72.5 72.5
50/100 runner-left pallet L 5 0 1200 0 22 300 400
50/100 block-rear-right pallet W 5 0 145 22 100 -400 -300
50/100 block-rear-centre pallet W 5 0 145 22 100 -72.5 72.5
50/100 block-rear-left pallet W 5 0 145 22 100 300 400
50/100 block-middle-right pallet W 5 527.5 672.5 22 100 -400 -300
50/100 block-middle-centre pallet W 5 527.5 672.5 22 100 -72.5 72.5
50/100 block-middle-left pallet W 5 527.5 672.5 22 100 300 400
50/100 block-front-right pallet W 5 1055 1200 22 100 -400 -300
50/100 block-front-centre pallet W 5 1055 1200 22 100 -72.5 72.5
50/100 block-front-left pallet W 5 1055 1200 22 100 300 400
50/100 void pallet K 5 8 1192 23 99 -392 392
50 cross-rear pallet L 5 0 145 100 122 -400 400
50 cross-middle pallet L 5 527.5 672.5 100 122 -400 400
50 cross-front pallet L 5 1055 1200 100 122 -400 400
50 deck-1 pallet W 5 0 1200 122 144 -400 -255
50 deck-2 pallet W 5 0 1200 122 144 -213.75 -113.75
50 deck-3 pallet W 5 0 1200 122 144 -72.5 72.5
50 deck-4 pallet W 5 0 1200 122 144 113.75 213.75
50 deck-5 pallet W 5 0 1200 122 144 255 400
100 deck pallet W 5 0 1200 100 144 -400 400
200 base pallet K 5 8 1192 0 100 -392 392
200 deck pallet W 5 0 1200 100 144 -400 400
500 pallet pallet W 5 0 1200 0 144 -400 400
50/100/200 post-hinge rack W 6 20 80 144 2250 3 83
50/100/200 post-lock rack W 6 1120 1180 144 2250 3 83
50/100/200 rail-top rack W 6 80 1120 2170 2250 3 43
50/100 rail-mid rack W 6 80 1120 1000 1080 3 43
200 rail-mid rack K 6 80 1120 1000 1080 3 43
500 post-hinge rack K 6 5 80 144 2250 3 83
500 post-lock rack K 6 1120 1195 144 2250 3 83
500 rail-top rack K 6 80 1120 2170 2250 3 78
50 cleat-hinge rack L 6 20 100 144 189 -125 -65
50 cleat-lock rack L 6 1100 1180 144 189 -125 -65
100 cleat-hinge rack K 6 20 100 144 189 -125 -65
100 cleat-lock rack K 6 1100 1180 144 189 -125 -65
50/100 jamb-hinge jamb-hinge K 0 58 120 144 2124 -65 3
50/100 jamb-lock jamb-lock K 0 1080 1142 144 2124 -65 3
50/100 head head K 0 58 1142 2124 2186 -65 3
200 jamb-hinge jamb-hinge K 0 58 134 144 2110 -65 3
200 jamb-lock jamb-lock K 0 1066 1142 144 2110 -65 3
200 head head K 0 58 1142 2110 2186 -65 3
500 jamb-hinge jamb-hinge K 0 58 134 144 2110 -65 10
500 jamb-lock jamb-lock K 0 1066 1142 144 2110 -65 10
500 head head K 0 58 1142 2110 2186 -65 10
50 leaf-lip leaf W 0 107.5 1092.5 151 2136 -82 -65
50 leaf-core leaf W 0 120.5 1079.5 151 2123 -65 -28
100/200 leaf leaf W 0 107.5 1092.5 151 2136 -82 -28
500 leaf leaf W 0 134 1066 151 2110 -72 3
50 closer-body leaf D 1 175 405 2056 2116 -127 -82
50 closer-shade leaf K 1 175 405 2046 2056 -125 -82
50/100 leaf-back leaf L 0 126 1074 157 2117 -28 -26
100/200 closer-body leaf K 1 175 405 2056 2116 -127 -82
500 closer leaf K 1 175 532 2044 2134 -262 -72
50 closer-shoe head K 2 482 532 2138 2170 -95 -65
50/100/200 closer-link closer-link K 2 497 517 2140 2148 -297 -87
50/100 plate-pull leaf K 3 997.5 1042.5 1074 1244 -90 -82
50/100 plate-push leaf K 3 997.5 1042.5 1074 1244 -28 -20
50 rust-band leaf D 0 150 1060 151 186 -84 -82 texture
100 rust-band leaf L 0 150 1060 151 221 -85 -82 texture
200 rust-band leaf K 0 150 1060 151 191 -88 -82 texture
50 notice leaf L 0 500 650 1694 1764 -83.5 -82 texture
100 notice leaf L 0 500 700 1694 1764 -85 -82 texture
"""
ROUNDS="""
50/100/200 closer-arm closer-arm K x/12 2 290,2132,-104.5,4,12.5 507,2132,-297,4,12.5
50 brace-hinge rack L y/12 6 100,1500,44,20,41 100,144,341,20,41
50 brace-lock rack L y/12 6 1100,1500,44,20,41 1100,144,341,20,41
100/200 brace-hinge rack K y/12 6 100,1500,44,20,41 100,144,341,20,41
100/200 brace-lock rack K y/12 6 1100,1500,44,20,41 1100,144,341,20,41
500 brace-hinge rack K y/12 6 117.5,1500,44,37.5,41 117.5,144,341,37.5,41
500 brace-lock rack K y/12 6 1082.5,1500,44,37.5,41 1082.5,144,341,37.5,41
50 hinge-low-frame jamb-hinge K y/2 2 100,408,-86,9,9 100,458,-86,9,9
50 hinge-low-leaf leaf K y/2 2 100,451,-86,9,9 100,501,-86,9,9
50 hinge-high-frame jamb-hinge K y/2 2 100,1843,-86,9,9 100,1893,-86,9,9
50 hinge-high-leaf leaf K y/2 2 100,1886,-86,9,9 100,1936,-86,9,9
50 lever-neck-pull lever K z/2 3 1020,1194,-140,9.5,9.5 1020,1194,-90,9.5,9.5
50 lever-neck-push lever K z/2 3 1020,1194,-20,9.5,9.5 1020,1194,30,9.5,9.5
50/100/200 lever-grip-pull lever K x/2 3 890,1194,-140,9.5,9.5 1029.5,1194,-140,9.5,9.5
50/100/200 lever-grip-push lever K x/2 3 890,1194,30,9.5,9.5 1029.5,1194,30,9.5,9.5
50 rust-bloom-1-rise leaf L x/3 0 190,171,-83.5,20,1.5 330,201,-83.5,50,1.5
50 rust-bloom-1-fall leaf L x/3 0 330,201,-83.5,50,1.5 450,166,-83.5,15,1.5
50 rust-bloom-2-rise leaf L x/3 0 760,161,-83.5,10,1.5 900,191,-83.5,40,1.5
50 rust-bloom-2-fall leaf L x/3 0 900,191,-83.5,40,1.5 1040,171,-83.5,20,1.5
50 notice-tooth-high leaf L x/12 0 650,1750,-82.75,14,.75 700,1758,-82.75,.5,.75
50 notice-tooth-low leaf L x/12 0 650,1712,-82.75,18,.75 685,1704,-82.75,.5,.75
50 hole-1 leaf K z/2 0 930,1944,-83,6,6 930,1944,-82,6,6
50 hole-2 leaf K z/2 0 930,1999,-83,6,6 930,1999,-82,6,6
50 hole-3 leaf K z/2 0 985,1944,-83,6,6 985,1944,-82,6,6
50 hole-4 leaf K z/2 0 985,1999,-83,6,6 985,1999,-82,6,6
50 mortar-lock-1 jamb-lock L y/3 4 1150,508,-24,8,22 1150,598,-28,4,10
50 mortar-lock-2 jamb-lock L y/3 4 1150,1408,-24,8,22 1150,1548,-27,4,12
50 mortar-lock-3 jamb-lock L y/3 4 1150,1918,-26,8,20 1150,1998,-28,4,10
50 mortar-hinge-1 jamb-hinge L y/3 4 50,494,-24,8,22 50,604,-28,4,10
50 mortar-hinge-2 jamb-hinge L y/3 4 50,1554,-24,8,22 50,1684,-26,4,12
50 mortar-head-1 head L x/3 4 260,2194,-24,8,22 370,2192,-28,6,12
50 mortar-head-2 head L x/3 4 740,2194,-24,8,22 820,2191,-30,5,10
100 mortar-lock-1 jamb-lock W y/3 4 1152,508,-24,10,22 1152,598,-28,10,12
100 mortar-lock-2 jamb-lock W y/3 4 1152,1408,-24,10,22 1152,1548,-27,10,12
100 mortar-head-1 head W x/3 4 260,2196,-24,10,22 370,2196,-28,10,12
"""
TEXTURES=("rust-","notice-","hole-")
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role="texture" if id.startswith(TEXTURES) else role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def bars(k,s):
    """📏️ Razor-edged members between six planes in millimetres, each lofted along its longest side so that its faces stay sharp."""
    for row in BARS.strip().splitlines():
        limits,id,bone,ink,slot,*planes=row.split()
        if s not in limits.split("/"):
            continue
        role=planes.pop() if len(planes)==7 else "body"
        x0,x1,y0,y1,z0,z1=map(float,planes)
        dx,dy,dz=x1-x0,y1-y0,z1-z0
        xc,yc,zc=(x0+x1)/2,(y0+y1)/2,(z0+z1)/2
        if dz>dx and dz>dy:
            axis,sections="z",f"{xc},{yc},{z0},{dx/2},{dy/2} {xc},{yc},{z1},{dx/2},{dy/2}"
        elif dy>=dx:
            axis,sections="y",f"{xc},{y0},{zc},{dx/2},{dz/2} {xc},{y1},{zc},{dx/2},{dz/2}"
        else:
            axis,sections="x",f"{x0},{yc},{zc},{dy/2},{dz/2} {x1},{yc},{zc},{dy/2},{dz/2}"
        profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=12,role=role)
def figure(k,s):
    bars(k,s)
    plates(k,s,M,ROUNDS)
    if s=="50":
        stroke(k,"scratch-1","leaf","K",M[0],"300,420,-83,6 489,690,-83,0")
        stroke(k,"scratch-2","leaf","K",M[0],"345,400,-83,5 483,597,-83,0")
        stroke(k,"scratch-3","leaf","K",M[0],"262,470,-83,4 377,634,-83,0")
        stroke(k,"scratch-4","leaf","K",M[0],"985,1040,-83,4 850,1135,-83,0")
        stroke(k,"scratch-5","leaf","K",M[0],"220,1345,-83,4.5 310,1165,-83,0")
    if s=="100":
        stroke(k,"scratch-1","leaf","K",M[0],"300,420,-83,10 500,706,-83,0")
        stroke(k,"scratch-5","leaf","K",M[0],"220,1345,-83,10 320,1145,-83,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
