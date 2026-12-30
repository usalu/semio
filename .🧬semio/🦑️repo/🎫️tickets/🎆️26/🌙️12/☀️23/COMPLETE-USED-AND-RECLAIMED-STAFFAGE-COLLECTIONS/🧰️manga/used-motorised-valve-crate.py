"""🎚️ A low slatted crate on a pallet is overtopped by a crowd of white actuator boxes with black levers and cut cables; below the rim dark valve bodies stand in a toned bed of wood wool beside three foil-wrapped pipe offcuts."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-motorised-valve-crate"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["pallet-timber","crate-timber","wood-wool","valve-bronze","grey-cast-iron","plated-steel","actuator-abs","pvc-cable","pipe-steel","mineral-wool-shell"]
NOTES=text("A low slatted crate on a pallet is overtopped by a crowd of white actuator boxes with black levers and cut cables; below the rim dark valve bodies stand in a toned bed of wood wool beside three foil-wrapped pipe offcuts.","Eine niedrige Lattenkiste auf einer Palette wird von einer Schar weißer Antriebskästen mit schwarzen Hebeln und gekappten Kabeln überragt; unter dem Rand stehen dunkle Ventilkörper in einem getönten Bett aus Holzwolle neben drei folienummantelten Rohrstücken.")
DECISIONS=bilingual_decisions([["Ten white actuator boxes of two sizes with a toned shadow face, black lever and cut black cable on black yoke posts; bronze bodies tone-dark, cast-iron bodies black, a white hemp ring and a pointed white tuft with two black hairs on every thread end, the two flanged ones with toned rust faces and black bores; white slats with 45 mm gaps, the turned-away walls toned, chalk strokes and a split end on the right top slat; toned wool bed, white foil shells with a black seam on black pipes; black pallet boards on toned blocks.","Zehn weiße Antriebskästen in zwei Größen mit getönter Schattenseite, schwarzem Hebel und gekapptem schwarzem Kabel auf schwarzen Jochstützen; Rotgusskörper dunkel getönt, Graugusskörper schwarz, an jedem Gewindeende ein weißer Hanfring und ein spitzes weißes Büschel mit zwei schwarzen Fasern, die beiden Flanschventile mit getönten Rostflächen und schwarzen Bohrungen; weiße Latten mit 45-mm-Fugen, die abgewandten Wände getönt, Kreidestriche und ein gespaltenes Ende an der rechten obersten Latte; getöntes Wollbett, weiße Folienschalen mit schwarzer Naht auf schwarzen Rohren; schwarze Palettenbretter auf getönten Klötzen."],["White boxes with a black lever on black bodies, each body a run and one column; toned rust on the two front flange faces; white slats, black posts, the split end; toned bed, white shells on black pipes; black pallet with toned blocks.","Weiße Kästen mit schwarzem Hebel auf schwarzen Körpern aus Durchgang und einer Säule; getönter Rost auf den beiden vorderen Flanschflächen; weiße Latten, schwarze Pfosten, das gespaltene Ende; getöntes Bett, weiße Schalen auf schwarzen Rohren; schwarze Palette mit getönten Klötzen."],["White boxes on black columns in a hollow white crate with two black gap bands per wall, the flanged pair with black run and flange discs; the toned bed is the one tone; white shells; black pallet on nine blocks.","Weiße Kästen auf schwarzen Säulen in einer hohlen weißen Kiste mit zwei schwarzen Fugenbändern je Wand, das Flanschpaar mit schwarzem Durchgang und Flanschscheiben; das getönte Bett ist der eine Ton; weiße Schalen; schwarze Palette auf neun Klötzen."],["A sign: black pallet, four white walls round a toned bed, three white rows of actuators and the tenth box on black body masses, three white foil-wrapped pipe offcuts, each in its own black contour.","Ein Zeichen: schwarze Palette, vier weiße Wände um ein getöntes Bett, drei weiße Antriebsreihen und der zehnte Kasten auf schwarzen Körpermassen, drei weiße folienummantelte Rohrstücke, jedes in eigener schwarzer Kontur."]],["True pallet, crate, valve spacing, housing sizes and rim height; walls 40 mm at 1:200 and 75 mm at 1:500 instead of 20 mm; offcuts 112 mm thick at 1:500 instead of 102 mm.","Wahre Palette, Kiste, Ventilabstände, Gehäusegrößen und Randhöhe; Wände 40 mm bei 1:200 und 75 mm bei 1:500 statt 20 mm; Rohrstücke bei 1:500 112 mm dick statt 102 mm."],["Bores of the threaded valves, hemp from 1:100, nail heads, grain, type plates, cover screws, thread turns and flange bolts.","Bohrungen der Gewindeventile, Hanfreste ab 1:100, Nagelköpfe, Maserung, Typenschilder, Deckelschrauben, Gewindegänge und Flanschschrauben."])
VOLUME_DECISIONS=DECISIONS
THREADED=(("a1","valves-threaded",140,240,261,52,27,22,306,50,95,40,3,"D"),("a2","valves-threaded",340,240,261,52,27,22,306,50,95,40,3,"D"),("a3","valves-threaded",540,240,269,60,33,26,322,50,95,40,3,"D"),("hero","hero",740,240,269,60,33,26,322,50,95,40,3,"D"),("c1","valves-threaded",150,-240,274,65,36,30,333,62,120,50,4,"K"),("c2","valves-threaded",380,-240,274,65,36,30,333,62,120,50,4,"K"),("c3","valves-threaded",620,-240,284,75,44,34,355,62,120,50,4,"K"),("c4","valves-threaded",870,-240,284,75,44,34,355,62,120,50,4,"K"))
FLANGED=(("f1",160),("f2",460))
HEMP=(("a1","rear","-47,-31","-96,-30,-34,2,2 -38,-6,-24,16,16","-54,-12,-18,5 -90,-34,-10,1|-52,-16,-34,5 -80,-36,-60,1"),
("a1","front","31,47","38,-8,24,16,16 92,-32,40,2,2","52,-14,18,5 94,-30,16,1|50,-16,34,5 72,-38,62,1"),
("a2","rear","-47,-31","-90,-32,-42,2,2 -38,-4,-25,16,17","-53,-12,-18,5 -94,-28,-18,1|-50,-14,-36,5 -70,-36,-64,1"),
("a2","front","31,47","38,-6,24,17,16 98,-30,32,2,2","53,-14,16,5 90,-36,8,1|52,-16,32,5 84,-34,58,1"),
("a3","rear","-55,-38","-102,-38,-38,2,2 -46,-10,-30,18,18","-62,-18,-24,5 -100,-40,-14,1|-60,-20,-42,5 -86,-44,-70,1"),
("a3","front","38,55","46,-8,30,18,18 100,-40,46,2,2","60,-18,24,5 104,-36,22,1|58,-18,42,5 78,-44,72,1"),
("hero","rear","-55,-38","-88,-36,-48,2,2 -46,-10,-35,17,16","-60,-18,-40,5 -86,-44,-34,1|-58,-20,-46,5 -74,-42,-80,1"),
("hero","front","38,55","46,-8,35,16,17 90,-38,52,2,2","60,-18,40,5 87,-42,34,1|58,-18,46,5 70,-46,82,1"),
("c1","rear","-60,-42","-110,-44,44,2,2 -50,-14,33,19,18","-68,-22,28,5 -106,-48,18,1|-66,-24,44,5 -90,-50,74,1"),
("c1","front","42,60","50,-12,-34,18,19 106,-46,-52,2,2","66,-22,-28,5 110,-42,-26,1|64,-22,-46,5 84,-50,-78,1"),
("c2","rear","-60,-42","-106,-42,50,2,2 -50,-12,33,19,18","-66,-20,28,5 -108,-46,24,1|-64,-22,46,5 -82,-50,76,1"),
("c2","front","42,60","50,-14,-33,18,19 112,-46,-42,2,2","68,-24,-28,5 106,-52,-16,1|66,-24,-42,5 94,-52,-70,1"),
("c3","rear","-70,-51","-118,-52,50,2,2 -60,-20,39,20,19","-78,-28,34,5 -118,-56,24,1|-76,-30,50,5 -98,-60,82,1"),
("c3","front","51,70","60,-18,-40,19,20 122,-54,-48,2,2","78,-30,-34,5 116,-60,-22,1|76,-30,-50,5 104,-58,-78,1"),
("c4","rear","-70,-51","-122,-50,46,2,2 -60,-18,39,20,19","-78,-28,34,5 -116,-58,20,1|-76,-30,48,5 -104,-58,76,1"),
("c4","front","51,70","60,-20,-39,19,20 116,-56,-56,2,2","76,-30,-34,5 122,-52,-32,1|74,-30,-50,5 92,-60,-84,1"))
BANDS=((144,214),(259,329),(374,444))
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
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in the named views."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    y0,y1=y0+k.lift[1],y1+k.lift[1]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def round_x(k,id,bone,ink,slot,x0,x1,y,z,r,role="body"):
    """🛢️ One round piece lying ahead."""
    profile(k,id,bone,ink,"x",M[slot],f"{x0},{y},{z},{r},{r} {x1},{y},{z},{r},{r}",exp=2,role=role)
def round_y(k,id,bone,ink,slot,x,y0,y1,z,r,role="body"):
    """🗼 One round piece standing."""
    profile(k,id,bone,ink,"y",M[slot],f"{x},{y0},{z},{r},{r} {x},{y1},{z},{r},{r}",exp=2,role=role)
def mark(k,id,bone,ink,slot,axis,sections):
    """✒️ One flat mark without key line."""
    profile(k,id,bone,ink,axis,M[slot],sections,exp=12,role="texture")
def slats(k,far):
    for n,y in enumerate(BANDS):
        slab(k,f"slat-right-{n+1}","crate","W",1,(0,1200),y,(-400,-380))
        slab(k,f"slat-left-{n+1}","crate",far,1,(0,1200),y,(380,400))
        slab(k,f"slat-rear-{n+1}","crate","W",1,(0,20),y,(-380,380))
        slab(k,f"slat-front-{n+1}","crate",far,1,(1180,1200),y,(-380,380))
def posts(k,ink,base):
    for name,x in (("rear",(20,65)),("front",(1135,1180))):
        for side,z in (("right",(-380,-335)),("left",(335,380))):
            slab(k,f"post-{name}-{side}","crate",ink,1,x,(base,444),z)
def blocks(k):
    for name,x in (("rear",(0,145)),("mid",(527,673)),("front",(1055,1200))):
        for side,z in (("right",(-400,-300)),("centre",(-72,72)),("left",(300,400))):
            slab(k,f"block-{name}-{side}","pallet","L",0,x,(22,100),z)
def stubs(k,shell,pipe,seam):
    for name,z in (("hot",60),("mixed",-60)):
        if pipe:
            round_x(k,f"stub-{name}-pipe",f"stub-{name}","K",8,660,960,265,z,21)
            round_x(k,f"stub-{name}-shell",f"stub-{name}",shell,9,690,930,265,z,51)
        else:
            round_x(k,f"stub-{name}-shell",f"stub-{name}",shell,9,660,960,265,z,51)
    if pipe:
        round_y(k,"stub-cool-pipe","stub-cool","K",8,1060,194,494,0,21)
        round_y(k,"stub-cool-shell","stub-cool",shell,9,1060,224,464,0,51)
    else:
        round_y(k,"stub-cool-shell","stub-cool",shell,9,1060,194,494,0,51)
    if seam:
        stroke(k,"stub-hot-seam","stub-hot","K",M[9],"705,317,60,4 905,317,60,0")
        stroke(k,"stub-mixed-seam","stub-mixed","K",M[9],"915,317,-60,4 720,317,-60,0")
        stroke(k,"stub-cool-seam","stub-cool","K",M[9],"1060,236,-52,4 1060,450,-52,0")
def hemp(k):
    """🧶️ Tow left on each thread end: a white ring round the dark thread, a white tuft drooping past the end and two black hairs."""
    valves={row[0]:row for row in THREADED}
    for id,end,ring,tuft,hairs in HEMP:
        _,bone,x,z,cy,half,r,rc,pb,hx,hy,hz,slot,ink=valves[id]
        at=lambda ends:" ".join(",".join(map(str,(x+a,cy+b,z+c,*radii))) for a,b,c,*radii in (map(float,p.split(",")) for p in ends.split()))
        x0,x1=map(float,ring.split(","))
        round_x(k,f"{id}-hemp-{end}",bone,"W",slot,x+x0,x+x1,cy,z,r+2,role="texture")
        profile(k,f"{id}-hemp-{end}-tuft",bone,"W","x",M[slot],at(tuft),exp=2)
        for n,hair in enumerate(hairs.split("|")):
            stroke(k,f"{id}-hemp-{end}-hair-{n+1}",bone,"K",M[slot],at(hair))
def fifty(k):
    for side,z in (("right",(-400,-300)),("centre",(-72,72)),("left",(300,400))):
        slab(k,f"bottom-board-{side}","pallet","K",0,(0,1200),(0,22),z)
    blocks(k)
    for name,x in (("rear",(0,145)),("mid",(527,673)),("front",(1055,1200))):
        slab(k,f"cross-board-{name}","pallet","K",0,x,(100,122),(-400,400))
    for n,z in enumerate(((-400,-255),(-214,-114),(-72,72),(114,214),(255,400))):
        slab(k,f"deck-board-{n+1}","pallet","K",0,(0,1200),(122,144),z)
    slab(k,"crate-floor","crate","K",1,(20,1180),(144,164),(-380,380))
    slab(k,"wood-wool","crate","L",2,(20,1180),(164,214),(-380,380))
    posts(k,"W",164)
    slats(k,"L")
    stroke(k,"chalk-1","crate","K",M[1],"250,384,-401,4 283,432,-401,0")
    stroke(k,"chalk-2","crate","K",M[1],"310,384,-401,4 343,432,-401,0")
    stroke(k,"chalk-3","crate","K",M[1],"400,434,-401,4 367,386,-401,0")
    mark(k,"slat-right-3-split","crate","K",1,"x","1000,409,-401,1,1 1200,409,-401,7,1")
    for id,bone,x,z,cy,half,r,rc,pb,hx,hy,hz,slot,ink in THREADED:
        hb,side=pb+50,1 if z>0 else -1
        round_x(k,id+"-run",bone,ink,slot,x-half,x+half,cy,z,r)
        round_y(k,id+"-chest",bone,ink,slot,x,209,pb,z,rc)
        slab(k,id+"-post-rear",bone,"K",5,(x-38,x-26),(pb,hb),(z-6,z+6))
        slab(k,id+"-post-front",bone,"K",5,(x+26,x+38),(pb,hb),(z-6,z+6))
        round_y(k,id+"-stem","hero-stem" if id=="hero" else bone,"K",5,x,pb,hb,z,6)
        slab(k,id+"-housing",bone,"W",6,(x-hx,x+hx),(hb,hb+hy),(z-hz,z+hz))
        slab(k,id+"-housing-shade",bone,"L",6,(x+hx,x+hx+2),(hb,hb+hy),(z-hz,z+hz),role="texture")
        if z<0:
            slab(k,id+"-indicator",bone,"K",6,(x-18,x+18),(hb+70,hb+84),(z-hz-1,z-hz),role="texture")
        slab(k,id+"-lever",bone,"K",5,(x-12,x+58),(hb+hy,hb+hy+12),(z+12,z+28))
        stroke(k,id+"-cable",bone,"K",M[7],f"{x+20},{hb+28},{z+side*hz},4 {x+30},{hb-14},{side*372},3")
    hemp(k)
    for id,x in FLANGED:
        bone="valves-flanged"
        round_x(k,id+"-run",bone,"K",4,x-95,x+95,286,0,38)
        round_x(k,id+"-flange-rear",bone,"K",4,x-115,x-95,286,0,82)
        round_x(k,id+"-flange-front",bone,"K",4,x+95,x+115,286,0,82)
        round_x(k,id+"-rust-rear",bone,"L",4,x-116,x-115,286,0,64,role="texture")
        round_x(k,id+"-bore-rear",bone,"K",4,x-117,x-116,286,0,26,role="texture")
        round_x(k,id+"-rust-front",bone,"L",4,x+115,x+116,286,0,64,role="texture")
        round_x(k,id+"-bore-front",bone,"K",4,x+116,x+117,286,0,26,role="texture")
        round_y(k,id+"-chest",bone,"K",4,x,286,396,0,40)
        slab(k,id+"-post-rear",bone,"K",5,(x-38,x-26),(396,446),(-6,6))
        slab(k,id+"-post-front",bone,"K",5,(x+26,x+38),(396,446),(-6,6))
        round_y(k,id+"-stem",bone,"K",5,x,396,446,0,6)
        slab(k,id+"-housing",bone,"W",6,(x-62,x+62),(446,566),(-50,50))
        slab(k,id+"-housing-shade",bone,"L",6,(x+62,x+64),(446,566),(-50,50),role="texture")
        slab(k,id+"-indicator",bone,"K",6,(x-18,x+18),(516,530),(-51,-50),role="texture")
        slab(k,id+"-lever",bone,"K",5,(x-12,x+58),(566,578),(12,28))
        stroke(k,id+"-cable",bone,"K",M[7],f"{x+62},{486},-20,4 {x+147},{444},-30,3")
    stubs(k,"W",True,True)
def hundred(k):
    for side,z in (("right",(-400,-300)),("centre",(-72,72)),("left",(300,400))):
        slab(k,f"bottom-board-{side}","pallet","K",0,(0,1200),(0,22),z)
    blocks(k)
    slab(k,"deck","pallet","K",0,(0,1200),(100,144),(-400,400))
    slab(k,"wood-wool","crate","L",2,(20,1180),(144,214),(-380,380))
    posts(k,"K",214)
    slats(k,"L")
    mark(k,"slat-right-3-split","crate","K",1,"x","960,409,-401,1,1 1200,409,-401,10,1")
    for id,bone,x,z,cy,half,r,rc,pb,hx,hy,hz,slot,ink in THREADED:
        hb=pb+50
        round_x(k,id+"-run",bone,"K",slot,x-half,x+half,cy,z,r)
        round_y(k,id+"-chest",bone,"K",slot,x,209,hb,z,rc)
        slab(k,id+"-housing",bone,"W",6,(x-hx,x+hx),(hb,hb+hy),(z-hz,z+hz))
        slab(k,id+"-lever",bone,"K",5,(x-12,x+58),(hb+hy,hb+hy+16),(z+10,z+30))
    for id,x in FLANGED:
        bone="valves-flanged"
        round_x(k,id+"-run",bone,"K",4,x-95,x+95,286,0,38)
        round_x(k,id+"-flange-rear",bone,"K",4,x-115,x-95,286,0,82)
        round_x(k,id+"-flange-front",bone,"K",4,x+95,x+115,286,0,82)
        round_x(k,id+"-rust-front",bone,"L",4,x+115,x+118,286,0,64,role="texture")
        round_y(k,id+"-chest",bone,"K",4,x,286,446,0,34)
        slab(k,id+"-housing",bone,"W",6,(x-62,x+62),(446,566),(-50,50))
        slab(k,id+"-lever",bone,"K",5,(x-12,x+58),(566,582),(10,30))
    stubs(k,"W",True,False)
def two_hundred(k):
    for name,x in (("rear",(0,145)),("mid",(527,673)),("front",(1055,1200))):
        for side,z in (("right",(-400,-280)),("centre",(-75,75)),("left",(280,400))):
            slab(k,f"block-{name}-{side}","pallet","K",0,x,(0,100),z)
    slab(k,"deck","pallet","K",0,(0,1200),(100,144),(-400,400))
    slab(k,"wood-wool","crate","L",2,(40,1160),(144,214),(-360,360))
    slab(k,"wall-right","crate","W",1,(0,1200),(144,444),(-400,-360))
    slab(k,"wall-left","crate","W",1,(0,1200),(144,444),(360,400))
    slab(k,"wall-rear","crate","W",1,(0,40),(144,444),(-360,360))
    slab(k,"wall-front","crate","W",1,(1160,1200),(144,444),(-360,360))
    for n,(y0,y1) in enumerate(((214,259),(329,374))):
        slab(k,f"gap-right-{n+1}","crate","K",1,(40,1160),(y0,y1),(-406,-400),role="texture")
        slab(k,f"gap-left-{n+1}","crate","K",1,(40,1160),(y0,y1),(400,406),role="texture")
        slab(k,f"gap-rear-{n+1}","crate","K",1,(-6,0),(y0,y1),(-360,360),role="texture")
        slab(k,f"gap-front-{n+1}","crate","K",1,(1200,1206),(y0,y1),(-360,360),role="texture")
    for id,bone,x,z,cy,half,r,rc,pb,hx,hy,hz,slot,ink in THREADED:
        hb=pb+50
        round_y(k,id+"-body",bone,"K",slot,x,209,hb,z,r)
        slab(k,id+"-housing",bone,"W",6,(x-hx,x+hx),(hb,hb+hy),(z-hz,z+hz))
    for id,x in FLANGED:
        bone="valves-flanged"
        round_x(k,id+"-run",bone,"K",4,x-95,x+95,286,0,40)
        round_x(k,id+"-flange-rear",bone,"K",4,x-125,x-95,286,0,82)
        round_x(k,id+"-flange-front",bone,"K",4,x+95,x+125,286,0,82)
        round_y(k,id+"-chest",bone,"K",4,x,286,446,0,40)
        slab(k,id+"-housing",bone,"W",6,(x-62,x+62),(446,566),(-50,50))
    stubs(k,"W",False,False)
def sign(k):
    slab(k,"pallet-block","pallet","K",0,(0,1200),(0,144),(-400,400))
    slab(k,"wood-wool","crate","L",2,(75,1125),(144,220),(-325,325),views="p")
    slab(k,"wall-right","crate","W",1,(0,1200),(144,444),(-400,-325))
    slab(k,"wall-left","crate","W",1,(0,1200),(144,444),(325,400),views="fp")
    slab(k,"wall-rear","crate","W",1,(0,75),(144,444),(-325,325),views="p")
    slab(k,"wall-front","crate","W",1,(1125,1200),(144,444),(-325,325),views="fp")
    slab(k,"row-a-bodies","valves-threaded","K",3,(100,580),(209,367),(205,275),views="")
    slab(k,"row-a-actuators","valves-threaded","W",6,(90,590),(367,467),(190,290))
    slab(k,"row-c-bodies","valves-threaded","K",4,(100,920),(209,405),(-284,-196),views="")
    slab(k,"row-c-actuators","valves-threaded","W",6,(88,932),(405,525),(-300,-180))
    slab(k,"flanged-bodies","valves-flanged","K",4,(85,575),(204,446),(-82,82),views="p")
    slab(k,"flanged-actuators","valves-flanged","W",6,(98,522),(446,566),(-55,55))
    slab(k,"hero-body","hero","K",3,(700,780),(209,367),(205,275))
    slab(k,"hero-housing","hero","W",6,(690,790),(367,467),(190,290))
    round_x(k,"stub-hot-shell","stub-hot","W",9,660,960,265,60,56)
    round_x(k,"stub-mixed-shell","stub-mixed","W",9,660,960,265,-60,56)
    round_y(k,"stub-cool-shell","stub-cool","W",9,1060,194,494,0,56)
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
