"""🪨️ Ten travertine cladding slabs lean in two packs against the black posts of a timber A-rack: white stone on edge with black lath joints and anchor slots, the offered slab turning its soiled, toned face to the viewer with the white ghost of a removed sign, four drill holes and black soiling runs from the top edge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-stone-cladding-slabs"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["travertine-weathered","travertine-sawn","rack-softwood"]
NOTES=text("Ten travertine cladding slabs lean in two packs against the black posts of a timber A-rack: white stone on edge with black lath joints and anchor slots, the offered slab turning its soiled, toned face to the viewer with the white ghost of a removed sign, four drill holes and black soiling runs from the top edge.","Zehn Travertin-Fassadenplatten lehnen in zwei Paketen an den schwarzen Pfosten eines hölzernen A-Bocks: weißer Stein auf der Kante mit schwarzen Leistenfugen und Ankerschlitzen, die angebotene Platte zeigt ihre verschmutzte, getönte Sichtseite mit dem weißen Abdruck eines entfernten Schilds, vier Bohrlöchern und schwarzen Schmutzläufern von der Oberkante.")
DECISIONS=bilingual_decisions([["Every slab a white plate at true thickness with two black anchor slots in its top edge, black spacer laths as the joints, the soiled outer faces of both packs toned; on the offered slab the white sign ghost, four black drill holes, five tapered soiling runs and the chipped corner as a black wedge, two runs on the far face; black posts and seat wedges, white ridge and base rails, toned sleepers with a grain stroke on each end.","Jede Platte eine weiße Scheibe in wahrer Dicke mit zwei schwarzen Ankerschlitzen in der Oberkante, schwarze Abstandsleisten als Fugen, die verschmutzten Außenseiten beider Pakete getönt; auf der angebotenen Platte der weiße Schildabdruck, vier schwarze Bohrlöcher, fünf spitze Schmutzläufer und die abgeplatzte Ecke als schwarzer Keil, zwei Läufer auf der hinteren Sichtseite; schwarze Pfosten und Sitzkeile, weißer First und weiße Längsriegel, getönte Schwellen mit je einem Maserstrich am Ende."],["Each pack as two white double plates with one black joint, the offered slab a black plate at true thickness under its toned face with the white ghost and two heavy runs, the far face toned; black posts and wedges, white ridge and rails, toned sleepers.","Jedes Paket als zwei weiße Doppelplatten mit einer schwarzen Fuge, die angebotene Platte eine schwarze Scheibe in wahrer Dicke unter ihrer getönten Sichtseite mit weißem Abdruck und zwei kräftigen Läufern, die hintere Sichtseite getönt; schwarze Pfosten und Keile, weißer First und Riegel, getönte Schwellen."],["Two white blocks, the far one with a black shadow face, the offered slab black with the toned face and the white ghost; rack as black strokes.","Zwei weiße Blöcke, der hintere mit schwarzer Schattenfläche, die angebotene Platte schwarz mit getönter Sichtseite und weißem Abdruck; Bock als schwarze Striche."],["A sign: two white packs astride a black A, the toned slab face towards the viewer.","Ein Zeichen: zwei weiße Pakete rittlings auf einem schwarzen A, die getönte Plattenseite zum Betrachter."]],["True 900 by 600 by 30 mm slabs leaning 8 degrees, four and one on the near side and five on the far side with 12 mm laths, on a rack 960 mm wide and 840 mm high; the packs are a fifth as thick as they are high.","Wahre Platten 900 mal 600 mal 30 mm, 8 Grad geneigt, vier und eine vorn und fünf hinten mit 12-mm-Leisten, auf einem Bock 960 mm breit und 840 mm hoch; die Pakete sind ein Fünftel so dick wie hoch.",],["Travertine bedding and pores, the slots in the bottom edges, the hollows of the drill holes, nails of the rack; from 1:100 on single stock slabs, laths, slots, holes and the chip, from 1:200 on the runs and base rails, at 1:500 the wedges and the ghost.","Travertinlagen und Poren, die Schlitze der Unterkanten, die Tiefe der Bohrlöcher, Nägel des Bocks; ab 1:100 einzelne Lagerplatten, Leisten, Schlitze, Löcher und Abplatzung, ab 1:200 Läufer und Längsriegel, bei 1:500 Keile und Abdruck."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 sleeper-rear rack L z/12 2 100,40,-480,50,40 100,40,480,50,40
50/100 sleeper-front rack L z/12 2 800,40,-480,50,40 800,40,480,50,40
200/500 sleeper-rear rack K z/12 2 100,40,-480,50,40 100,40,480,50,40
200/500 sleeper-front rack K z/12 2 800,40,-480,50,40 800,40,480,50,40
50/100 rail-near rack W x/12 2 150,40,-390,40,30 750,40,-390,40,30
50/100 rail-far rack W x/12 2 150,40,390,40,30 750,40,390,40,30
50/100/200 wedge-rear-near rack K z/12 2 100,109,-424,50,29 100,90,-157,50,10
50/100/200 wedge-rear-far rack K z/12 2 100,90,157,50,10 100,109,424,50,29
50/100/200 wedge-front-near rack K z/12 2 800,109,-424,50,29 800,90,-157,50,10
50/100/200 wedge-front-far rack K z/12 2 800,90,157,50,10 800,109,424,50,29
all post-rear-near rack K y/12 2 100,80,-128.5,40,30.5 100,780,-30.5,40,30.5
all post-rear-far rack K y/12 2 100,80,128.5,40,30.5 100,780,30.5,40,30.5
all post-front-near rack K y/12 2 800,80,-128.5,40,30.5 800,780,-30.5,40,30.5
all post-front-far rack K y/12 2 800,80,128.5,40,30.5 800,780,30.5,40,30.5
50/100 ridge rack W x/12 2 50,810,0,30,70 850,810,0,30,70
200/500 ridge rack K x/12 2 50,810,0,30,70 850,810,0,30,70
"""
LEANS="""
100 stock-a-inner stack-a W 1 0,300,41,300,37 900,300,41,300,37
100 stock-a-joint stack-a K 2 6,300,-6,294,10 894,300,-6,294,10
100 stock-a-outer stack-a W 1 0,300,-53,300,37 900,300,-53,300,37
100 stock-b-inner stack-b W 1 0,300,-55,300,44 900,300,-55,300,44
100 stock-b-joint stack-b K 2 6,300,0,294,11 894,300,0,294,11
100 stock-b-outer stack-b W 1 0,300,55,300,44 900,300,55,300,44
100 face-b stack-b L 0 0,300,100.5,300,1.5 900,300,100.5,300,1.5
200/500 stock-a stack-a W 1 0,300,0,300,78 900,300,0,300,78
200/500 stock-b stack-b W 1 0,300,0,300,99 900,300,0,300,99
200 shade-b stack-b K 0 0,300,104,300,5 900,300,104,300,5
50 slab-body slab W 1 0,0,0,300,15 900,0,0,300,15
100/200 slab-body slab K 1 0,0,0,300,15 900,0,0,300,15
500 slab-body slab W 1 0,0,-12.5,300,27.5 900,0,-12.5,300,27.5
50 slab-face slab L 0 0,0,-16,300,1 900,0,-16,300,1
100 slab-face slab L 0 0,0,-17,300,2 900,0,-17,300,2
200 slab-face slab L 0 0,0,-20,300,5 900,0,-20,300,5
500 slab-face slab L 0 0,0,-50,300,10 900,0,-50,300,10
50 slab-ghost slab W 0 300,0,-17.5,100,.5 600,0,-17.5,100,.5
100 slab-ghost slab W 0 300,0,-20,100,1 600,0,-20,100,1
200 slab-ghost slab W 0 300,0,-27,100,2 600,0,-27,100,2
50 slab-chip slab K 1 864,298,-16,2,3 900,286,-16,14,3
"""
A_SLABS=(63,21,-21,-63)
A_LATHS=(42,0,-42,-84)
B_SLABS=(-84,-42,0,42,84)
B_LATHS=(-63,-21,21,63)
SLOTS=(140,680)
LATHS=(200,700)
HOLES=((330,70),(570,70),(330,-70),(570,-70))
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
def depth(k,bone,points,top=0.0):
    """📏️ The paint order of points on a leaning pack: in the elevation along the thickness of the pack, so that a mark high on a face stays above it; ahead in the front view; up in the plan, with `top` for a mark lying in a top edge."""
    w=k.frames[bone]["w"]
    world=[k.W(bone,p) for p in points]
    return (max(-(p[1]*w[1]+p[2]*w[2]) for p in world),max(p[0] for p in world),max(p[1] for p in world)+top)
def lean(k,id,bone,ink,slot,rows,role="body",top=0.0):
    """🪜️ One part of a leaning pack typed in the frame of its bone in millimetres: sections `u,v,w,half v,half w` along the slab."""
    rows=[tuple(v/1000 for v in row) for row in rows]
    corners=[(u,v+a*hv,w+b*hw) for u,v,w,hv,hw in rows for a in (-1,1) for b in (-1,1)]
    k.limb(id,bone,SWATCH[ink],rows,e=12,z=depth(k,bone,corners,top),material=M[slot],role=role)
def leans(k,s):
    for row in LEANS.strip().splitlines():
        limits,id,bone,ink,slot,first,last=row.split()
        if s in limits.split("/"):
            lean(k,id,bone,ink,int(slot),[tuple(map(float,first.split(","))),tuple(map(float,last.split(",")))],role="texture" if id=="slab-ghost" else "body")
def mark(k,id,bone,ink,slot,a,b,r,t=0.0):
    """🖌️ A tapered stroke on a leaning face: from `a` (radius r) to `b` (radius t) in the frame of the bone in millimetres."""
    a,b=[tuple(v/1000 for v in p) for p in (a,b)]
    r,t=r/1000,t/1000
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(v+max(r,t) for v in depth(k,bone,[a,b])),role="texture",local=True,material=M[slot])
def pack(k,bone,slabs,laths,face):
    """🧱️ The single slabs of one pack at 1:50 with their laths, slots and the toned soiled face on the outside."""
    for i,w in enumerate(slabs):
        lean(k,f"{bone}-slab-{i+1}",bone,"W",1,[(0,300,w,300,15),(900,300,w,300,15)])
        for j,u in enumerate(SLOTS):
            lean(k,f"{bone}-slab-{i+1}-slot-{j+1}",bone,"K",1,[(u,599.5,w,1.5,5),(u+80,599.5,w,1.5,5)],role="texture",top=0.003)
    for i,w in enumerate(laths):
        for j,u in enumerate(LATHS):
            lean(k,f"{bone}-lath-{i+1}-{j+1}",bone,"K",2,[(u,300,w,300,6),(u+24,300,w,300,6)])
    lean(k,f"{bone}-face",bone,"L",0,[(0,300,face,300,1),(900,300,face,300,1)])
def figure(k,s):
    plates(k,s,M,PLATES)
    leans(k,s)
    if s=="50":
        pack(k,"stack-a",A_SLABS,A_LATHS,-79)
        pack(k,"stack-b",B_SLABS,B_LATHS,100)
        for j,u in enumerate(SLOTS):
            lean(k,f"slab-slot-{j+1}","slab","K",1,[(u,299.5,0,1.5,5),(u+80,299.5,0,1.5,5)],role="texture",top=0.003)
        for i,(u,v) in enumerate(HOLES):
            mark(k,f"slab-hole-{i+1}","slab","K",0,(u,v,-18.5),(u,v,-18),7,7)
        mark(k,"slab-run-1","slab","K",0,(105,290,-18),(102,-20,-18),9,1.5)
        mark(k,"slab-run-2","slab","K",0,(245,290,-18),(250,170,-18),8,1.5)
        mark(k,"slab-run-3","slab","K",0,(662,290,-18),(666,-210,-18),9,1.5)
        mark(k,"slab-run-4","slab","K",0,(800,290,-18),(795,140,-18),8,1.5)
        mark(k,"slab-run-5","slab","K",0,(455,-110,-18),(450,-270,-18),7,1.5)
        mark(k,"far-run-1","stack-b","K",0,(210,590,102),(214,300,102),9,1.5)
        mark(k,"far-run-2","stack-b","K",0,(640,590,102),(636,420,102),8,1.5)
        stroke(k,"sleeper-grain-rear","rack","K",M[2],"70,22,-481,4 130,34,-481,0")
        stroke(k,"sleeper-grain-front","rack","K",M[2],"770,50,-481,4 832,40,-481,0")
    if s=="100":
        mark(k,"slab-run-1","slab","K",0,(105,285,-20),(102,-20,-20),13,3)
        mark(k,"slab-run-3","slab","K",0,(662,285,-20),(666,-210,-20),13,3)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
