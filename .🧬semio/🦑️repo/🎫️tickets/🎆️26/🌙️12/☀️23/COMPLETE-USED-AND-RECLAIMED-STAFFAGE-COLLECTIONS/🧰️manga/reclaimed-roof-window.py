"""🪟️ A centre-pivot roof window leans twelve degrees in an A-shaped timber rest on a pallet: toned cover frame and white hood around a black pane with one glint, flashing remnants and bracket lugs on the jambs."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-roof-window"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["pine-lacquered","aluminium-coated","glass","steel-galvanised","aluminium-anodised","softwood-weathered"]
NOTES=text("A centre-pivot roof window leans twelve degrees in an A-shaped timber rest on a pallet: toned cover frame and white hood around a black pane with one glint, flashing remnants and bracket lugs on the jambs.","Ein Schwingfenster lehnt zwölf Grad in einem A-förmigen Lehnbock auf einer Palette: getönter Abdeckrahmen und weiße Haube um eine schwarze Scheibe mit einem Glanzlicht, Eindeckreste und Montagewinkel an den Blendrahmen.")
DECISIONS=bilingual_decisions([["Black pane with a white glint and toned dirt runs inside a white sash band and a toned cover frame; white hood with its pressed-in end toned and creased; white jambs with black bracket lugs, dark flashing legs under white gutters, staples and a collar shred; toned sash with a bright control bar; toned posts, black braces and cleat, white rails; pallet with black void and a broken deck corner.","Schwarze Scheibe mit weißem Glanzlicht und getönten Schmutzläufern in weißem Flügelband und getöntem Abdeckrahmen; weiße Haube, das eingedrückte Ende getönt mit Knick; weiße Blendrahmen mit schwarzen Montagewinkeln, dunklen Eindeckschenkeln unter weißen Rinnen, Klammern und einem Fetzen der Manschette; getönter Flügel mit blanker Griffleiste; getönte Pfosten, schwarze Streben und Leiste, weiße Riegel; Palette mit schwarzem Hohlraum und abgebrochener Deckbrettecke."],["Pane with one glint, white sash band inside black cover strokes, white hood with toned dent, brackets as black blocks, flashing as white strips; toned posts, black braces, bases and cleat.","Scheibe mit einem Glanzlicht, weißes Flügelband in schwarzen Abdeckstrichen, weiße Haube mit getönter Delle, Winkel als schwarze Klötze, Eindeckreste als weiße Streifen; getönte Pfosten, schwarze Streben, Schwellen und Leiste."],["White frame and sash around a black pane with one glint, white hood, the rest as black strokes on a white deck over a black base.","Weißer Rahmen und Flügel um eine schwarze Scheibe mit einem Glanzlicht, weiße Haube, der Lehnbock als schwarze Striche auf weißem Deck über schwarzem Sockel."],["A sign: a white leaning frame with a black pane in a black A on a white pallet.","Ein Zeichen: weißer lehnender Rahmen mit schwarzer Scheibe in einem schwarzen A auf weißer Palette."]],["True 780 by 1180 mm window leaning 12 degrees, 1200 by 800 by 144 mm pallet, posts 1160 mm; at 1:500 frame members, posts and braces are 75 mm.","Wahres Fenster 780 mal 1180 mm, 12 Grad geneigt, Palette 1200 mal 800 mal 144 mm, Pfosten 1160 mm; in 1:500 sind Rahmenhölzer, Pfosten und Streben 75 mm stark."],["Gaskets, catch, screws, glass cavity and edge seal, pallet nails; coarser than 1:50 the staples, scratches and bracket legs, from 1:200 brackets, flashing, rails, cleat and control bar, at 1:500 hinges and base battens.","Dichtungen, Schnäpper, Schrauben, Scheibenzwischenraum und Randverbund, Palettennägel; gröber als 1:50 Klammern, Kratzer und Winkelschenkel, ab 1:200 Winkel, Eindeckreste, Riegel, Leiste und Griffleiste, in 1:500 Bänder und Schwellen."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 bottom-board-1 pallet L z/12 5 50,11,-600,50,11 50,11,600,50,11
50/100 bottom-board-2 pallet L z/12 5 400,11,-600,72.5,11 400,11,600,72.5,11
50/100 bottom-board-3 pallet L z/12 5 750,11,-600,50,11 750,11,600,50,11
50/100 block-1-1 pallet W y/12 5 50,22,-527.5,50,72.5 50,100,-527.5,50,72.5
50/100 block-1-2 pallet W y/12 5 50,22,0,50,72.5 50,100,0,50,72.5
50/100 block-1-3 pallet W y/12 5 50,22,527.5,50,72.5 50,100,527.5,50,72.5
50/100 block-2-1 pallet W y/12 5 400,22,-527.5,72.5,72.5 400,100,-527.5,72.5,72.5
50/100 block-2-2 pallet W y/12 5 400,22,0,72.5,72.5 400,100,0,72.5,72.5
50/100 block-2-3 pallet W y/12 5 400,22,527.5,72.5,72.5 400,100,527.5,72.5,72.5
50/100 block-3-1 pallet W y/12 5 750,22,-527.5,50,72.5 750,100,-527.5,50,72.5
50/100 block-3-2 pallet W y/12 5 750,22,0,50,72.5 750,100,0,50,72.5
50/100 block-3-3 pallet W y/12 5 750,22,527.5,50,72.5 750,100,527.5,50,72.5
50 void pallet K z/12 5 400,72,-592,392,49 400,72,592,392,49
100 void pallet K z/12 5 400,61.5,-590,390,37.5 400,61.5,590,390,37.5
50 stringer-1 pallet L x/12 5 0,111,-527.5,11,72.5 800,111,-527.5,11,72.5
50 stringer-2 pallet L x/12 5 0,111,0,11,72.5 800,111,0,11,72.5
50 stringer-3 pallet L x/12 5 0,111,527.5,11,72.5 800,111,527.5,11,72.5
50 deck-board-1 pallet W z/12 5 72.5,133,-600,72.5,11 72.5,133,600,72.5,11
50 deck-board-2 pallet W z/12 5 236.25,133,-600,50,11 236.25,133,600,50,11
50 deck-board-3 pallet W z/12 5 400,133,-600,72.5,11 400,133,600,72.5,11
50 deck-board-4 pallet W z/12 5 563.75,133,-600,50,11 563.75,133,600,50,11
50 deck-board-5 pallet W z/12 5 727.5,133,-600,72.5,11 727.5,133,520,72.5,11
50 deck-board-5-break pallet W z/12 5 697.5,133,520,42.5,11 697.5,133,600,42.5,11
100 deck pallet W z/12 5 400,122,-600,400,22 400,122,600,400,22
200 base pallet K z/12 5 400,50,-592,392,50 400,50,592,392,50
200 deck pallet W z/12 5 400,122,-600,400,22 400,122,600,400,22
500 pallet pallet W z/12 5 400,72,-600,400,72 400,72,600,400,72
50/100 rest-post-left rest L y/12 5 484.2,144,250,35.8,22.5 237.6,1304,250,35.8,22.5
200 rest-post-left rest K y/12 5 484.2,144,250,35.8,22.5 237.6,1304,250,35.8,22.5
500 rest-post-left rest K y/12 5 481.7,144,250,38.3,37.5 235.1,1304,250,38.3,37.5
50/100/200 rest-brace-left rest K y/12 5 60,144,250,23.2,22.5 272.6,1014,250,23.2,22.5
500 rest-brace-left rest K y/12 5 60,144,250,38.6,37.5 272.6,1014,250,38.6,37.5
50 rest-base-left rest L y/12 5 240,144,250,220,22.5 240,189,250,220,22.5
100/200 rest-base-left rest K y/12 5 240,144,250,220,22.5 240,189,250,220,22.5
50/100 rest-post-right rest L y/12 5 484.2,144,-250,35.8,22.5 237.6,1304,-250,35.8,22.5
200 rest-post-right rest K y/12 5 484.2,144,-250,35.8,22.5 237.6,1304,-250,35.8,22.5
500 rest-post-right rest K y/12 5 481.7,144,-250,38.3,37.5 235.1,1304,-250,38.3,37.5
50/100/200 rest-brace-right rest K y/12 5 60,144,-250,23.2,22.5 272.6,1014,-250,23.2,22.5
500 rest-brace-right rest K y/12 5 60,144,-250,38.6,37.5 272.6,1014,-250,38.6,37.5
50 rest-base-right rest L y/12 5 240,144,-250,220,22.5 240,189,-250,220,22.5
100/200 rest-base-right rest K y/12 5 240,144,-250,220,22.5 240,189,-250,220,22.5
50/100 rest-rail-upper rest W y/12 5 243.3,1056,0,11.3,272.5 222.5,1154,0,11.3,272.5
50/100 rest-rail-lower rest W y/12 5 388.8,372,0,11.3,272.5 368,470,0,11.3,272.5
50/100 rest-cleat rest K y/12 5 662.5,144,0,22.5,450 662.5,184,0,22.5,450
"""
LEANS="""
50/100 frame-jamb-left frame W 0 0,-52.5,374,52.5,16 1180,-52.5,374,52.5,16
200 frame-jamb-left frame W 0 0,-58.5,374,58.5,16 1180,-58.5,374,58.5,16
500 frame-jamb-left frame W 0 0,-58.5,352.5,58.5,37.5 1180,-58.5,352.5,58.5,37.5
50 frame-cover-left frame L 1 0,-111,368,6,22 1180,-111,368,6,22
100 frame-cover-left frame K 1 0,-113,368,8,22 1180,-113,368,8,22
50/100 pivot-hinge-left frame K 3 560,-66,354,30,8 620,-66,354,30,8
200 pivot-hinge-left frame K 3 560,-66,350,30,15 620,-66,350,30,15
50 bracket-bottom-left-foot frame K 3 80,-46,422.5,2,32.5 170,-46,422.5,2,32.5
50 bracket-bottom-left-leg frame K 3 80,-74.5,392,30.5,2 170,-74.5,392,30.5,2
100 bracket-bottom-left frame K 3 80,-54,422.5,10,32.5 170,-54,422.5,10,32.5
50 bracket-top-left-foot frame K 3 1010,-46,422.5,2,32.5 1100,-46,422.5,2,32.5
50 bracket-top-left-leg frame K 3 1010,-74.5,392,30.5,2 1100,-74.5,392,30.5,2
100 bracket-top-left frame K 3 1010,-54,422.5,10,32.5 1100,-54,422.5,10,32.5
50/100 sash-stile-left sash L 0 -550,0,325,28,25 550,0,325,28,25
200 sash-stile-left sash W 0 -550,-5.5,325,33.5,25 550,-5.5,325,33.5,25
50 sash-cover-left sash W 1 -550,-34,321,6,25 550,-34,321,6,25
100 sash-cover-left sash W 1 -550,-36,321,8,25 550,-36,321,8,25
50/100 frame-jamb-right frame W 0 0,-52.5,-374,52.5,16 1180,-52.5,-374,52.5,16
200 frame-jamb-right frame W 0 0,-58.5,-374,58.5,16 1180,-58.5,-374,58.5,16
500 frame-jamb-right frame W 0 0,-58.5,-352.5,58.5,37.5 1180,-58.5,-352.5,58.5,37.5
50 frame-cover-right frame L 1 0,-111,-368,6,22 1180,-111,-368,6,22
100 frame-cover-right frame K 1 0,-113,-368,8,22 1180,-113,-368,8,22
50/100 pivot-hinge-right frame K 3 560,-66,-354,30,8 620,-66,-354,30,8
200 pivot-hinge-right frame K 3 560,-66,-350,30,15 620,-66,-350,30,15
50 bracket-bottom-right-foot frame K 3 80,-46,-422.5,2,32.5 170,-46,-422.5,2,32.5
50 bracket-bottom-right-leg frame K 3 80,-74.5,-392,30.5,2 170,-74.5,-392,30.5,2
100 bracket-bottom-right frame K 3 80,-54,-422.5,10,32.5 170,-54,-422.5,10,32.5
50 bracket-top-right-foot frame K 3 1010,-46,-422.5,2,32.5 1100,-46,-422.5,2,32.5
50 bracket-top-right-leg frame K 3 1010,-74.5,-392,30.5,2 1100,-74.5,-392,30.5,2
100 bracket-top-right frame K 3 1010,-54,-422.5,10,32.5 1100,-54,-422.5,10,32.5
50/100 sash-stile-right sash L 0 -550,0,-325,28,25 550,0,-325,28,25
200 sash-stile-right sash W 0 -550,-5.5,-325,33.5,25 550,-5.5,-325,33.5,25
50 sash-cover-right sash W 1 -550,-34,-321,6,25 550,-34,-321,6,25
100 sash-cover-right sash W 1 -550,-36,-321,8,25 550,-36,-321,8,25
50/100/200 frame-head frame W 0 1148,-52.5,0,52.5,358 1180,-52.5,0,52.5,358
500 frame-head frame W 1 1080,-65,0,65,315 1180,-65,0,65,315
50 frame-sill frame W 0 0,-43,0,43,358 32,-43,0,43,358
100/200 frame-sill frame W 0 0,-47,0,47,358 32,-47,0,47,358
500 frame-sill frame W 0 0,-40,0,40,315 100,-40,0,40,315
50 frame-sill-cover frame L 1 0,-90,0,4,358 32,-90,0,4,358
50 hood frame W 1 1070,-115,-60,7,330 1180,-117.5,-60,12.5,330
50 hood-dented-end frame L 1 1070,-112,330,4,60 1180,-112,330,7,60
100 hood frame W 1 1070,-115.5,-60,10.5,330 1180,-115.5,-60,10.5,330
100 hood-dented-end frame L 1 1070,-112,330,7,60 1180,-112,330,7,60
200 hood frame W 1 1070,-120,0,15,390 1180,-120,0,15,390
50 flashing-right-gutter frame W 1 250,-56,-430,2,40 950,-56,-430,2,40
50 flashing-right-leg frame D 1 250,-80,-392,25,2 950,-80,-392,25,2
50 flashing-left-gutter frame W 1 780,-56,430,2,40 980,-56,430,2,40
50 flashing-left-cut frame W 1 720,-56,392,2,2 780,-56,430,2,40
50 flashing-left-leg frame D 1 720,-80,392,25,2 980,-80,392,25,2
100 flashing-right frame W 1 250,-54.5,-430,7.5,40 950,-54.5,-430,7.5,40
100 flashing-left frame W 1 720,-54.5,430,7.5,40 980,-54.5,430,7.5,40
50 jamb-shade frame L 0 0,-52.5,391,52,1.5 1180,-52.5,391,52,1.5
100 jamb-shade frame L 0 0,-52.5,392.5,52,2.5 1180,-52.5,392.5,52,2.5
50/100 sash-rail-top sash L 0 490,0,0,28,300 550,0,0,28,300
50/100 sash-rail-bottom sash L 0 -550,0,0,28,300 -490,0,0,28,300
200 sash-rail-top sash W 0 490,-5.5,0,33.5,300 550,-5.5,0,33.5,300
200 sash-rail-bottom sash W 0 -550,-5.5,0,33.5,300 -490,-5.5,0,33.5,300
50 sash-cover-top sash W 1 490,-34,0,6,296 550,-34,0,6,296
50 sash-cover-bottom sash W 1 -575,-34,0,6,296 -490,-34,0,6,296
100 sash-cover-bottom sash W 1 -575,-36,0,8,296 -490,-36,0,8,296
50 pane sash K 2 -505,-12,0,12,315 505,-12,0,12,315
100 pane sash K 2 -500,-12,0,12,310 500,-12,0,12,310
200 pane sash K 2 -490,-12,0,12,300 490,-12,0,12,300
500 sash-panel sash K 2 -490,-2,0,38,315 490,-2,0,38,315
50 control-bar-flap sash K 4 495,32.5,0,4.5,290 540,32.5,0,4.5,290
100 control-bar sash W 4 497,44,0,16,290 537,44,0,16,290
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
def depth(k,bone,points):
    """📏️ The paint order of points on the leaning window: nearest to the right in the elevation; in front and plan the weather side lies on top, above the rest (0.52 ahead, 1.304 up) and under the cleat (0.685 ahead)."""
    out=max((-p[1]+(0.066 if bone=="sash" else 0)) for p in points)
    return (max(-k.W(bone,p)[2] for p in points),0.53+out,1.31+out)
def leans(k,s,materials,table):
    """🪜️ Parts of the leaning window, typed in the frame of their bone in millimetres: sections `u,v,w,half v,half w` up the window."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,slot,sections=row.strip().split(maxsplit=5)
        if s not in limits.split("/"):
            continue
        rows=[tuple(float(v)/1000 for v in section.split(",")) for section in sections.split()]
        corners=[(u,v+a*hv,w+b*hw) for u,v,w,hv,hw in rows for a in (-1,1) for b in (-1,1)]
        k.limb(id,bone,SWATCH[ink],rows,e=12,z=depth(k,bone,corners),material=materials[int(slot)])
def mark(k,id,bone,ink,material,ends,role="texture"):
    """🖌️ A tapered stroke on the leaning window: two ends `u,v,w,radius` in the frame of the bone in millimetres."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in end.split(",")[:3]),float(end.split(",")[3])/1000) for end in ends.split()]
    near=depth(k,bone,[a,b])
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(v+max(r,t) for v in near),role=role,local=True,material=material)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def figure(k,s):
    plates(k,s,M,PLATES)
    leans(k,s,M,LEANS)
    if s=="50":
        mark(k,"control-bar","sash","W",M[4],"512,49,-290,13.5 512,49,290,13.5",role="body")
        mark(k,"glass-reflection-1","sash","W",M[2],"420,-25,-60,16 130,-25,-235,0")
        mark(k,"glass-reflection-2","sash","W",M[2],"330,-25,10,8 150,-25,-95,0")
        mark(k,"dirt-run-1","sash","L",M[2],"-300,-25,120,9 -480,-25,125,0")
        mark(k,"dirt-run-2","sash","L",M[2],"-360,-25,190,7 -490,-25,186,0")
        mark(k,"cover-scratch-1","frame","K",M[1],"520,-118,-386,4 560,-118,-358,0")
        mark(k,"cover-scratch-2","frame","K",M[1],"548,-118,-386,4 588,-118,-358,0")
        mark(k,"cover-scratch-3","frame","K",M[1],"576,-118,-386,4 616,-118,-358,0")
        mark(k,"hood-dent-crease","frame","K",M[1],"1075,-117,272,4 1175,-120,300,0")
        mark(k,"collar-staple-1","frame","K",M[3],"300,-36,-391,3 322,-36,-391,0")
        mark(k,"collar-staple-2","frame","K",M[3],"420,-36,-391,3 442,-36,-391,0")
        mark(k,"collar-staple-3","frame","K",M[3],"560,-36,-391,3 582,-36,-391,0")
        mark(k,"collar-staple-4","frame","K",M[3],"710,-36,-391,3 732,-36,-391,0")
        mark(k,"collar-staple-5","frame","K",M[3],"880,-36,-391,3 902,-36,-391,0")
        mark(k,"collar-shred-1","frame","K",M[0],"960,-30,-391,4 1002,-15,-391,0")
        mark(k,"collar-shred-2","frame","K",M[0],"1030,-30,-391,4 1064,-12,-391,0")
        stroke(k,"block-grain-1","pallet","K",M[5],"18,42,-601,3 84,50,-601,0")
        stroke(k,"block-grain-2","pallet","K",M[5],"370,70,-601,3 440,62,-601,0")
        stroke(k,"block-grain-3","pallet","K",M[5],"716,44,-601,3 786,52,-601,0")
    if s=="100":
        mark(k,"glass-reflection","sash","W",M[2],"400,-25,-60,22 120,-25,-240,0")
    if s=="200":
        mark(k,"glass-reflection","sash","W",M[2],"380,-25,-60,22 80,-25,-230,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
