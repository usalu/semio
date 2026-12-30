"""🎼️ Four orchestra chairs stacked with a fan of white backs behind stepped white seats on black tubes, and on the top seat a pile of four folded music stands: black tubes and legs, white desk plates with toned booklets and bent corners overhanging the front."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-music-stands-and-chairs"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["painted-steel","beech-plywood","upholstery","black-plastic","nickel-steel","lacquered-steel","paper"]
NOTES=text("Four stacked orchestra chairs with white seats and backs on black tubes carry a pile of four folded music stands: black tubes and legs, white desk plates with toned booklets and bent corners.","Vier gestapelte Orchesterstühle mit weißen Sitzen und Lehnen auf schwarzen Rohren tragen einen Stoß aus vier gefalteten Notenpulten: schwarze Rohre und Beine, weiße Pultplatten mit getönten Heften und verbogenen Ecken.")
DECISIONS=bilingual_decisions([["Per chair six black tubes, two rails and two stretchers at 20 mm, a white seat pad on a black board edge, a white raked back, a light-toned worn patch of its own size at the seat front and a black inventory label of its own place on the back; per stand black outer and inner tube, clamp with wing screw, end piece and sleeve, three black legs with their struts, a white head, a white desk plate with a top strip, each corner bent by its own angle (toned from 10 degrees), a toned booklet with a black fold under the white folded ledge, one black enamel chip on the rim and one white sheen on a leg, each in its own place.","Je Stuhl sechs schwarze Rohre, zwei Zargen und zwei Streben mit 20 mm, ein weißes Sitzpolster auf schwarzer Plattenkante, eine weiße geneigte Lehne, vorn am Sitz ein hell getönter Abriebfleck eigener Größe und auf der Lehne ein schwarzes Inventaretikett an eigener Stelle; je Pult schwarzes Außen- und Innenrohr, Klemme mit Flügelschraube, Endstück und Muffe, drei schwarze Beine mit ihren Streben, ein weißer Kopf, eine weiße Pultplatte mit Oberstreifen, jede Ecke um ihren eigenen Winkel verbogen (ab 10 Grad getönt), ein getöntes Heft mit schwarzem Falz unter der weißen Klappleiste, ein schwarzer Lackabplatzer am Rand und ein weißer Glanz auf einem Bein, jeweils an eigener Stelle."],["Per chair six tubes and two rails, the seat as one white slab, the white back, the worn patch and the label; per stand the two tubes, black head and sleeve, three legs, white plate and strip with only the corners bent by 25 and 30 degrees in tone, toned booklet and white ledge.","Je Stuhl sechs Rohre und zwei Zargen, der Sitz als eine weiße Platte, die weiße Lehne, Abriebfleck und Etikett; je Pult die zwei Rohre, schwarzer Kopf und Muffe, drei Beine, weiße Platte und Streifen mit nur den um 25 und 30 Grad verbogenen Ecken im Ton, getöntes Heft und weiße Leiste."],["Per chair six black tubes at true section, the seat as a white block of 80 mm resting on the one below, the back as a white slab; per stand tube, inner tube and three legs as black strokes, the desk as one white sheet with its ledge and the booklet as the one light tone.","Je Stuhl sechs schwarze Rohre in wahrem Querschnitt, der Sitz als weißer 80-mm-Block auf dem unteren ruhend, die Lehne als weiße Platte; je Pult Rohr, Innenrohr und drei Beine als schwarze Striche, das Pult als ein weißes Blech mit Leiste und das Heft als der eine helle Ton."],["A sign: four white seat slabs stepped as one white block under one white fan of four backs on black strokes, on top the four desks as one white block of 37 mm slabs on the black tube ends; each white mass has one outline.","Ein Zeichen: vier weiße Sitzplatten gestuft als ein weißer Block unter einem weißen Fächer aus vier Lehnen auf schwarzen Strichen, obenauf die vier Pulte als ein weißer Block aus 37-mm-Platten auf den schwarzen Rohrenden; jede weiße Masse hat einen Umriss."]],["True seat of 420 by 410 mm at 470 mm, stack pitch 80 and 40 mm, back top at 840 mm, desk of 330 by 480 mm, tubes of 20, 16, 12 and 10 mm at their true section; sheets drawn 3 mm thick.","Wahrer Sitz von 420 auf 410 mm in 470 mm Höhe, Stapelschritt 80 und 40 mm, Lehnenoberkante 840 mm, Pult 330 auf 480 mm, Rohre mit 20, 16, 12 und 10 mm in wahrem Querschnitt; Bleche 3 mm dick gezeichnet."],["Glides, buffers, tube plugs, foot caps, tube bends, desk perforation, the plywood back board as its own layer.","Gleiter, Puffer, Rohrstopfen, Fußkappen, Rohrbögen, Pultlochung, die Sperrholzlehne als eigene Schicht."])
VOLUME_DECISIONS=DECISIONS
CHAIR="""
50 front-leg-l-* chair-* K rod 0 body 200,10,225,10 170,410,225,10
100/200/500 front-leg-l-* chair-* K rod 0 detail 200,10,225,10 170,410,225,10
50 front-leg-r-* chair-* K rod 0 body 200,10,-225,10 170,410,-225,10
100/200/500 front-leg-r-* chair-* K rod 0 detail 200,10,-225,10 170,410,-225,10
50 back-leg-l-* chair-* K rod 0 body -240,10,225,10 -170,410,225,10
100/200 back-leg-l-* chair-* K rod 0 detail -240,10,225,10 -170,410,225,10
50 back-leg-r-* chair-* K rod 0 body -240,10,-225,10 -170,410,-225,10
100/200 back-leg-r-* chair-* K rod 0 detail -240,10,-225,10 -170,410,-225,10
50 upright-l-* chair-* K rod 0 body -170,410,225,10 -262,840,225,10
100/200 upright-l-* chair-* K rod 0 detail -170,410,225,10 -262,840,225,10
50 upright-r-* chair-* K rod 0 body -170,410,-225,10 -262,840,-225,10
100/200 upright-r-* chair-* K rod 0 detail -170,410,-225,10 -262,840,-225,10
500 back-frame-l-* chair-* K y/2 0 detail -240,10,225,10,10 -170,410,225,10,10 -264,850,225,10,10
500 back-frame-r-* chair-* K y/2 0 detail -240,10,-225,10,10 -170,410,-225,10,10 -264,850,-225,10,10
50 front-rail-* chair-* K rod 0 body 170,410,-215,10 170,410,215,10
100 front-rail-* chair-* K rod 0 detail 170,410,-215,10 170,410,215,10
50 back-rail-* chair-* K rod 0 body -170,410,-215,10 -170,410,215,10
100 back-rail-* chair-* K rod 0 detail -170,410,-215,10 -170,410,215,10
50 stretcher-l-* chair-* K rod 0 body -170,410,150,10 170,410,150,10
50 stretcher-r-* chair-* K rod 0 body -170,410,-150,10 170,410,-150,10
50 seat-board-* chair-* K y/12 1 body 0,420,0,210,205 0,430,0,210,205
50 seat-pad-* chair-* W y/12 2 body 0,430,0,210,205 0,470,0,210,205
100 seat-pad-* chair-* W y/12 2 body 0,420,0,210,205 0,470,0,210,205
200 seat-pad-* chair-* W y/12 2 body 0,390,0,210,215 0,470,0,210,215
50/100 back-* chair-* W y/12 2 body -206.4,640,0,17.9,213 -247.5,832,0,17.9,213
200 back-* chair-* W y/12 2 detail -206.4,640,0,17.9,213 -247.5,832,0,17.9,213
"""
STAND="""
50 outer-* stand-* K rod 4 body -17,0,0,8 467,0,0,8
100 outer-* stand-* K rod 4 detail -17,0,0,8 467,0,0,8
200/500 outer-* stand-* K rod 4 detail -22,0,0,8 467,0,0,8
50 end-* stand-* K rod 4 body -18,0,0,12 -17,0,0,12
50 clamp-* stand-* K rod 4 body 457,0,0,12 463,0,0,12
50 wing-* stand-* K z/12 3 body 460,0,12,6,4 460,0,36,6,4
50 inner-* inner-* K rod 4 body 1,0,0,6 489,0,0,6
100 inner-* inner-* K rod 4 detail 1,0,0,6 489,0,0,6
200/500 inner-* inner-* K rod 4 detail 1,0,0,6 512,0,0,6
50 head-* inner-* W x/12 4 body 495,2,0,17,15 535,2,0,17,15
100 head-* inner-* K x/12 4 body 495,2,0,17,15 535,2,0,17,15
50 sleeve-* sleeve-* K rod 4 body 252,0,0,12 258,0,0,12
100 sleeve-* sleeve-* K rod 4 detail 252,0,0,12 258,0,0,12
50 leg-a-* leg-*-a K rod 4 body 250,14,0,5 -92,14,0,5
100/200/500 leg-a-* leg-*-a K rod 4 detail 250,14,0,5 -92,14,0,5
50 leg-b-* leg-*-b K rod 4 body 250,-7,12.1,5 -92,-7,12.1,5
100/200/500 leg-b-* leg-*-b K rod 4 detail 250,-7,12.1,5 -92,-7,12.1,5
50 leg-c-* leg-*-c K rod 4 body 250,-7,-12.1,5 -92,-7,-12.1,5
100/200/500 leg-c-* leg-*-c K rod 4 detail 250,-7,-12.1,5 -92,-7,-12.1,5
50 strut-a-* strut-*-a K rod 4 body -21,14,0,4 111,14,0,4
50 strut-b-* strut-*-b K rod 4 body -21,-7,12.1,4 111,-7,12.1,4
50 strut-c-* strut-*-c K rod 4 body -21,-7,-12.1,4 111,-7,-12.1,4
50/100 plate-* desk-* W y/12 5 body 375,19,0,145,240 375,22,0,145,240
200 plate-* desk-* W y/12 5 detail 395,19,0,165,240 395,22,0,165,240
50/100 booklet-* desk-* L y/12 6 body 380.5,22,0,148.5,210 380.5,24,0,148.5,210
200 booklet-* desk-* L y/12 6 detail 380.5,22,0,148.5,210 380.5,24,0,148.5,210
50 fold-* desk-* K rod 6 texture 236,24,0,4 526,24,0,0
50/100 ledge-* ledge-* W y/12 5 body 247.5,24,0,17.5,240 247.5,25,0,17.5,240
200 ledge-* ledge-* W y/12 5 detail 247.5,24,0,17.5,240 247.5,25,0,17.5,240
"""
EARS={1:(18,4),2:(0,25),3:(10,10),4:(30,0)}
WEAR={1:(-30,55,120),2:(30,60,130),3:(-25,48,105),4:(35,62,128)}
LABEL={1:(120,722),2:(95,716),3:(132,730),4:(108,720)}
SHEEN={1:(-20,200),2:(60,240),3:(-70,150),4:(0,230)}
CHIP={1:(300,228,26),2:(430,-226,30),3:(250,-229,25),4:(470,227,34)}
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
    """🖌️ As the library stroke, with the same true depth for the side elevation; with two equal radii it is a round rod."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def moved(sections,dx,dy):
    """↔️ Sections typed about the floor point of a chair or the lower tube end of a stand, set where that one rests in the stack."""
    out=[]
    for section in sections.split():
        v=[float(n) for n in section.split(",")]
        out.append(",".join(f"{n:g}" for n in [v[0]+dx,v[1]+dy]+v[2:]))
    return " ".join(out)
def piece(k,id,bone,ink,kind,slot,role,sections,dx,dy):
    """🧩️ One part: a round rod or tapered stroke (`rod`) or a section loft with its axis and exponent."""
    sections=moved(sections,dx,dy)
    if kind=="rod":
        stroke(k,id,bone,ink,M[slot],sections,role=role)
    else:
        axis,_,exponent=kind.partition("/")
        profile(k,id,bone,ink,axis,M[slot],sections,exp=float(exponent),role=role)
def sheet(k,s,table,n,dx,dy):
    """🗂️ One row per part of the chair or stand number n: scales, id, bone, ink, kind, material, role, sections in millimetres."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,kind,slot,role,sections=row.split(maxsplit=7)
        if s in limits.split("/"):
            piece(k,id.replace("*",str(n)),bone.replace("*",str(n)),ink,kind,int(slot),role,sections,dx,dy)
def slab(k,id,bone,slot,sections,dx,dy,line):
    """🪧️ A white slab of the 1:500 sign: stacked slabs touch and read as one white mass with one outline, because each is drawn twice, once with its key line under every white and once without a key line at its own depth; `line` = how far the upper white ends inside the key line ahead, how far the lower one stands out ahead and above, how far the upper one ends inside sideways."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in (map(float,section.split(",")) for section in moved(sections,dx,dy).split())]
    inside,ahead,up,aside=(v/1000 for v in line)
    order=(max(row[4] for row in rows),max(row[0]+row[3] for row in rows),rows[-1][1])
    if k.m:
        k.m.loft(id,bone,"white","y",rows,exponent=12,role="detail",material=M[slot])
    grow=(-up,)+(0,)*(len(rows)-2)+(up,)
    k.loft(id+"-line",bone,"white","y",[(x,y+g,z,r+ahead,t) for (x,y,z,r,t),g in zip(rows,grow)],e=12,z=tuple(v-.25 for v in order),role="detail",d3=False)
    k.loft(id,bone,"white","y",[(x,y,z,r-inside,t-aside) for x,y,z,r,t in rows],e=12,z=order,role="texture",d3=False)
def chair(k,s,n):
    """🪑️ Chair n of the stack, 40 mm ahead and 80 mm above the one below, with its own worn patch and label."""
    dx,dy,bone=40*(n-1),80*(n-1),f"chair-{n}"
    sheet(k,s,CHAIR,n,dx,dy)
    if s=="500":
        slab(k,f"seat-pad-{n}",bone,2,"0,390,0,220,215 0,470,0,220,215",dx,dy,(15,0,15,15))
        slab(k,f"back-{n}",bone,2,"-203.9,640,0,25.6,238 -245,832,0,25.6,238",dx,dy,(0,10,15,15))
    if s in ("50","100"):
        z,r,t=WEAR[n]
        top=471 if s=="50" else 473
        piece(k,f"seat-wear-{n}",bone,"L","y/12",2,"texture",f"{190-r},470,{z},{r},{t} {190-r},{top},{z},{r},{t}",dx,dy)
        z,y=LABEL[n]
        x=lambda h:-175.1-(h-410)*.214-1.5
        piece(k,f"label-{n}",bone,"K","y/12",6,"texture",f"{x(y):.1f},{y},{z},1.5,30 {x(y+30):.1f},{y+30},{z},1.5,30",dx,dy)
def stand(k,s,n):
    """🎼️ Stand n of the pile, 37 mm above the one below, with its own bent corners, enamel chip and sheen."""
    dy,desk=723+37*(n-1),f"desk-{n}"
    sheet(k,s,STAND,n,0,dy)
    if s=="500":
        slab(k,f"plate-{n}",desk,5,"377.5,19,0,182.5,240 377.5,56,0,182.5,240",0,dy,(15,0,15,15))
    if s in ("200","500"):
        return
    least=1 if s=="50" else 25
    left,right=EARS[n]
    z0,z1=(-240 if right<least else -40),(240 if left<least else 40)
    piece(k,f"top-strip-{n}",desk,"W","y/12",5,"body",f"540,19,{(z0+z1)/2:g},20,{(z1-z0)/2:g} 540,22,{(z0+z1)/2:g},20,{(z1-z0)/2:g}",0,dy)
    for side,sign,angle in (("l",1,left),("r",-1,right)):
        if angle>=least:
            a=math.radians(angle)
            piece(k,f"ear-{n}-{side}",desk,"L" if angle>=10 else "W","x/12",5,"body",f"520,20.5,{sign*140},1.5,100 {520+40*math.cos(a):.1f},{20.5-40*math.sin(a):.1f},{sign*140},1.5,100",0,dy)
    if s=="50":
        a,b=SHEEN[n]
        piece(k,f"sheen-{n}",f"leg-{n}-c","W","rod",4,"texture",f"{a},-7,-15.5,4 {b},-7,-15.5,0",0,dy)
        x,z,length=CHIP[n]
        piece(k,f"chip-{n}",desk,"K","x/12",5,"texture",f"{x},22.3,{z},.6,3 {x+length},22.3,{z},.6,11",0,dy)
def figure(k,s):
    for n in (1,2,3,4):
        chair(k,s,n)
    for n in (1,2,3,4):
        stand(k,s,n)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
