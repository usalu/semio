"""🌀️ Six used spiral ducts lie strapped as a pyramid, white rings round black bores with a disc of daylight, crossed by slanting black lock seams, with a lone run and its upturned bend in front, a winch truck behind and two lying timber hanger frames."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-spiral-duct-bundle"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["galvanised-steel-white-rust","pet-strap","sealing-tape","painted-truck-steel","yard-softwood"]
NOTES=text("Six used spiral ducts lie strapped as a pyramid, white rings round black bores with a disc of daylight, crossed by slanting black lock seams, with a lone run and its upturned bend in front, a winch truck behind and two lying timber hanger frames.","Sechs gebrauchte Wickelfalzrohre liegen als Pyramide verzurrt, weiße Ringe um schwarze Bohrungen mit einer Scheibe Tageslicht, überzogen von schrägen schwarzen Falzen, davor ein einzelner Strang mit hochgedrehtem Bogen, dahinter ein Windenstapler und zwei liegende Hängerahmen aus Holz.")
DECISIONS=bilingual_decisions([
["Hollow white ducts with a black lining and a disc of daylight, black gaps between them; the lock seam as slanting black rings in uneven groups, hard black shadows of the upper ducts on the lower ones, toned far sides; a toned dent with a black fold, a knocked-in duct end with a flat toned facet, three tape remnants, toned rust blooms; tee, two sleeves and bend with black beads; black straps, clamp rings and cut rods; white truck masts with a black slot; every plank of the two frames.","Hohle weiße Rohre mit schwarzer Auskleidung und einer Scheibe Tageslicht, schwarze Zwickel dazwischen; der Falz als schräge schwarze Ringe in ungleichen Gruppen, harte schwarze Schatten der oberen Rohre auf den unteren, getönte abgewandte Seiten; eine getönte Beule mit schwarzem Knick, ein eingeschlagenes Rohrende mit flacher getönter Facette, drei Klebebandreste, getönte Rostblüten; T-Stück, zwei Muffen und Bogen mit schwarzen Sicken; schwarze Bänder, Schellen und gekappte Stangen; weiße Staplermasten mit schwarzem Schlitz; jede Bohle der zwei Rahmen."],
["Hollow ducts with wider white rims and daylight, about half the seams, the black shadows, one dent, the knocked-in end and two black tape remnants; tee and sleeve with one bead each; frames plank by plank, truck without slot.","Hohle Rohre mit breiteren weißen Rändern und Tageslicht, etwa halb so viele Falze, die schwarzen Schatten, eine Beule, das eingeschlagene Ende und zwei schwarze Klebebandreste; T-Stück und Muffe mit je einer Sicke; Rahmen Bohle für Bohle, Stapler ohne Schlitz."],
["Hollow ducts with 40 mm white rims, daylight in the five large bores, two or three seams on each outer duct and one black shadow under each upper duct; truck, frames, bearers and wedges as black strokes.","Hohle Rohre mit 40 mm breiten weißen Rändern, Tageslicht in den fünf großen Bohrungen, zwei oder drei Falze auf jedem äußeren Rohr und ein schwarzer Schatten unter jedem oberen Rohr; Stapler, Rahmen, Lagerhölzer und Keile als schwarze Striche."],
["A sign: one white rounded pyramid with six black dots in its ends, a black groove along each flank and two black straps; the white tee with its black branch; run, bend, truck, frames and bearers are black strokes.","Ein Zeichen: eine weiße gerundete Pyramide mit sechs schwarzen Punkten in den Enden, einer schwarzen Rille an jeder Flanke und zwei schwarzen Bändern; das weiße T-Stück mit schwarzem Abzweig; Strang, Bogen, Stapler, Rahmen und Lagerhölzer sind schwarze Striche."]],
["True diameters, lengths, heights and rod diameter; the 0.5 mm sheet is 14 to 42 mm thick so that the white rim survives the pen. A black plate with a round hole at mid length of each duct stands for the dark tunnel with daylight at its end; the lock seam is a tilted ring instead of a helix.","Wahre Durchmesser, Längen, Höhen und Stangendurchmesser; das 0,5-mm-Blech ist 14 bis 42 mm dick, damit der weiße Rand neben der Feder bleibt. Eine schwarze Platte mit rundem Loch auf halber Länge jedes Rohrs steht für den dunklen Tunnel mit Tageslicht am Ende; der Falz ist ein geneigter Ring statt einer Schraubenlinie."],
["Most turns of the lock seam, clamp lugs from 1:100, wood grain, winch rope and crank; from 1:200 on dents, tape, beads and rust; at 1:500 the hollows, sleeves and seams.","Die meisten Windungen des Falzes, Schellenlaschen ab 1:100, Holzmaserung, Windenseil und Kurbel; ab 1:200 Beulen, Klebeband, Sicken und Rost; bei 1:500 die Hohlräume, Muffen und Falze."])
VOLUME_DECISIONS=DECISIONS
DUCTS={"duct-315-left":("bundle",238,516,158),"duct-315-middle":("bundle",238,200,158),"duct-315-right":("bundle",238,-116,158),"duct-250-left":("bundle",474,358,125.5),"duct-250-right":("bundle",474,42,125.5),"duct-160-apex":("bundle",606,200,80.5),"run-duct":("run",160.5,-464,80.5)}
GAPS=(("left",[(358,238),(428,369),(288,369)]),("right",[(42,238),(112,369),(-28,369)]),("top",[(288,369),(262,554),(138,554),(112,369)]))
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
def clockwise(points):
    """🔁 The ring in the turning sense the body builder expects."""
    area=sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def rect(a,b):
    return [(a[0],b[0]),(a[1],b[0]),(a[1],b[1]),(a[0],b[1])]
def circle(a,b,r,n):
    return arc(a,b,r,0,360,n)[:-1]
def arc(a,b,r,start,end,n):
    return [(a+r*math.cos(math.radians(start+(end-start)*i/n)),b+r*math.sin(math.radians(start+(end-start)*i/n))) for i in range(n+1)]
def flat(k,view,id,bone,ink,points,depth,role="body",hole=None):
    """📄 One polygon in millimetres on the sheet of one view, open in the middle when it has a hole (front and plan only)."""
    if not hole:
        getattr(k,view)(id,bone,P(metres(points)),SWATCH[ink],role=role,z=depth/1000)
    elif k.a:
        getattr(k,view)(id,bone,P(metres(points)),SWATCH[ink],role=role,z=depth/1000)
        shape=k.a.views[{"fr":"front","pl":"plan"}[view]][-1]
        shape.pop("points"),shape.pop("closed")
        shape["kind"]="path"
        shape["d"]=" ".join("M "+" L ".join(f"{round(a,4)} {round(b,4)}" for a,b in metres(ring))+" Z" for ring in (points,hole[::-1]))
def solid(k,id,bone,ink,slot,plane,points,start,end,hole=None,role="body",**kw):
    """🔪 One extrusion in millimetres, in the body only: `side` (x, y), `front` (y, z), `top` (z, x)."""
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],plane,clockwise(metres(points)),start/1000,end/1000,material=M[slot],role=role,**({"holes":[clockwise(metres(hole))]} if hole else {}),**kw)
def across(points):
    """🔀 Points (z, y) of the front view as the (y, z) the extrusion along x reads."""
    return [(b,a) for a,b in points]
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans, with its rectangle in every view."""
    k.box(id,bone,SWATCH[ink],tuple(sum(v)/2000 for v in (x,y,z)),tuple((v[1]-v[0])/1000 for v in (x,y,z)),material=M[slot],role=role)
    flat(k,"el",id,bone,ink,rect(x,y),-z[0],role)
    flat(k,"fr",id,bone,ink,rect(z,y),x[1],role)
    flat(k,"pl",id,bone,ink,rect(x,z),y[1],role)
def plank(k,id,bone,ink,axis,x,y,z):
    """🪵️ One plank of a tilting frame, drawn as a body so that it stays right when the frame stands up."""
    c,h=[sum(v)/2000 for v in (x,y,z)],[(v[1]-v[0])/2000 for v in (x,y,z)]
    ends={"x":[(x[0]/1000,c[1],c[2],h[1],h[2]),(x[1]/1000,c[1],c[2],h[1],h[2])],"z":[(c[0],c[1],z[0]/1000,h[0],h[1]),(c[0],c[1],z[1]/1000,h[0],h[1])]}[axis]
    k.loft(id,bone,SWATCH[ink],axis,ends,e=12,z=(-z[0]/1000,x[1]/1000,y[1]/1000),material=M[4])
def pipe(k,id,bone,x,y,z,outer,rim,skin,day,n,dark=None,r=None,plan=True):
    """🌀️ One open tube along x: white sheet, black lining, and a black plate at `dark` with the round hole that shows daylight."""
    r=r or outer
    ring=circle(z,y,outer,n) if not callable(outer) else outer(0)
    bore=circle(z,y,r-rim,n) if not callable(outer) else outer(rim)
    core=circle(z,y,r-rim-skin,n) if not callable(outer) else outer(rim+skin)
    light=circle(z,y+day[1],day[0],16) if day else None
    solid(k,id,bone,"W",0,"front",across(ring),*x,hole=across(bore))
    solid(k,f"{id}-lining",bone,"K",0,"front",across(circle(z,y,r-rim+1,n) if not callable(outer) else outer(rim-1)),x[0]+2,x[1]-2,hole=across(core),role="texture")
    if dark:
        solid(k,f"{id}-dark",bone,"K",0,"front",across(bore),*dark,hole=across(light) if light else None,role="texture")
    flat(k,"el",id,bone,"W",rect(x,(y-r,y+r)),r-z)
    flat(k,"pl",id,bone,"W",rect(x,(z-r,z+r)),y+r)
    flat(k,"fr",id,bone,"W",ring,x[1],hole=light)
    flat(k,"fr",f"{id}-bore",bone,"K",bore,x[1]+.2,"texture",hole=light)
def dented(y,z,r,n):
    """🔨️ The knocked-in outline of the right DN 250: round, with one flat chord between 95 and 165 degrees."""
    return lambda inset: arc(z,y,r-inset,165,455,n)
def upright(k,id,bone,x,z,y,r,rim,floor,n):
    """🕳️ One open mouth that looks up: white collar, black lining, black floor."""
    ring,bore=circle(z,x,r,n),circle(z,x,r-rim,n)
    solid(k,id,bone,"W",0,"top",ring,*y,hole=bore)
    solid(k,f"{id}-lining",bone,"K",0,"top",circle(z,x,r-rim+1,n),y[0]+2,y[1]-2,hole=circle(z,x,r-rim-6,n),role="texture")
    solid(k,f"{id}-floor",bone,"K",0,"top",bore,floor,floor+6,role="texture")
    flat(k,"el",id,bone,"W",rect((x-r,x+r),y),r-z)
    flat(k,"fr",id,bone,"W",rect((z-r,z+r),y),x+r)
    flat(k,"pl",id,bone,"W",circle(x,z,r,n),y[1])
    flat(k,"pl",f"{id}-bore",bone,"K",circle(x,z,r-rim,n),y[1]+.2,"texture")
def bead(k,id,bone,x,y,z,r,inner,n,proud=.4):
    """⭕️ One black stop bead round a fitting along x."""
    solid(k,id,bone,"K",0,"front",across(circle(z,y,r,n)),*x,hole=across(circle(z,y,inner,n)),role="texture")
    flat(k,"el",id,bone,"K",rect(x,(y-r,y+r)),r-z+proud,"texture")
    flat(k,"pl",id,bone,"K",rect(x,(z-r,z+r)),y+r+proud,"texture")
def cuff(k,id,bone,x,z,y,r,inner,n):
    """⭕️ One black stop bead round an upright collar."""
    solid(k,id,bone,"K",0,"top",circle(z,x,r,n),*y,hole=circle(z,x,inner,n),role="texture")
    flat(k,"el",id,bone,"K",rect((x-r,x+r),y),r-z+.4,"texture")
    flat(k,"fr",id,bone,"K",rect((z-r,z+r),y),x+r+.4,"texture")
def leaning(r,n):
    """💫️ A ring (z, y) that still lies on the round duct after its two turns of 10 degrees."""
    c,t=math.cos(math.radians(10)),math.sin(math.radians(10))
    return [((a+t*t*b/c)/c,b/c) for a,b in circle(0,0,r,n)]
def seam(k,duct,number,x,w,views,n=28):
    """🖌️ One turn of the lock seam: a tilted black ring; on paper a curved stroke that thins towards the light."""
    bone,y,z,r=DUCTS[duct]
    id=f"{duct}-seam-{number}"
    solid(k,id,bone,"K",0,"front",across(leaning(r+2.2,n)),-w/2,w/2,hole=across(leaning(r-4,n)),role="texture",centre=(x/1000,y/1000,z/1000),rot=(("z",-10),("y",10)))
    turns=[-1+2*i/10 for i in range(11)]
    if "e" in views:
        line=[(x+.174*r*t-.174*r*math.sqrt(1-t*t),y+r*t,w/2*(1-.6*(t+1)/2)) for t in turns]
        flat(k,"el",id,bone,"K",[(a-h,b) for a,b,h in line]+[(a+h,b) for a,b,h in line[::-1]],r-z+1,"texture")
    if "p" in views:
        line=[(x+.174*r*t+.174*r*math.sqrt(1-t*t),z+r*t,w/2*(1-.6*(t+1)/2)) for t in turns]
        flat(k,"pl",id,bone,"K",[(a-h,b) for a,b,h in line]+[(a+h,b) for a,b,h in line[::-1]],y+r+1,"texture")
def band(k,id,duct,ink,x,start,end,proud,slot=0,level=.5):
    """🌗️ One plane that lies on a duct between two angles (0 = left, 90 = up, 180 = right): shadow, tape, bloom."""
    bone,y,z,r=DUCTS[duct]
    n=max(2,round((end-start)/12))
    solid(k,id,bone,ink,slot,"front",across(arc(z,y,r+proud,start,end,n)+arc(z,y,r-3,end,start,n)),*x,role="texture")
    side=[a for a in (start,end,180) if start<=a<=end and 90<=a<=270]+([90] if start<=90<=end else [])
    top=[a for a in (start,end,0) if start<=a<=end and 0<=a<=180]+([180] if start<=180<=end else [])
    if len(side)>1:
        ys=[y+r*math.sin(math.radians(a)) for a in side]
        flat(k,"el",id,bone,ink,rect(x,(min(ys),max(ys))),r-z+level,"texture")
    if len(top)>1:
        zs=[z+r*math.cos(math.radians(a)) for a in top]
        flat(k,"pl",id,bone,ink,rect(x,(min(zs),max(zs))),y+r+level,"texture")
def dent(k,id,ink,sections,level):
    """🤕️ One lens on the flank of the right DN 315, sections `x,y,z,half height,half depth`."""
    rows=[tuple(float(v)/1000 for v in s.split(",")) for s in sections.split()]
    k.loft(id,"bundle",SWATCH[ink],"x",rows,e=2,z=((274+level)/1000,None,(396+level)/1000),role="texture",material=M[0])
def hull(grow):
    """🎁️ The taut outline round the six ducts, `grow` millimetres off them."""
    points=sorted({(round(a,3),round(b,3)) for bone,y,z,r in list(DUCTS.values())[:6] for a,b in circle(z,y,r+grow,36)})
    def half(row):
        out=[]
        for q in row:
            while len(out)>1 and (out[-1][0]-out[-2][0])*(q[1]-out[-2][1])-(out[-1][1]-out[-2][1])*(q[0]-out[-2][0])<=0:
                out.pop()
            out.append(q)
        return out
    return half(points)[:-1]+half(points[::-1])[:-1]
def strap(k,name,x,w,proud):
    outer=hull(proud)
    ys,zs=[p[1] for p in outer],[p[0] for p in outer]
    span=(x-w/2,x+w/2)
    solid(k,f"strap-{name}","bundle","K",1,"front",across(outer),*span,hole=across(hull(-3)),role="texture")
    flat(k,"el",f"strap-{name}","bundle","K",rect(span,(min(ys),max(ys))),300,"texture")
    flat(k,"pl",f"strap-{name}","bundle","K",rect(span,(min(zs),max(zs))),688.5,"texture")
    flat(k,"fr",f"strap-{name}","bundle","K",outer,span[1],"texture",hole=hull(-3))
def gaps(k):
    """🖤️ The deep black between three touching ducts."""
    for name,points in GAPS:
        solid(k,f"gap-{name}","bundle","K",0,"front",across(points),30,2970,role="texture")
        flat(k,"fr",f"gap-{name}","bundle","K",points,2970,"texture")
def wedge(k,name,bone,ink,x,points):
    """🔺️ One wedge on a bearer from its triangle (z, y)."""
    zs,ys=[p[0] for p in points],[p[1] for p in points]
    solid(k,f"wedge-{name}",bone,ink,4,"front",across(points),*x)
    flat(k,"el",f"wedge-{name}",bone,ink,rect(x,(min(ys),max(ys))),-min(zs))
    flat(k,"fr",f"wedge-{name}",bone,ink,points,x[1])
    flat(k,"pl",f"wedge-{name}",bone,ink,rect(x,(min(zs),max(zs))),max(ys))
def rests(k,ink,wood):
    for name,x in (("a",(460,540)),("b",(2460,2540))):
        bone=f"bearer-{name}"
        slab(k,bone,bone,ink,4,x,(0,80),(-675,775))
        for at,points in (("left",[(548,80),(728,80),(728,155)]),("right",[(-148,80),(-328,80),(-328,155)]),("run-left",[(-448,80),(-328,80),(-328,130)]),("run-right",[(-480,80),(-600,80),(-600,130)])):
            wedge(k,f"{name}-{at}",bone,wood,x,points)
def frames(k,lower,upper):
    """🚪️ The two lying hanger frames, four planks each."""
    for bone,ink,y,sill,post,head in (("frame-a",lower,(0,40),(620,700),(700,3133),(3133,3213)),("frame-b",upper,(40,80),(2260,2340),(-173,2260),(-253,-173))):
        plank(k,f"{bone}-sill",bone,ink,"z",sill,y,(-1280,-760))
        plank(k,f"{bone}-head",bone,ink,"z",head,y,(-1280,-760))
        plank(k,f"{bone}-post-right",bone,ink,"x",post,y,(-1280,-1200))
        plank(k,f"{bone}-post-left",bone,ink,"x",post,y,(-840,-760))
def disc(k,id,ink,x,r,role="body"):
    """🛞️ One round piece of the truck wheel axis, seen as a disc from ahead."""
    solid(k,id,"truck",ink,3,"front",circle(75,830,r,20),*x,role=role)
    flat(k,"el",id,"truck",ink,rect(x,(75-r,75+r)),r-830,role)
    flat(k,"fr",id,"truck",ink,circle(830,75,r,20),x[1],role)
    flat(k,"pl",id,"truck",ink,rect(x,(830-r,830+r)),75+r,role)
def truck(k,steel,plate,black="K"):
    """🛻️ The hand winch truck: masts, ground legs, ties, wheels and winch stand; carriage and tines rise."""
    for name,x in (("a",1200),("b",1800)):
        slab(k,f"truck-leg-{name}","truck",black,3,(x-30,x+30),(0,30),(-240,800))
        slab(k,f"truck-mast-{name}","truck",steel,3,(x-30,x+30),(0,1000),(800,860))
        slab(k,f"fork-tine-{name}","fork",black,3,(x-50,x+50),(30,80),(-240,760))
    slab(k,"truck-tie-low","truck",steel,3,(1230,1770),(30,90),(800,860))
    slab(k,"truck-tie-top","truck",steel,3,(1230,1770),(940,1000),(800,860))
    disc(k,"truck-wheel-a",black,(1130,1170),75)
    disc(k,"truck-wheel-b",black,(1830,1870),75)
    slab(k,"truck-winch","truck",black,3,(1420,1580),(880,1000),(860,970))
    slab(k,"fork-plate","fork",plate,3,(1140,1860),(30,230),(760,800))
def hangers(k,half,proud,lugs=False):
    """🪝️ The two clamp rings on the run and their cut 8 mm rods."""
    for name,x in (("a",600),("b",2400)):
        bead(k,f"hanger-{name}-ring","run",(x-half,x+half),160.5,-464,80.5+proud,78,28,2)
        profile(k,f"hanger-{name}-rod","run","K","y",M[0],f"{x},{240+proud},-464,4,4 {x},413,-464,4,4",exp=2)
        if lugs:
            slab(k,f"hanger-{name}-lug-right","run","K",0,(x-12.5,x+12.5),(152,169),(-565,-545),"texture")
            slab(k,f"hanger-{name}-lug-left","run","K",0,(x-12.5,x+12.5),(152,169),(-383,-363),"texture")
def elbow(k,path,rim,n):
    """↪️ The upturned bend at the rear end of the run, its mouth open to the sky."""
    k.limb("bend","run","white",[(u/1000,v/1000,0,.0795,.0795) for u,v in path],e=2,z=(.5445,-.001,.32),material=M[0],turn=False)
    upright(k,"bend-collar","run",-173,-464,(320,373.5),80,rim,328,n)
def throat(k,across_path,wide):
    """🌒️ The black shadow in the tight throat of the bend, a saddle that tapers at both ends."""
    rows=((-28,141,.35),(-50,146,.8),(-72,159,1),(-94.5,181,1),(-108,203,.8),(-113,226,.35))
    k.limb("bend-throat","run","black",[(u/1000,v/1000,0,across_path*t/1000,wide*t/1000) for u,v,t in rows],e=2,z=(.5448,None,.3205),role="texture",material=M[0],turn=False)
def fifty(k):
    frames(k,"L","W")
    rests(k,"L","W")
    for number,ends in enumerate(("760,40,-1240,4 1420,40,-1236,0","2520,40,-1250,4 3050,40,-1238,0"),1):
        stroke(k,f"grain-a-{number}","frame-a","K",M[4],ends)
    for number,ends in enumerate(("40,80,-1252,4 780,80,-1238,0","1180,80,-812,4 1900,80,-798,0","-60,80,-790,4 420,80,-800,0"),1):
        stroke(k,f"grain-b-{number}","frame-b","K",M[4],ends)
    truck(k,"W","L")
    for name,x in (("a",1200),("b",1800)):
        slab(k,f"truck-slot-{name}","truck","K",3,(x-9,x+9),(250,925),(797,800),"texture")
    disc(k,"truck-hub-b","W",(1870,1873),26,"texture")
    slab(k,"truck-drum","truck","W",3,(1455,1545),(915,965),(970,972),"texture")
    gaps(k)
    span=(0,3000)
    for duct,rim,day in (("duct-315-left",18,(64,20)),("duct-315-middle",18,(64,20)),("duct-315-right",18,(64,20)),("duct-250-left",17,(44,14)),("duct-160-apex",15,(24,8))):
        bone,y,z,r=DUCTS[duct]
        pipe(k,duct,bone,span,y,z,r,rim,9,day,36,(1490,1510))
    pipe(k,"duct-250-right","bundle",(0,2780),474,42,125.5,17,9,(44,14),36,(1490,1510))
    pipe(k,"duct-250-right-end","bundle",(2780,3000),474,42,dented(474,42,125.5,28),17,9,(44,14),36,r=125.5)
    flat(k,"fr","duct-250-right-fold","bundle","K",arc(42,474,125.5,95,165,8),2781,"texture")
    solid(k,"duct-250-right-fold","bundle","K",0,"front",across(arc(42,474,124.5,95,165,8)),2776,2784,role="texture")
    solid(k,"duct-250-right-facet","bundle","L",0,"front",across([(31,599),(-79,506.5),(-80.5,508),(29.5,600.5)]),2784,3000,role="texture")
    flat(k,"el","duct-250-right-facet","bundle","L",[(2784,506),(3000,506),(3000,599),(2784,599)],84.5,"texture")
    flat(k,"pl","duct-250-right-facet","bundle","L",[(2784,-79),(3000,-79),(3000,31),(2784,31)],600.5,"texture")
    stroke(k,"duct-250-right-crease","bundle","K",M[0],"2782,588,16,7 2660,520,-76,0")
    for duct,views,places in (("duct-315-left","p",(150,275,400,775,1025,1400,1525,1775,2275,2400,2650,2900)),("duct-315-right","ep",(230,480,605,980,1730,1855,1980,2355,2480,2855)),("duct-250-left","p",(190,440,565,815,1190,1315,1690,2065,2190,2565,2815)),("duct-250-right","ep",(110,235,610,735,860,1235,1610,1735,1985,2360,2485,2610)),("duct-160-apex","ep",(170,295,545,1045,1170,1295,1670,1920,2045,2420,2670,2795)),("run-duct","ep",(130,255,380,755,880,1255,1505,1630,2005,2130,2255,2630,2755))):
        for number,x in enumerate(places,1):
            seam(k,duct,number,x,9,views)
    band(k,"cast-250-right","duct-315-right","K",(0,2992),76,112,2.4,level=1.6)
    band(k,"cast-apex","duct-250-right","K",(0,2776),50,84,2.4,level=1.6)
    band(k,"shade-315-left","duct-315-left","L",(4,2996),-38,24,1)
    band(k,"shade-250-left","duct-250-left","L",(4,2996),-22,28,1)
    band(k,"shade-250-right","duct-250-right","L",(4,2776),190,216,1)
    band(k,"shade-run","run-duct","L",(4,2996),196,240,1)
    dent(k,"dent-hollow","L","1050,300,-252,2,2 1190,306,-250,34,12 1360,308,-249,38,13 1550,300,-252,2,2",2)
    dent(k,"dent-fold","K","1085,316,-250,1,2 1210,331,-244,9,9 1370,334,-243,11,9 1530,316,-250,1,2",3)
    for id,duct,x,a,b in (("bloom-1","duct-250-right",(1360,1520),128,158),("bloom-2","duct-315-right",(2060,2270),148,172),("bloom-3","run-duct",(930,1130),100,150),("bloom-4","duct-250-left",(1800,1980),62,96),("bloom-5","duct-160-apex",(1480,1610),96,146)):
        band(k,id,duct,"L",x,a,b,1,level=.4)
    band(k,"tape-run","run-duct","D",(2925,2978),-30,210,2,2,1.2)
    band(k,"tape-run-torn","run-duct","D",(2895,2926),108,164,2,2,1.2)
    band(k,"tape-315","duct-315-right","D",(28,82),105,255,2,2,1.2)
    band(k,"tape-315-torn","duct-315-right","D",(81,112),120,158,2,2,1.2)
    band(k,"tape-250","duct-250-left","D",(2938,2996),-30,120,2,2,1.2)
    strap(k,"a",900,20,3)
    strap(k,"b",2100,20,3)
    pipe(k,"sleeve-a","bundle",(3000,3054),238,200,157.5,18,9,(64,20),36)
    bead(k,"sleeve-a-bead","bundle",(3000,3013),238,200,163,150,36)
    pipe(k,"sleeve-b","bundle",(-54,0),238,516,157.5,18,9,(64,20),36)
    bead(k,"sleeve-b-bead","bundle",(-13,0),238,516,163,150,36)
    pipe(k,"tee","bundle",(3000,3300),474,358,125,17,28,(44,14),36)
    bead(k,"tee-bead-a","bundle",(3000,3011),474,358,131,120,36)
    bead(k,"tee-bead-b","bundle",(3250,3261),474,358,131,120,36)
    upright(k,"tee-branch","bundle",3130,358,(566,689),80,15,604,28)
    cuff(k,"tee-branch-bead","bundle",3130,358,(640,651),86,74,28)
    solid(k,"tee-shade","bundle","L",0,"front",across(arc(358,474,126,-32,26,5)+arc(358,474,122,26,-32,5)),3013,3249,role="texture")
    flat(k,"pl","tee-shade","bundle","L",rect((3013,3249),(471,484)),599.4,"texture")
    pipe(k,"run-duct","run",span,160.5,-464,80.5,15,8,None,32,(2880,2900))
    elbow(k,((20,80.5),(-13,80.5),(-54,86),(-93,102),(-126,127),(-151,160.5),(-167.5,199),(-173,241)),14,28)
    bead(k,"bend-bead-low","run",(-11,0),160.5,-464,86,74,28)
    cuff(k,"bend-bead-high","run",-173,-464,(326,337),86,74,28)
    k.limb("bend-seam","run","black",[(u/1000,v/1000,-.0765,r/1000,r/1000) for u,v,r in ((-20,84,2),(-60,93,4),(-100,113,5),(-133,143,5),(-157,185,4),(-167,232,1.5))],e=2,z=(.5452,None,None),role="texture",material=M[0],turn=False)
    hangers(k,12.5,3,lugs=True)
def hundred(k):
    frames(k,"L","W")
    rests(k,"L","W")
    truck(k,"W","L")
    gaps(k)
    span=(0,3000)
    for duct,rim,day in (("duct-315-left",27,(62,20)),("duct-315-middle",27,(62,20)),("duct-315-right",27,(62,20)),("duct-250-left",25,(42,13)),("duct-160-apex",22,(20,6))):
        bone,y,z,r=DUCTS[duct]
        pipe(k,duct,bone,span,y,z,r,rim,14,day,28,(1485,1515))
    pipe(k,"duct-250-right","bundle",(0,2760),474,42,125.5,25,14,(42,13),28,(1485,1515))
    pipe(k,"duct-250-right-end","bundle",(2760,3000),474,42,dented(474,42,125.5,22),25,14,(42,13),28,r=125.5)
    flat(k,"fr","duct-250-right-fold","bundle","K",arc(42,474,125.5,95,165,6),2761,"texture")
    solid(k,"duct-250-right-fold","bundle","K",0,"front",across(arc(42,474,124.5,95,165,6)),2752,2768,role="texture")
    solid(k,"duct-250-right-facet","bundle","L",0,"front",across([(31,599),(-79,506.5),(-81.5,509),(28.5,601.5)]),2768,3000,role="texture")
    flat(k,"el","duct-250-right-facet","bundle","L",[(2768,506),(3000,506),(3000,599),(2768,599)],84.5,"texture")
    flat(k,"pl","duct-250-right-facet","bundle","L",[(2768,-79),(3000,-79),(3000,31),(2768,31)],600.5,"texture")
    for duct,views,places in (("duct-315-left","p",(260,510,1260,1510,2010,2510)),("duct-315-right","ep",(340,590,1840,2340,2590)),("duct-250-left","p",(180,680,1180,1680,2430,2680)),("duct-250-right","ep",(210,460,1210,1460,1960,2460)),("duct-160-apex","ep",(300,550,1300,1800,2300,2550)),("run-duct","ep",(240,900,1150,1650,1900,2650))):
        for number,x in enumerate(places,1):
            seam(k,duct,number,x,20,views,22)
    band(k,"cast-250-right","duct-315-right","K",(0,2990),76,114,4,level=1.6)
    band(k,"cast-apex","duct-250-right","K",(0,2752),50,86,4,level=1.6)
    band(k,"shade-315-left","duct-315-left","L",(6,2994),-38,26,2)
    band(k,"shade-250-left","duct-250-left","L",(6,2994),-24,34,2)
    dent(k,"dent-hollow","L","1040,300,-252,2,2 1190,306,-250,38,13 1370,308,-249,42,14 1560,300,-252,2,2",2)
    dent(k,"dent-fold","K","1080,316,-250,1,2 1210,333,-242,14,11 1380,335,-241,15,11 1540,316,-250,1,2",3)
    band(k,"tape-run","run-duct","K",(2915,2978),-30,210,3,2,1.2)
    band(k,"tape-315","duct-315-right","K",(25,90),105,255,3,2,1.2)
    strap(k,"a",900,28,4)
    strap(k,"b",2100,28,4)
    pipe(k,"sleeve-a","bundle",(3000,3054),238,200,157.5,27,14,(62,20),28)
    pipe(k,"sleeve-b","bundle",(-54,0),238,516,157.5,27,14,(62,20),28)
    pipe(k,"tee","bundle",(3000,3300),474,358,125,25,22,(42,13),28)
    bead(k,"tee-bead","bundle",(3000,3021),474,358,131,118,28)
    upright(k,"tee-branch","bundle",3130,358,(566,689),80,22,604,22)
    pipe(k,"run-duct","run",span,160.5,-464,80.5,22,10,None,24,(2870,2900))
    elbow(k,((20,80.5),(-13,80.5),(-54,86),(-93,102),(-126,127),(-151,160.5),(-167.5,199),(-173,241)),22,22)
    throat(k,22,64)
    bead(k,"bend-bead","run",(-20,0),160.5,-464,86,74,24)
    hangers(k,14,4)
def twohundred(k):
    frames(k,"K","K")
    rests(k,"K","K")
    truck(k,"K","K")
    gaps(k)
    span=(0,3000)
    for duct,rim,day in (("duct-315-left",42,(56,18)),("duct-315-middle",42,(56,18)),("duct-315-right",42,(56,18)),("duct-250-left",38,(36,10)),("duct-250-right",38,(36,10)),("duct-160-apex",32,None)):
        bone,y,z,r=DUCTS[duct]
        pipe(k,duct,bone,span,y,z,r,rim,16,day,22,(1470,1530))
    for duct,views,places in (("duct-315-left","p",(480,1500,2540)),("duct-315-right","ep",(380,1620,2420)),("duct-250-left","p",(620,1420,2660)),("duct-250-right","ep",(420,1260,2520)),("duct-160-apex","ep",(560,1740,2480)),("run-duct","ep",(1000,2000))):
        for number,x in enumerate(places,1):
            seam(k,duct,number,x,40,views,18)
    band(k,"cast-250-right","duct-315-right","K",(0,2985),76,116,8,level=1.6)
    band(k,"cast-apex","duct-250-right","K",(0,2985),50,88,8,level=1.6)
    strap(k,"a",900,45,6)
    strap(k,"b",2100,45,6)
    pipe(k,"sleeve-a","bundle",(3000,3054),238,200,157.5,42,16,(56,18),22)
    pipe(k,"sleeve-b","bundle",(-54,0),238,516,157.5,42,16,(56,18),22)
    pipe(k,"tee","bundle",(3000,3300),474,358,125,38,12,(36,10),22)
    upright(k,"tee-branch","bundle",3130,358,(570,689),80,32,610,18)
    pipe(k,"run-duct","run",span,160.5,-464,80.5,32,12,None,20,(2850,2900))
    elbow(k,((20,80.5),(-13,80.5),(-54,86),(-93,102),(-126,127),(-151,160.5),(-167.5,199),(-173,241)),32,18)
    throat(k,26,66)
    hangers(k,18,6)
def fivehundred(k):
    for bone,y,sill,post,head in (("frame-a",(0,75),(620,700),(700,3133),(3133,3213)),("frame-b",(75,150),(2260,2340),(-173,2260),(-253,-173))):
        plank(k,f"{bone}-sill",bone,"K","z",sill,y,(-1280,-760))
        plank(k,f"{bone}-head",bone,"K","z",head,y,(-1280,-760))
        plank(k,f"{bone}-post-right",bone,"K","x",post,y,(-1280,-1200))
        plank(k,f"{bone}-post-left",bone,"K","x",post,y,(-840,-760))
    for name,x in (("a",(460,540)),("b",(2460,2540))):
        slab(k,f"bearer-{name}",f"bearer-{name}","K",4,x,(0,80),(-675,775))
    for name,x in (("a",(1163,1238)),("b",(1762,1837))):
        slab(k,f"truck-mast-{name}","truck","K",3,x,(0,1000),(800,875))
    slab(k,"truck-tie","truck","K",3,(1238,1762),(925,1000),(800,875))
    slab(k,"truck-winch","truck","K",3,(1420,1580),(880,1000),(875,970))
    slab(k,"fork-plate","fork","K",3,(1140,1860),(5,230),(725,800))
    for name,x in (("a",(1150,1250)),("b",(1750,1850))):
        slab(k,f"fork-tine-{name}","fork","K",3,x,(5,80),(-240,725))
    pile=[(-116,80),(516,80),(596,102),(654,160),(674,238),(660,304),(470,533),(428,578),(262,660),(200,686),(138,660),(-28,578),(-70,533),(-260,304),(-274,238),(-254,160),(-196,102)]
    solid(k,"pile","bundle","W",0,"front",across(pile),0,3000)
    flat(k,"el","pile","bundle","W",rect((0,3000),(80,686)),274)
    flat(k,"pl","pile","bundle","W",rect((0,3000),(-274,674)),686)
    flat(k,"fr","pile","bundle","W",pile,3000)
    for name,z,y,r in (("315-left",505,235,88),("315-middle",200,235,88),("315-right",-105,235,88),("250-right",50,455,70),("160",200,595,50)):
        flat(k,"fr",f"dot-{name}","bundle","K",circle(z,y,r,16),3000.5,"texture")
        solid(k,f"dot-{name}","bundle","K",0,"front",across(circle(z,y,r,16)),-8,3008,role="texture")
    solid(k,"dot-250-left","bundle","K",0,"front",across(circle(350,455,70,16)),-8,2990,role="texture")
    for name,line in (("right",[(-218,354),(-128,463),(-142,474),(-232,365)]),("left",[(618,354),(528,463),(542,474),(632,365)])):
        zs,ys=[p[0] for p in line],[p[1] for p in line]
        solid(k,f"groove-{name}","bundle","K",0,"front",across(line),0,3000,role="texture")
        flat(k,"pl",f"groove-{name}","bundle","K",rect((0,3000),(min(zs)+18,max(zs)-18)),687,"texture")
        if name=="right":
            flat(k,"el",f"groove-{name}","bundle","K",rect((0,3000),(372,456)),275,"texture")
    for name,x in (("a",(862,938)),("b",(2062,2138))):
        solid(k,f"strap-{name}","bundle","K",1,"front",across(hull(15)),*x,role="texture")
        flat(k,"el",f"strap-{name}","bundle","K",rect(x,(70,700)),276,"texture")
        flat(k,"pl",f"strap-{name}","bundle","K",rect(x,(-288,688)),688,"texture")
        flat(k,"fr",f"strap-{name}","bundle","K",hull(15),x[1],"texture")
    profile(k,"tee","bundle","W","x",M[0],"2990,474,358,125,125 3295,474,358,125,125",exp=2)
    solid(k,"tee-dot","bundle","K",0,"front",across(circle(358,474,68,16)),3290,3308,role="texture")
    flat(k,"fr","tee-dot","bundle","K",circle(358,474,68,16),3300.5,"texture")
    profile(k,"tee-branch","bundle","K","y",M[0],"3130,560,358,80,80 3130,689,358,80,80",exp=2)
    profile(k,"run-duct","run","K","x",M[0],"-10,160.5,-464,80.5,80.5 3000,160.5,-464,80.5,80.5",exp=2)
    k.limb("bend","run","black",[(u/1000,v/1000,0,.08,.08) for u,v in ((10,80.5),(-54,86),(-93,102),(-126,127),(-151,160.5),(-167.5,199),(-173,241),(-173,293.5))],e=2,z=(.5445,-.001,.374),material=M[0],turn=False)
    for name,x in (("a",(545,620)),("b",(2415,2490))):
        slab(k,f"hanger-{name}","run","K",0,x,(200,413),(-501.5,-426.5))
def figure(k,s):
    {"50":fifty,"100":hundred,"200":twohundred,"500":fivehundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
