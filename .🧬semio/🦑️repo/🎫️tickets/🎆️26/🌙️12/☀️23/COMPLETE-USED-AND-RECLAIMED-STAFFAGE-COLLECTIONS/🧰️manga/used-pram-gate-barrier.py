"""🚧️ Two white tube hoops with black feet and toned bands stand offset across a toned gravel path; a white trodden line snakes round their scuffed free ends and bares the white concrete collars. After `run.py`, `used-pram-gate-barrier-outline.py` thins the ink hull at 1:50 and 1:100."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-pram-gate-barrier"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["steel-white-coated","steel-red-banded","steel-scuffed-zinc","steel-rusted","steel-galvanised-weathered","concrete-c20","gravel-water-bound"]
NOTES=text("Two white tube hoops with black feet and toned bands stand offset across a toned gravel path; a white trodden line snakes round their scuffed free ends and bares the white concrete collars.","Zwei weiße Rohrbügel mit schwarzen Füßen und getönten Binden stehen versetzt quer über einem getönten Kiesweg; eine weiße Trittspur schlängelt sich um ihre abgescheuerten freien Enden und legt die weißen Betonkragen frei.")
DECISIONS=bilingual_decisions([["White round tube with dark red bands, black rust feet and black spigots, the bends in four chords, the free-end bend and lower free-end post light grey where the coat is scuffed, the knee rail of bow A kinked sideways, toned lock lugs, black sleeve rings; white collars with toned buried faces, toned path with the white trodden line 25 mm deep and its black wall shadow, three pedal scratches and three rust runs on the free-end post of bow B, three handlebar scratches and a black sticker rest on its rail, a white padlock with a black shackle on each lug, one white gum; an ink hull of 0.1 mm keeps the tube white.","Weißes Rundrohr mit dunklen roten Binden, schwarzen Rostfüßen und schwarzen Steckzapfen, die Bögen in vier Sehnen, der Bogen und der untere Pfosten am freien Ende hellgrau, wo die Beschichtung abgescheuert ist, der Knieholm von Bügel A seitlich geknickt, getönte Schließlaschen, schwarze Hülsenringe; weiße Kragen mit getönten erdberührten Flächen, getönter Weg mit der weißen, 25 mm tiefen Trittspur und ihrem schwarzen Wandschatten, drei Pedalkratzer und drei Rostläufer am Pfosten am freien Ende von Bügel B, drei Lenkerkratzer und ein schwarzer Aufkleberrest auf seinem Holm, ein weißes Vorhängeschloss mit schwarzem Bügel an jeder Lasche, ein weißer Kaugummi; eine Tuschekontur von 0,1 mm hält das Rohr weiß."],["White tube with black bands and black feet, bends in two chords, the scuffed free end light grey, black knee rails at true section, the one of bow A kinked; white collars with toned faces and black sleeve rings, toned path with the white trodden line; an ink hull of 0.1 mm keeps the tube white.","Weißes Rohr mit schwarzen Binden und schwarzen Füßen, Bögen in zwei Sehnen, das abgescheuerte freie Ende hellgrau, schwarze Knieholme im wahren Querschnitt, der von Bügel A geknickt; weiße Kragen mit getönten Flächen und schwarzen Hülsenringen, getönter Weg mit der weißen Trittspur; eine Tuschekontur von 0,1 mm hält das Rohr weiß."],["Two black hoops at true section with one slanted piece per bend and a thinner knee rail, white collars, toned path with the white trodden line.","Zwei schwarze Bügel im wahren Querschnitt mit einem schrägen Stück je Bogen und dünnerem Knieholm, weiße Kragen, getönter Weg mit der weißen Trittspur."],["A sign: two black hoops of 120 mm with round shoulders, offset, on white collars; the toned path with the white S of the trodden line.","Ein Zeichen: zwei schwarze Bügel von 120 mm mit runden Schultern, versetzt, auf weißen Kragen; der getönte Weg mit dem weißen S der Trittspur."]],["True 60 mm tube, 1.0 m high, 1.5 m long, bows 1.56 m apart, 150 mm bends, 0.3 m collars 0.5 m deep; the kink of the knee rail is drawn 40 mm instead of 25 mm, at 1:500 every tube is 120 mm.","Wahres 60-mm-Rohr, 1,0 m hoch, 1,5 m lang, Bügel 1,56 m auseinander, 150-mm-Bögen, 0,3-m-Kragen 0,5 m tief; der Knick des Knieholms ist mit 40 mm statt 25 mm gezeichnet, bei 1:500 ist jedes Rohr 120 mm stark."],["Weld seams, tube bore, the grain of the gravel; from 1:100 on also padlocks, rust runs, scratches, sticker rest and gum.","Schweißnähte, Rohrinneres, die Körnung des Kieses; ab 1:100 auch Vorhängeschlösser, Rostläufer, Kratzer, Aufkleberrest und Kaugummi."])
VOLUME_DECISIONS=DECISIONS
BOWS=(("a",-780,-1470,-30,1),("b",780,1470,30,-1))
BEND={"50":((0,820),(11,877),(44,926),(93,959),(150,970)),"100":((0,820),(44,926),(150,970)),"200":((0,820),(150,970))}
LINE={"50":((-1600,160),(-1100,160),(-930,120),(-630,120),(-300,-120),(150,-550),(550,-740),(1600,-760)),
"100":((-1600,160),(-1100,160),(-930,120),(-630,120),(-300,-120),(160,-560),(600,-750),(1600,-760)),
"200":((-1600,160),(-930,120),(-630,120),(150,-550),(600,-750),(1600,-760)),
"500":((-1600,150),(-930,120),(-630,120),(350,-720),(1600,-760))}
SHADOW=((1600,-160),(1100,-160),(930,-120),(630,-120),(300,120),(-150,550),(-550,740),(-1600,760),(-555,706),(-165,516),(285,88),(630,-152),(930,-152),(1100,-195))
COLLARS=(("a-outer",-780,-1470),("a-inner",-780,-30),("b-inner",780,30),("b-outer",780,1470))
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
def bar(k,id,bone,ink,slot,p,q,r,role="body"):
    """🥢️ A straight round tube between two points in millimetres, upright or across the path."""
    axis="y" if p[1]!=q[1] else "z"
    profile(k,id,bone,ink,axis,M[slot],f"{p[0]},{p[1]},{p[2]},{r},{r} {q[0]},{q[1]},{q[2]},{r},{r}",exp=2,role=role)
def link(k,id,bone,ink,slot,p,q,r,role="body"):
    """🔗️ A slanted round piece of a bend with round ends, between two points in millimetres."""
    a,b=[(v[0]/1000,v[1]/1000+k.lift[1],v[2]/1000) for v in (p,q)]
    r=r/1000
    k.cone(id,bone,SWATCH[ink],a,b,r,r,z=(max(-a[2],-b[2])+r,max(a[0],b[0])+r,max(a[1],b[1])+r),role=role,material=M[slot])
def tube(k,id,bone,ink,slot,path,r,role="body"):
    """🧵️ A round tube along a hand-typed path in millimetres: sixteen sides, so that no facet edge is inked on the white, and mitred joints. The path keeps one x (post, bend, rail) or one height (the kinked knee rail)."""
    pts=[(x/1000,y/1000+k.lift[1],z/1000) for x,y,z in path]
    r=r/1000
    if k.m:
        side=(1,0,0) if len({v[0] for v in path})==1 else (0,1,0)
        unit=lambda v:tuple(c/math.sqrt(sum(e*e for e in v)) for c in v)
        cross=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
        ways=[unit(tuple(b[i]-a[i] for i in range(3))) for a,b in zip(pts,pts[1:])]
        rings=[]
        for at,before,after in zip(pts,ways[:1]+ways,ways+ways[-1:]):
            way=unit(tuple(before[i]+after[i] for i in range(3)))
            over,stretch=cross(way,side),1/sum(way[i]*after[i] for i in range(3))
            rings+=[tuple(at[i]+r*(math.cos(a*math.pi/8)*side[i]+math.sin(a*math.pi/8)*stretch*over[i]) for i in range(3)) for a in range(16)]
        last=16*len(pts)-16
        faces=[f for j in range(0,last,16) for a in range(16) for b in ((a+1)%16,) for f in ((j+a,j+16+b,j+16+a),(j+a,j+b,j+16+b))]
        faces+=[f for a in range(1,15) for f in ((0,a+1,a),(last,last+a,last+a+1))]
        k.m.put(id,bone,SWATCH[ink],"polyhedron",{"vertices":[list(v) for v in rings],"triangles":[list(f) for f in faces]},(0,0,0),(),role=role,material=M[slot])
    k._shape((max(-v[2] for v in pts)+r,max(v[0] for v in pts)+r,max(v[1] for v in pts)+r),id,bone,SWATCH[ink],role,None,[{"at":k.local(bone,v),"rx":r,"ry":r} for v in pts])
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def slab(k,id,bone,ink,slot,outline,y0,y1,views="efp",role="body"):
    """🪨️ A piece of ground on its plan outline `(x, z)` in millimetres between two heights: one extrusion in the body, one shape per named view."""
    pts=[(x/1000,z/1000) for x,z in outline]
    y0,y1=y0/1000+k.lift[1],y1/1000+k.lift[1]
    xs,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"top",clockwise([(z,x) for x,z in pts]),y0,y1,material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(min(xs),y0),(max(xs),y0),(max(xs),y1),(min(xs),y1)]),SWATCH[ink],role=role,z=-min(zs))
    if "f" in views:
        k.fr(id,bone,P([(min(zs),y0),(max(zs),y0),(max(zs),y1),(min(zs),y1)]),SWATCH[ink],role=role,z=max(xs))
    if "p" in views:
        k.pl(id,bone,P(pts),SWATCH[ink],role=role,z=y1)
def ground(k,s):
    line=list(LINE[s])
    turned=[(-x,-z) for x,z in line]
    south=[(-1600,-1500),(-930,-1500),(-930,-1320),(-630,-1320),(-630,-1500),(1600,-1500)]
    for x,z in line[::-1]:
        south.append((x,z))
        if (x,z)==(-630,120):
            south+=[(-630,-180),(-930,-180)]
    slab(k,"path-south","path","L",6,south,-100,0,views="ep")
    slab(k,"path-north","path","L",6,[(-x,-z) for x,z in south],-100,0,views="p")
    k.fr("path-north","path",P([(-1.5,-0.1),(1.5,-0.1),(1.5,0),(-1.5,0)]),"tone-light",z=1.6)
    slab(k,"worn-line","path","W",6,line+turned,-100,0 if s=="500" else -25,views="p")
    for name,x,z in COLLARS:
        slab(k,f"footing-{name}","ground","W",5,[(x-150,z-150),(x+150,z-150),(x+150,z+150),(x-150,z+150)],-500,0)
        if s in ("50","100"):
            slab(k,f"footing-shade-{name}","ground","L",5,[(x+150,z-150),(x+154,z-150),(x+154,z+150),(x+150,z+150)],-500,0,views="f")
            profile(k,f"sleeve-{name}","ground","K","y",M[4],f"{x},0,{z},42,42 {x},6,{z},42,42",exp=2)
    if s=="50":
        slab(k,"worn-line-shadow","path","K",6,SHADOW,-25,-22,views="p",role="texture")
        profile(k,"gum","path","W","y",M[6],"-1250,0,-700,24,24 -1250,5,-700,24,24",exp=2,role="texture")
def bow(k,s,n,x,zo,zi,d):
    outer,inner,rail,knee=(f"bow-{n}-{part}" for part in ("post-outer","post-inner","rail","knee"))
    if s=="500":
        zo,zi=zo+30*d,zi-30*d
        bar(k,f"bow-{n}-post-outer",outer,"K",0,(x,-400,zo),(x,940,zo),60)
        bar(k,f"bow-{n}-post-inner",inner,"K",2,(x,-400,zi),(x,940,zi),60)
        link(k,f"bow-{n}-rail",rail,"K",0,(x,940,zo),(x,940,zi),60)
        bar(k,f"bow-{n}-knee",knee,"K",1,(x,500,zo),(x,500,zi),60)
        return
    bend=BEND[s]
    if s=="200":
        bar(k,f"bow-{n}-post-outer",outer,"K",0,(x,-400,zo),(x,820,zo),30)
        bar(k,f"bow-{n}-post-inner",inner,"K",2,(x,-400,zi),(x,820,zi),30)
        link(k,f"bow-{n}-bend-outer",rail,"K",1,(x,820,zo),(x,970,zo+150*d),30)
        link(k,f"bow-{n}-bend-inner",rail,"K",2,(x,820,zi),(x,970,zi-150*d),30)
        bar(k,f"bow-{n}-top",rail,"K",0,(x,970,zo+150*d),(x,970,zi-150*d),30)
        bar(k,f"bow-{n}-knee",knee,"K",0,(x,500,zo),(x,500,zi),21)
        return
    fine=s=="50"
    for post,bone,z,low in (("outer",outer,zo,("W",0)),("inner",inner,zi,("L",2))):
        tube(k,f"bow-{n}-spigot-{post}",bone,"K",4,((x,-400,z),(x,0,z)),30)
        tube(k,f"bow-{n}-foot-{post}",bone,"K",3,((x,0,z),(x,80,z)),30)
        if post=="outer":
            tube(k,f"bow-{n}-post-outer-shaft",bone,"W",0,((x,80,z),(x,820,z)),30)
        else:
            tube(k,f"bow-{n}-post-inner-low",bone,"L",2,((x,80,z),(x,320,z)),30)
            tube(k,f"bow-{n}-post-inner-shaft",bone,"W",0,((x,320,z),(x,820,z)),30)
        if fine:
            tube(k,f"bow-{n}-post-{post}-band",bone,"D",1,((x,320,z),(x,570,z)),31,role="texture")
        else:
            tube(k,f"bow-{n}-post-{post}-band",bone,"K",1,((x,320,z),(x,570,z)),34)
    tube(k,f"bow-{n}-bend-outer",rail,"D" if fine else "K",1,[(x,y,zo+z*d) for z,y in bend],30)
    tube(k,f"bow-{n}-bend-inner",rail,"L",2,[(x,y,zi-z*d) for z,y in bend],30)
    start=zo+150*d
    tube(k,f"bow-{n}-top",rail,"W",0,((x,970,start),(x,970,zi-150*d)),30)
    if fine:
        tube(k,f"bow-{n}-top-band-1",rail,"D",1,((x,970,start+228*d),(x,970,start+456*d)),31,role="texture")
        tube(k,f"bow-{n}-top-band-2",rail,"D",1,((x,970,start+684*d),(x,970,start+912*d)),31,role="texture")
    else:
        tube(k,f"bow-{n}-top-band",rail,"K",1,((x,970,start+420*d),(x,970,start+720*d)),34)
    if n=="a":
        tube(k,"bow-a-knee",knee,"W" if fine else "K",0,((-780,500,-1445),(-740,500,-960),(-780,500,-55)),21)
    else:
        tube(k,"bow-b-knee",knee,"W" if fine else "K",0,((780,500,1470),(780,500,30)),21)
    if fine:
        band=((-742.4,500,-906),(-760.9,500,-487)) if n=="a" else ((780,500,990),(780,500,510))
        tube(k,f"bow-{n}-knee-band",knee,"D",1,band,22,role="texture")
        profile(k,f"bow-{n}-lock-lug",outer,"D","y",M[2],f"{x},30,{zo-45*d},25,20 {x},90,{zo-45*d},25,20",exp=12)
        profile(k,f"bow-{n}-padlock",outer,"W","y",M[4],f"{x+36},14,{zo-45*d},11,21 {x+36},56,{zo-45*d},11,21",exp=12,role="detail")
        for side,z in (("near",zo-33*d),("far",zo-57*d)):
            bar(k,f"bow-{n}-shackle-{side}",outer,"K",4,(x+36,56,z),(x+36,112,z),4,role="detail")
        link(k,f"bow-{n}-shackle-top",outer,"K",4,(x+36,112,zo-33*d),(x+36,112,zo-57*d),4,role="detail")
def figure(k,s):
    ground(k,s)
    for n,x,zo,zi,d in BOWS:
        bow(k,s,n,x,zo,zi,d)
    if s=="50":
        stroke(k,"pedal-scratch-1","bow-b-post-inner","K",M[2],"810,130,18,4 810,170,44,0")
        stroke(k,"pedal-scratch-2","bow-b-post-inner","K",M[2],"810,185,18,4 810,225,44,0")
        stroke(k,"pedal-scratch-3","bow-b-post-inner","K",M[2],"810,240,18,4 810,280,44,0")
        stroke(k,"rust-run-1","bow-b-post-inner","K",M[3],"808,78,20,5 808,150,20,0")
        stroke(k,"rust-run-2","bow-b-post-inner","K",M[3],"808,78,42,5 808,122,42,0")
        stroke(k,"rust-run-3","bow-b-post-inner","K",M[3],"776,78,1,6 776,170,1,0")
        stroke(k,"handlebar-scratch-1","bow-b-rail","K",M[2],"785,1000,205,5 803,990,255,0")
        stroke(k,"handlebar-scratch-2","bow-b-rail","K",M[2],"785,1000,255,5 803,990,305,0")
        stroke(k,"handlebar-scratch-3","bow-b-rail","K",M[2],"785,1000,305,5 803,990,355,0")
        profile(k,"sticker-rest","bow-b-rail","K","z",M[0],"780,970,700,31.5,31.5 780,970,745,31.5,31.5",exp=2,role="texture")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
