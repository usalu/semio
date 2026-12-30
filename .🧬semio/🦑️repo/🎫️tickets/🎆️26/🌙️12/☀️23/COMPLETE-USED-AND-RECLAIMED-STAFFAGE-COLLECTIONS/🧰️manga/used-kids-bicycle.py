"""🚲️ A small 16-inch bicycle stands on two stabiliser wheels: white faded tubes between black tyre rings, a toned chain case with its rear corner broken out, a tall black riser bar with one odd grey grip and a white bell."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-kids-bicycle"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["painted-steel","chromed-steel","spoke-wire","rubber","polypropylene","soft-pvc","cloth-tape","bare-steel","saddle-vinyl"]
NOTES=text("A small 16-inch bicycle stands on two stabiliser wheels: white faded tubes between black tyre rings, a toned chain case with its rear corner broken out, a tall black riser bar with one odd grey grip and a white bell.","Ein kleines 16-Zoll-Fahrrad steht auf zwei Stützrädern: weiße, verblichene Rohre zwischen schwarzen Reifenringen, ein getönter Kettenkasten mit ausgebrochener hinterer Ecke, ein hoher schwarzer Bügellenker mit einem fremden grauen Griff und weißer Klingel.")
DECISIONS=bilingual_decisions([["Black tyre rings with eight tapered spokes round white hubs; four white frame tubes with black paint chips, black stays, fork, cranks, pedals and riser bar; toned chain case with black broken corner, crack and three scuff strokes; black saddle with a white tape band; the replaced left grip toned and thicker, white bell, brake lever and cable; black stabiliser discs with white caps on black struts.","Schwarze Reifenringe mit acht spitz zulaufenden Speichen um weiße Naben; vier weiße Rahmenrohre mit schwarzen Lackabplatzern, schwarze Streben, Gabel, Kurbeln, Pedale und Bügellenker; getönter Kettenkasten mit schwarzer Bruchecke, Riss und drei Schürfstrichen; schwarzer Sattel mit weißem Klebeband; der ersetzte linke Griff getönt und dicker, weiße Klingel, Bremshebel und Zug; schwarze Stützradscheiben mit weißen Kappen an schwarzen Streben."],["Everything slender turns into black strokes at true width: tyre rings with two spokes, frame, fork and bar; the chain case is the white plane with its black broken corner; white tape band on the saddle, white replaced grip, black bell.","Alles Schlanke wird zum schwarzen Strich in wahrer Breite: Reifenringe mit zwei Speichen, Rahmen, Gabel und Lenker; der Kettenkasten ist die weiße Fläche mit schwarzer Bruchecke; weißes Klebeband am Sattel, weißer Ersatzgriff, schwarze Klingel."],["Two black rings with a hub dot, the frame triangle, seat stays, fork and riser bar as black strokes, the white chain case, black saddle, pedals and stabiliser discs.","Zwei schwarze Ringe mit Nabenpunkt, Rahmendreieck, Sitzstreben, Gabel und Bügellenker als schwarze Striche, der weiße Kettenkasten, schwarzer Sattel, Pedale und Stützradscheiben."],["A sign: two black discs joined by three black strokes and the black case slab, one stroke for fork and steerer under the bar, saddle block, pedal bar and the two small stabiliser discs.","Ein Zeichen: zwei schwarze Scheiben, verbunden durch drei schwarze Striche und die schwarze Kastenplatte, ein Strich für Gabel und Schaft unter dem Lenker, Sattelklotz, Pedalstab und die zwei kleinen Stützradscheiben."]],["True 405 mm wheels 730 mm apart under a bar 755 mm high and 500 mm wide; the bar stands half again as high as the saddle, the stabilisers splay to 436 mm.","Wahre 405-mm-Räder mit 730 mm Achsabstand unter einem 755 mm hohen und 500 mm breiten Lenker; der Lenker steht anderthalbmal so hoch wie der Sattel, die Stützräder spreizen auf 436 mm."],["Rims merge with the tyres, twelve of twenty spokes, brake clamp, drivetrain inside the case, mitres and bends of the tubes; chips and scuffs only on the right side.","Felgen verschmelzen mit den Reifen, zwölf von zwanzig Speichen, Bremsschelle, Antrieb im Kasten, Gehrungen und Biegungen der Rohre; Abplatzer und Schürfspuren nur auf der rechten Seite."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50 hub-f wheel-f W z/2 1 430,202.5,-45,20,20 430,202.5,45,20,20
50 hub-r wheel-r W z/2 1 -300,202.5,-34,27,27 -300,202.5,34,27,27
100/200 hub-f wheel-f K z/2 1 430,202.5,-45,20,20 430,202.5,45,20,20
100/200 hub-r wheel-r K z/2 1 -300,202.5,-34,27,27 -300,202.5,34,27,27
500 disc-f wheel-f K z/2 3 430,202.5,-24,202.5,202.5 430,202.5,24,202.5,202.5
500 disc-r wheel-r K z/2 3 -300,202.5,-24,202.5,202.5 -300,202.5,24,202.5,202.5
50/100 bb-shell frame K z/2 0 0,215,-34,20,20 0,215,34,20,20
50 chain-case frame L x/12 4 -340,212,-42,14,8 -335,212,-42,28,8 -322,212,-42,41,8 -305,212,-42,48,8 -290,212,-42,50,8 -195,212,-42,62,8 -100,212,-42,74.5,8 0,212,-42,87,8 30,212,-42,82,8 55,212,-42,67,8 72,212,-42,49,8 83,212,-42,26,8 87,212,-42,8,8
100 chain-case frame W x/12 4 -338,212,-42,20,8 -318,212,-42,44,8 -290,212,-42,50,8 -145,212,-42,68.5,8 0,212,-42,87,8 45,212,-42,74,8 75,212,-42,44,8 87,212,-42,12,8
200 chain-case frame W x/12 4 -335,212,-45,30,15 -290,212,-45,50,15 -145,212,-45,68.5,15 0,212,-45,87,15 60,212,-45,62,15 87,212,-45,20,15
500 chain-case frame K x/12 4 -330,212,-42,46,18 0,212,-42,86,18 80,212,-42,40,18
50/100 case-break frame K x/12 4 -336,186,-51,16,1.5 -270,164,-51,3,1.5
50/100 stab-wheel-r frame K z/2 5 -300,60,-218,60,60 -300,60,-190,60,60
50/100 stab-wheel-l frame K z/2 5 -300,60,190,60,60 -300,60,218,60,60
200/500 stab-wheel-r frame K z/2 5 -300,60,-220,60,60 -300,60,-190,60,60
200/500 stab-wheel-l frame K z/2 5 -300,60,190,60,60 -300,60,220,60,60
50 stab-cap-r frame W z/2 1 -300,60,-220,16,16 -300,60,-218,16,16
50 stab-cap-l frame W z/2 1 -300,60,218,16,16 -300,60,220,16,16
50/100/200 crank-arm-r crank K x/12 1 -12,215,-64,10,6 112,215,-64,10,6
50/100/200 crank-arm-l crank K x/12 1 -112,215,46,10,6 12,215,46,10,6
50/100 spindle crank K z/2 1 0,215,-70,8,8 0,215,52,8,8
500 pedal-bar crank K z/2 1 0,215,-145,11,11 0,215,127,11,11
50/100/200 pedal-r pedal-r K x/12 4 58,215,-107.5,11,37.5 142,215,-107.5,11,37.5
50/100/200 pedal-l pedal-l K x/12 4 -142,215,89.5,11,37.5 -58,215,89.5,11,37.5
50/100 saddle saddle K x/2.6 8 -203,514,0,16,58 -150,514,0,22,70 -50,514,0,19,38 17,514,0,12,16
200 saddle saddle K x/2.6 8 -203,514,0,18,60 -140,514,0,22,70 17,514,0,13,18
500 saddle saddle K x/12 8 -200,512,0,24,40 10,512,0,24,40
50/100 saddle-tape saddle W x/2.6 6 -180,514,0,21,67.5 -152,514,0,23.5,71.5
50 saddle-clamp saddle K x/12 1 -118,487,0,9,15 -68,487,0,9,15
50 chip-1 frame K z/12 7 118,305,-17.5,9,6 118,305,-16,9,6
50 chip-2 frame K z/12 7 176,350,-17.5,6,5 176,350,-16,6,5
50 chip-3 frame K z/12 7 72,270,-17.5,5,5 72,270,-16,5,5
50 chip-4 frame K z/12 7 120,445,-15.5,7,5 120,445,-14,7,5
50/100 grip-r steer K z/2 5 223.2,755.1,-250,16,16 223.2,755.1,-155,16,16
50 grip-l steer L z/2 5 223.2,755.1,165,19,19 223.2,755.1,250,19,19
100 grip-l steer W z/2 5 223.2,755.1,165,19,19 223.2,755.1,250,19,19
200 bar-top-r steer K z/2 1 223.2,755.1,-250,11,11 223.2,755.1,-120,11,11
200 bar-top-l steer K z/2 1 223.2,755.1,120,11,11 223.2,755.1,250,11,11
500 handlebar steer K z/2 1 223.2,755.1,-250,11,11 223.2,755.1,250,11,11
"""
TUBES="""
50 head-tube frame W 0 17 307,425,0 266,531,0
50 down-tube frame W 0 16 296,443,0 4,217,0
50 top-tube frame W 0 14 272,505,0 -56,376,0
50 seat-tube frame W 0 14 0,215,0 -78,442,0
100/200 head-tube frame K 0 17 307,425,0 266,531,0
100/200/500 down-tube frame K 0 16 296,443,0 4,217,0
100/200/500 top-tube frame K 0 14 272,505,0 -56,376,0
100/200 seat-tube frame K 0 14 0,215,0 -78,442,0
500 seat-tube frame K 0 14 0,215,0 -93,485,0
50/100 chainstay-r frame K 0 8 -12,215,-26 -300,202.5,-58
50/100 chainstay-l frame K 0 8 -12,215,26 -300,202.5,58
50/100/200 seatstay-r frame K 0 7 -62,395,-16 -300,202.5,-58
50/100/200 seatstay-l frame K 0 7 -62,395,16 -300,202.5,58
50 axle-r wheel-r K 1 6 -300,202.5,-88 -300,202.5,88
50 axle-f wheel-f K 1 6 430,202.5,-62 430,202.5,62
50/100/200 seat-post seatpost K 1 11 -65,404,0 -93,485,0
50/100/200/500 stab-strut-r stab-r K 1 9 -300,202.5,-64 -300,60,-205
50/100/200/500 stab-strut-l stab-l K 1 9 -300,202.5,64 -300,60,205
"""
STEER="""
50/100/200 steerer steer K 1 11 0,0,0 235,0,0
50/100/200 fork-crown steer K 0 13 0,0,-50 0,0,50
50/100/200 fork-blade-r steer K 0 10 0,0,-50 -240.5,-35,-50
50/100/200 fork-blade-l steer K 0 10 0,0,50 -240.5,-35,50
500 fork steer K 0 14 -240.5,-35,0 350,-40,0
50/100 stem steer K 1 11 230,0,0 230,-51,0
50/100/200 bar-centre steer K 1 11 230,-40,-55 230,-40,55
50/100/200 bar-riser-r steer K 1 11 230,-40,-50 350,-40,-130
50/100/200 bar-riser-l steer K 1 11 230,-40,50 350,-40,130
50/100 bar-top-r steer K 1 11 350,-40,-120 350,-40,-160
50/100 bar-top-l steer K 1 11 350,-40,120 350,-40,170
50 brake-lever steer K 1 5 345,-62,-148 336,-85,-236
50 brake-cable-0 steer K 5 3 343,-66,-146 290,-85,-100
50 brake-cable-1 steer K 5 3 290,-85,-100 150,-60,-45
50 brake-cable-2 steer K 5 3 150,-60,-45 16,-34,-30
"""
LEANS="""
50 bell steer W 1 2 358,-40,122,24,24 374,-40,122,26,26 388,-40,122,16,16
100/200 bell steer K 1 2 358,-40,122,24,24 374,-40,122,26,26 388,-40,122,16,16
50/100 caliper steer K 1 12 -78,-21,0,7,34 14,-21,0,9,34
"""
RINGS={"50":16,"100":12,"200":10}
SPOKES={"50":((8,4,18),(22,45)),"100":((2,10,20),(35,110))}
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
def tube(k,id,bone,ink,material,a,b,r,t=None,local=False,role="body"):
    """🥢️ A round member between two typed points in millimetres at its true radius, in the rest pose or in the frame of its bone."""
    t=r if t is None else t
    a,b=[tuple(v/1000 for v in p) for p in (a,b)]
    r,t=r/1000,t/1000
    wa,wb=(k.W(bone,a),k.W(bone,b)) if local else (a,b)
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-wa[2],t-wb[2]),max(wa[0]+r,wb[0]+t),max(wa[1]+r,wb[1]+t)),role=role,local=local,material=material)
def tubes(k,s,table,local):
    for row in table.strip().splitlines():
        limits,id,bone,ink,slot,r,a,b=row.split()
        if s in limits.split("/"):
            tube(k,id,bone,ink,M[int(slot)],[float(v) for v in a.split(",")],[float(v) for v in b.split(",")],float(r),local=local)
def leans(k,s,table):
    """🪜️ Parts on the raked steering axis, typed in the frame of the bone: sections `u,v,w,half v,half w` in millimetres up the steerer."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,slot,exp,sections=row.split(maxsplit=6)
        if s not in limits.split("/"):
            continue
        rows=[tuple(float(v)/1000 for v in section.split(",")) for section in sections.split()]
        world=[k.W(bone,(u,v+a*hv,w+b*hw)) for u,v,w,hv,hw in rows for a in (-1,1) for b in (-1,1)]
        k.limb(id,bone,SWATCH[ink],rows,e=float(exp),z=(max(-p[2] for p in world),max(p[0] for p in world),max(p[1] for p in world)),material=M[int(slot)])
def wheel(k,s,name,x):
    """⭕️ A tyre as a ring of straight round segments about the axle and a few tapered spokes, all on the bone of the wheel."""
    at=lambda radius,degrees:(x+radius*math.cos(math.radians(degrees)),202.5+radius*math.sin(math.radians(degrees)),0)
    count=RINGS[s]
    for i in range(count):
        tube(k,f"tyre-{name}-{i}","wheel-"+name,"K",M[3],at(178,360*i/count),at(178,360*(i+1)/count),24.5)
    if s in SPOKES:
        (spokes,peak,start),turns=SPOKES[s]
        for i in range(spokes):
            angle=turns[name=="r"]+360*i/spokes
            tube(k,f"spoke-{name}-{i}","wheel-"+name,"K",M[2],at(start,angle),at(153,angle),peak,0,role="texture")
def figure(k,s):
    if s!="500":
        wheel(k,s,"f",430)
        wheel(k,s,"r",-300)
    plates(k,s,M,PLATES)
    tubes(k,s,TUBES,False)
    tubes(k,s,STEER,True)
    leans(k,s,LEANS)
    if s=="50":
        stroke(k,"case-crack","frame","K",M[4],"-272,166,-51,4 -205,200,-51,0")
        stroke(k,"case-scuff-1","frame","K",M[4],"-150,226,-51,4 -122,266,-51,0")
        stroke(k,"case-scuff-2","frame","K",M[4],"-128,222,-51,4 -103,258,-51,0")
        stroke(k,"case-scuff-3","frame","K",M[4],"-108,226,-51,4 -90,252,-51,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
