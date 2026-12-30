"""🏭️ A dismantled stainless chimney lies in two layers in notched yokes on a pallet: white double-wall pipes with black mirror streaks, black sooted spigots and locking bands, toned heat tint at every joint, the tee's branch standing up behind, console, bend and hooded cap beside it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-stainless-flue-sections"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["stainless-shell","stainless-liner","heat-tint","stainless-band","softwood","galvanised-rod","label-residue"]
STEEL,SOOT,TINT,BAND,WOOD,ROD,GHOST=range(7)
NOTES=text("A dismantled stainless chimney lies in two layers in notched yokes on a pallet: white double-wall pipes with black mirror streaks, black sooted spigots and locking bands, toned heat tint at every joint, the branch of the tee standing up behind, console, bend and hooded cap beside it.","Ein abgebauter Edelstahlschornstein liegt in zwei Lagen in ausgeklinkten Jochen auf einer Palette: weiße doppelwandige Rohre mit schwarzen Spiegelstreifen, schwarzen verrußten Einsteckenden und Klemmbändern, getönten Anlauffarben an jedem Stoß, dahinter der aufragende Abzweig des T-Stücks, daneben Konsole, Bogen und Regenhaube.")
DECISIONS=bilingual_decisions([
["Hollow pipes: white wall, black sooted bore with a disc of daylight, black spigot, black locking band with its clasp; the shine of the steel as broken black streaks; heat tint in two hard steps, dark at the joint and light beyond; the weld seam, two torn label ghosts; tee with its saddle line, bend, console, two clamps, and the hood as a cone with black wedges; toned notched yokes with black rods, every board of the pallet.","Hohle Rohre: weiße Wand, schwarze verrußte Bohrung mit einer Scheibe Tageslicht, schwarzes Einsteckende, schwarzes Klemmband mit Verschluss; der Glanz des Stahls als unterbrochene schwarze Streifen; Anlauffarben in zwei harten Stufen, dunkel am Stoß und hell daneben; die Schweißnaht, zwei eingerissene Etikettenschatten; T-Stück mit Sattellinie, Bogen, Konsole, zwei Halter und die Haube als Kegel mit schwarzen Keilen; getönte ausgeklinkte Joche mit schwarzen Stangen, jedes Brett der Palette."],
["Hollow pipes with a wider white wall, one streak each and one tone of heat tint at the banded end; the label ghosts; tee, bend, console, clamps and cap with one wedge; toned yokes, pallet board by board on toned blocks.","Hohle Rohre mit breiterer weißer Wand, je einem Streifen und einem Ton Anlauffarbe am Ende mit Band; die Etikettenschatten; T-Stück, Bogen, Konsole, Halter und Regenhaube mit einem Keil; getönte Joche, Palette Brett für Brett auf getönten Klötzen."],
["White hollow pipes with black bands, spigots and one broad streak, lying in black yokes tied by black posts; white hood, black clamps, white deck on black runners.","Weiße hohle Rohre mit schwarzen Bändern, Einsteckenden und einem breiten Streifen in schwarzen Jochen, die schwarze Pfosten verbinden; weiße Haube, schwarze Halter, weißes Deck auf schwarzen Kufen."],
["A sign: six white bars with black banded ends and a white dot of daylight in black yokes on black posts on a white deck over a black base; the white tee branch, mitred bend, console and hood beside them.","Ein Zeichen: sechs weiße Balken mit schwarzen Enden und einem weißen Punkt Tageslicht in schwarzen Jochen auf schwarzen Pfosten auf einem weißen Deck über schwarzem Unterbau; daneben der weiße Abzweig, der Bogen auf Gehrung, Konsole und Haube."]],
["True diameters, lengths, joints and heights. The white wall in the end view is 30 mm at 1:50 as built, 38 mm at 1:100 and 45 mm at 1:200; the liner is a 9 to 14 mm black skin; sheets of the console are 10 to 40 mm thick; bands are 30 mm wide, 75 mm at 1:500; the 12 mm rods are 12 mm at 1:50, 16 mm at 1:100, a post of 30 by 20 mm at 1:200 and of 60 by 50 mm at 1:500, so that the upper yokes never float. A black plate with a round hole at mid length stands for the dark bore with daylight at its end.","Wahre Durchmesser, Längen, Stöße und Höhen. Die weiße Wand in der Stirnansicht ist 30 mm bei 1:50 wie gebaut, 38 mm bei 1:100 und 45 mm bei 1:200; das Innenrohr ist eine 9 bis 14 mm dicke schwarze Haut; die Bleche der Konsole sind 10 bis 40 mm dick; Bänder sind 30 mm breit, 75 mm bei 1:500; die 12 mm dicken Stangen sind 12 mm bei 1:50, 16 mm bei 1:100, ein Pfosten von 30 mal 20 mm bei 1:200 und von 60 mal 50 mm bei 1:500, damit die oberen Joche nie schweben. Eine schwarze Platte mit rundem Loch auf halber Länge steht für die dunkle Bohrung mit Tageslicht am Ende."],
["Mineral wool, nuts, nails and rivets; clasps, seam, drain and the second tone of tint from 1:100; tint, labels and cap straps from 1:200; the hollows and streaks at 1:500.","Mineralwolle, Muttern, Nägel und Nieten; Verschlüsse, Naht, Ablauf und der zweite Ton der Anlauffarben ab 1:100; Anlauffarben, Etiketten und Haubenstege ab 1:200; die Hohlräume und Streifen bei 1:500."])
VOLUME_DECISIONS=DECISIONS
TURN={"console":(("z",90),),"cap":(("z",90),),"bend":(("z",90),),"bend-out":(("z",135),)}
PIPES=("pipe-1","pipe-2","pipe-3","pipe-4","pipe-5")
TO=((0,0,-1),(1,0,0),(0,1,0))
BACK={"console":.35,"bend":.35,"bend-out":.35,"cap":.25,"clamp-1":.35,"clamp-2":.35}
def ccw(ring):
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def fine(ring):
    return [[round(v/1000,5) for v in p] for p in ring]
def circle(a,b,r,n):
    return [(a+r*math.cos(math.tau*i/n),b+r*math.sin(math.tau*i/n)) for i in range(n)]
def fan(a,b,r0,r1,start,end):
    """🌗️ A piece of a ring between two angles, 0 along the second axis and 90 along the first."""
    n=max(2,round((end-start)/8))
    turns=[math.radians(start+(end-start)*i/n) for i in range(n+1)]
    return [(a+r1*math.sin(t),b+r1*math.cos(t)) for t in turns]+[(a+r0*math.sin(t),b+r0*math.cos(t)) for t in turns[::-1]]
def near(k,bone,points):
    """🎚️ Nearest rest-pose point towards the side elevation, front and plan."""
    world=[k.W(bone,tuple(v/1000 for v in p)) for p in points]
    return [max(sum(a*b for a,b in zip(p,d)) for p in world) for d in TO]
def lying(k,bone,normal,skin,points,lift=.0006):
    """🏷️ Depths of a mark on a round skin: just over the skin where the mark faces the view, its own depth elsewhere."""
    o,q=k.W(bone,(0,0,0)),k.W(bone,normal)
    own,over=near(k,bone,points),near(k,bone,skin)
    return [b+lift if sum((v-w)*c for v,w,c in zip(q,o,d))>.05 else a for a,b,d in zip(own,over,TO)]
def sunk(bone,depth):
    """🪜️ The fittings behind the pipes keep their own order in the side elevation but lie under every loft, so clamps and bend come to the front when they stand at the wall."""
    return [depth[0]-BACK.get(bone,0),*depth[1:]]
def carve(k,id,bone,ink,slot,role,kind,fields):
    if k.m:
        k.m.put(id,bone,SWATCH[ink],kind,fields,centre=k.W(bone,(0,0,0)),rot=TURN.get(bone,()),role=role,material=M[slot])
def trace(k,id,bone,ink,slot,role,geometry,depth,solid=None):
    """🖊️ One outline in the frame of its bone with its placement, the same in every view."""
    if k.a:
        for view,z in zip(("elevation","front","plan"),depth):
            k.a.views[view].append({**geometry,"id":id,"bone":bone,"role":role,"material":M[slot],"z":round(z,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],**({"solid":solid} if solid else {})})
def outline(ring):
    return {"kind":"poly","points":fine(ring),"closed":True}
def push(k,id,bone,ink,slot,sweep,ring,low,high,hole=None,role="body",depth=None,line=None,drawn=None):
    """🔪️ One outline in millimetres pushed through: `u` reads (v, w), `v` reads (u, w), `w` reads (u, v). The hole belongs to the body; on paper the bore is a black disc of its own, so a pipe stays white from the side in every pose."""
    plane={"u":"yz","v":"zx","w":"xy"}[sweep]
    flip=(lambda r:[(b,a) for a,b in r]) if sweep=="v" else (lambda r:r)
    carve(k,id,bone,ink,slot,role,"extrude",{"profile":fine(ccw(flip(ring))),"plane":plane,"from":low/1000,"to":high/1000,**({"holes":[fine(ccw(flip(hole))[::-1])]} if hole else {})})
    stand={"u":lambda a,b,c:(c,a,b),"v":lambda a,b,c:(a,c,b),"w":lambda a,b,c:(a,b,c)}[sweep]
    rest=k.W(bone,(0,0,0))[2]*1000 if sweep=="w" else 0
    depth=depth or near(k,bone,[stand(a,b,c) for a,b in ring for c in (low,high)])
    trace(k,id,bone,ink,slot,line or role,drawn or outline(ring),depth if drawn else sunk(bone,depth),None if drawn else {"kind":"extruded","sweep":sweep,"z0":round((low+rest)/1000,5),"z1":round((high+rest)/1000,5)})
def box(k,id,bone,ink,slot,u,v,w,role="body"):
    push(k,id,bone,ink,slot,"v",[(u[0],w[0]),(u[1],w[0]),(u[1],w[1]),(u[0],w[1])],*v,role=role)
def tube(k,id,bone,ink,slot,span,outer,inner,n,axis="u",at=0,role="body",under=None,line=None,side=None,true=False):
    """⭕️ One open ring or, with no inner radius, one round bar along the bone or standing on it at `at`; a ring that reaches over the mouth `under` is painted below its face when the mouth looks at the view. `side` types its layer in the side elevation, where the poses keep the typed order: liners lie under every shell they are pushed into. `true` draws a loft, whose depth the poses read from its skin."""
    a=at if axis=="v" else 0
    stand=(lambda p,q,c:(c,p,q)) if axis=="u" else (lambda p,q,c:(p,c,q))
    depth=near(k,bone,[stand(p,q,c) for p,q in circle(a,0,outer,n) for c in span])
    if side is not None:
        depth[0]=side
    if under:
        face=near(k,bone,[stand(a if axis=="v" else 0,0,under)])
        way=[sum((v-w)*c for v,w,c in zip(k.W(bone,(1,0,0) if axis=="u" else (0,1,0)),k.W(bone,(0,0,0)),d)) for d in TO]
        depth=[f-.0005 if w>.9 else z for z,f,w in zip(depth,face,way)]
    push(k,id,bone,ink,slot,axis,circle(at if axis=="v" else 0,0,outer,n),*span,hole=circle(at if axis=="v" else 0,0,inner,n) if inner else None,role=role,depth=depth,line=line,drawn=None if not true else {"kind":"loft","sections":[{"at":[round(v/1000,5) for v in stand(a,0,c)],"rx":outer/1000,"ry":outer/1000,"exponent":2} for c in span]})
def eye(k,id,bone,span,r,day,n,axis="u",at=0,mouth=None):
    """🕳️ The black plate inside a bore, with an off-centre hole for the daylight; on paper a black disc and a white one lie in the `mouth`."""
    a=at if axis=="v" else 0
    paper,k.a=k.a,None
    push(k,id,bone,"K",SOOT,axis,circle(a,0,r,n),*span,hole=circle(a+day[1],day[2],day[0],16) if day else None,role="texture")
    k.a,body=paper,k.m
    if mouth and k.a:
        k.m=None
        push(k,id,bone,"K",SOOT,axis,circle(a,0,r-1,n),mouth-1,mouth+.4,role="texture")
        push(k,f"{id}-day",bone,"W",SOOT,axis,circle(a+day[1],day[2],day[0],16),mouth-1,mouth+.8,role="texture")
        k.m=body
def patch(k,id,bone,ink,slot,span,r,proud,start,end,axis="u",at=0):
    """🌗️ A plane that lies on a round skin between two angles: streak or label."""
    a=at if axis=="v" else 0
    mid=math.radians((start+end)/2)
    normal=(0,math.sin(mid),math.cos(mid)) if axis=="u" else (math.sin(mid),0,math.cos(mid))
    stand=(lambda p,q,c:(c,p,q)) if axis=="u" else (lambda p,q,c:(p,c,q))
    ring=fan(a,0,r-3,r+proud,start,end)
    depth=lying(k,bone,normal,[stand(p,q,c) for p,q in circle(a,0,r,24) for c in span],[stand(p,q,c) for p,q in ring for c in span],proud/1000+.0001)
    push(k,id,bone,ink,slot,axis,ring,*span,role="texture",depth=depth)
def cone(k,id,bone,ink,slot,outer,inner,role="body",lift=(0,0,0)):
    """🎩️ One shell turned about its bone, profiles (u, radius)."""
    carve(k,id,bone,ink,slot,role,"revolve",{"profile":fine([*outer,*inner,outer[0]]),"axis":[1,0,0],"origin":[0,0,0]})
    depth=[z+up for z,up in zip(near(k,bone,[(u,r*a,r*b) for u,r in outer for a,b in ((1,0),(-1,0),(0,1),(0,-1))]),lift)]
    trace(k,id,bone,ink,slot,"detail" if ink=="L" else role,outline([(outer[0][0],0),*outer,(outer[-1][0],0)]),sunk(bone,depth),{"kind":"revolved","axisBone":bone,"axis":"u","axisX":0,"axisZ":0,"mirror":True})
def path(k,id,bone,ink,slot,rows,depth=None,role="body"):
    """🪱️ A loft along a path in the frame of its bone, rows `(u, v, w, half height, half width)`."""
    k.limb(id,bone,SWATCH[ink],[tuple(v/1000 for v in r) for r in rows],e=2,z=depth or near(k,bone,[(u,v+a*h,w+b*t) for u,v,w,h,t in rows for a,b in ((1,0),(-1,0),(0,1),(0,-1))]),role=role,material=M[slot],turn=False)
def wedge(k,id,turn,base,tip,ink="K",slot=STEEL):
    """🔺️ One radial wedge on the hood from its rim to its tip, rows `(u, radius, half thickness, half width)`."""
    c,s=math.cos(math.radians(turn)),math.sin(math.radians(turn))
    skin=[(275,150*a,150*b) for a,b in ((1,0),(-1,0),(0,1),(0,-1))]+[(340,0,0)]
    slope,rise=math.hypot(tip[0]-base[0],tip[1]-base[1]),tip[0]-base[0]
    run=(tip[1]-base[1])/slope
    across,along=(0,c,-s),(rise/slope,run*s,run*c)
    normal=tuple(along[i-2]*across[i-1]-along[i-1]*across[i-2] for i in range(3))
    turned=_quat([[across[i],normal[i],along[i]] for i in range(3)])
    rows=[{"at":[round(v/1000,5) for v in (u,r*s,r*c)],"rx":t/1000,"ry":h/1000,"rotation":turned} for u,r,h,t in (base,tip)]
    depth=lying(k,"cap",(.4,s,c),skin,[(u,r*s,r*c) for u,r,h,t in (base,tip)],.0012)
    carve(k,id,"cap",ink,slot,"texture","loft",{"sections":rows,"capStart":True,"capEnd":True})
    trace(k,id,"cap",ink,slot,"texture",{"kind":"loft","sections":rows},sunk("cap",depth))
def swept(k,id,ink,slot,out,side,rows,role="body",depth=None):
    """↪️ A round piece on the 45 degree knee, `out` away from the axis of the bend and `side` across it, rows `(angle, half height, half width)`."""
    points=[(80+(210+out)*math.sin(math.radians(a)),210-(210+out)*math.cos(math.radians(a)),side,h,t) for a,h,t in rows]
    if side<0:
        depth=[-.2395,*near(k,"bend",rows_of(points))[1:]]
    path(k,id,"bend",ink,slot,points,depth,role)
def yoke(k,id,ink,x,low,high,under,over,r,n):
    """🪵️ One notched timber across the pipes: round notches about the heights `under` and `over`."""
    def notch(y,edge,sign,z):
        half=math.acos(abs(edge-y)/r)
        return [(y+sign*r*math.cos(t),z+r*math.sin(t)) for t in (-half+2*half*i/n for i in range(n+1))]
    ring=[(low,-500)]
    for z in (-385,-155,75):
        ring+=notch(under,low,1,z) if under else []
    ring+=[(low,200),(high,200)]
    for z in (75,-155,-385):
        ring+=notch(over,high,-1,z)[::-1]
    push(k,id,"frames",ink,WOOD,"u",ring+[(high,-500)],*x)
def element(k,bone,span,socket,rim,skin,n,day,spigot=-60,name=None):
    """🧱️ One double-wall piece: white shell, black sooted liner with its spigot, black eye with daylight."""
    name=name or bone
    tube(k,f"{name}-shell",bone,"W",STEEL,span,105,105-rim,n)
    tube(k,f"{name}-liner",bone,"K",SOOT,(spigot,span[1]-socket),75,75-skin if rim<=30 else 105-rim-skin,n,role="detail",side={"tee":-.7,"cap":-.3}.get(bone,-.2))
    if day:
        eye(k,f"{name}-eye",bone,day[0],106-rim,day[1],n,mouth=span[1] if day[1] else None)
def lining(k,id,bone,span,outer,inner,n):
    """🖤️ The sooted skin inside a shell, unseen from outside and therefore in the body only."""
    paper,k.a=k.a,None
    tube(k,id,bone,"K",SOOT,span,outer,inner,n,role="texture")
    k.a=paper
def ring(k,id,bone,ink,slot,span,r,n,axis="u",at=0,role="texture",under=None,side=None):
    """💍️ A band or a belt of tint round the shell, on paper with its own line."""
    tube(k,id,bone,ink,slot,span,r,102,n,axis,at,role,under,"detail",side)
def rows_of(rows):
    return [(u,v+h,w) for u,v,w,h,t in rows]+[(u+h,v,w) for u,v,w,h,t in rows]
def saddle(k,r,ink="K",rise=0):
    """✒️ The welded line where the branch meets the run, one stroke per quarter."""
    for name,a,b in (("front-right",1,-1),("back-right",-1,-1),("front-left",1,1),("back-left",-1,1)):
        rows=[(250+a*t,t+rise,b*math.sqrt(max(106**2-t*t,0)),r,r) for t in (4,36,70,96,105)]
        path(k,f"tee-saddle-{name}","tee",ink,TINT,rows,[.045 if b<0 else -.9,*near(k,"tee",rows_of(rows))[1:]],role="texture")
def cheeks(k,n):
    """🌙️ The two white cheeks under the branch, between its round foot and the run."""
    half=[(-73,76),(-54,90),(-32,100),(0,105),(32,100),(54,90),(73,76)]
    for name,side in (("right",-1),("left",1)):
        push(k,f"tee-cheek-{name}","tee","W",STEEL,"v",[(250+u,side*w) for u,w in half],0,80,role="texture")
def fifty(k):
    for i,z in enumerate((-500,-350,-200,-50,100,250,400),1):
        box(k,f"deck-{i}","pallet","L" if i==6 else "W",WOOD,(0,1200),(122,144),(z,z+100))
    for i,x in enumerate((0,527.5,1055),1):
        box(k,f"cross-{i}","pallet","K",WOOD,(x,x+145),(100,122),(-500,500))
        for name,z in (("right",-500),("middle",-50),("left",400)):
            box(k,f"block-{name}-{i}","pallet","L",WOOD,(x,x+145),(22,100),(z,z+100))
    for name,z in (("right",-500),("middle",-50),("left",400)):
        box(k,f"skid-{name}","pallet","K",WOOD,(0,1200),(0,22),(z,z+100))
    for i,row in enumerate((((1200,143,462,5,5),(1040,143,450,1,1)),((380,143,470,5,5),(560,143,478,1,1)),((1200,143,284,5,5),(1090,143,296,1,1)),((0,143,292,4,4),(60,143,300,1,1))),1):
        path(k,f"crack-{i}","pallet","K",WOOD,row,[-.9,*near(k,"pallet",rows_of(row))[1:]],role="texture")
    for i,x in enumerate((250,600,950),1):
        yoke(k,f"yoke-low-{i}","L",(x,x+60),144,244,None,299,106,10)
        yoke(k,f"yoke-top-{i}","L",(x,x+60),354,494,299,559,106,10)
        for j,z in enumerate((-270,-40),1):
            push(k,f"rod-{i}-{j}","frames","K",ROD,"v",circle(x+30,z,6,8),200,512,role="detail")
    streaks={"pipe-1":(((76,560),203,221),((590,730),208,216),((330,834),34,47),((150,300),38,43)),
    "pipe-2":(((76,430),203,221),((460,820),207,217),((90,600),34,47),((640,790),38,43)),
    "pipe-3":(((76,300),208,216),((330,834),203,221),((120,640),34,47)),
    "pipe-4":(((76,700),203,221),((300,834),34,47)),
    "pipe-5":(((200,834),203,221),((80,520),20,34),((560,760),24,30))}
    for bone in PIPES:
        element(k,bone,(0,940),3,30,9,36,((455,475),(24,8,10)))
        ring(k,f"{bone}-tint-foot",bone,"L",TINT,(1,60),106,36)
        ring(k,f"{bone}-tint-far",bone,"L",TINT,(835,890),106,36)
        ring(k,f"{bone}-tint-near",bone,"D",TINT,(890,926),106.4,36)
        ring(k,f"{bone}-band",bone,"K",BAND,(925,955),113,36,role="detail",under=940)
        box(k,f"{bone}-clasp",bone,"K",BAND,(920,960),(112,123),(-12,12),"detail")
        patch(k,f"{bone}-seam",bone,"K",STEEL,(66,560),105,1.4,87.6,92.4)
        patch(k,f"{bone}-seam-fine",bone,"K",STEEL,(560,828),105,1.4,88.6,91.4)
        for i,(span,a,b) in enumerate(streaks[bone],1):
            patch(k,f"{bone}-streak-{i}",bone,"K",STEEL,span,105,1.6,a,b)
    for bone in ("pipe-1","pipe-3"):
        patch(k,f"{bone}-label",bone,"D",GHOST,(360,500),105,1.2,168,200)
        patch(k,f"{bone}-label-torn",bone,"D",GHOST,(360,466),105,1.2,160,168)
    element(k,"tee",(0,500),3,30,9,36,((40,60),(24,8,10)))
    ring(k,"tee-tint-foot","tee","L",TINT,(1,60),106,36)
    ring(k,"tee-tint-far","tee","L",TINT,(395,450),106,36)
    ring(k,"tee-tint-near","tee","D",TINT,(450,486),106.4,36)
    ring(k,"tee-band","tee","K",BAND,(485,515),113,36,role="detail",under=500)
    box(k,"tee-clasp","tee","K",BAND,(480,520),(112,123),(-12,12),"detail")
    patch(k,"tee-streak-low","tee","K",STEEL,(70,390),105,1.6,203,221)
    patch(k,"tee-streak-left","tee","K",STEEL,(66,180),105,1.6,-22,-6)
    patch(k,"tee-streak-left-2","tee","K",STEEL,(300,390),105,1.6,-20,-8)
    cheeks(k,10)
    tube(k,"tee-branch","tee","W",STEEL,(76,255),105,75,36,"v",250)
    tube(k,"tee-branch-liner","tee","K",SOOT,(76,295),75,66,36,"v",250,"detail",side=-.7)
    eye(k,"tee-branch-eye","tee",(200,206),68,None,28,"v",250)
    saddle(k,4)
    ring(k,"tee-branch-tint-far","tee","L",TINT,(130,196),106,36,"v",250)
    ring(k,"tee-branch-tint-near","tee","D",TINT,(196,241),106.4,36,"v",250)
    ring(k,"tee-branch-band","tee","K",BAND,(240,270),113,36,"v",250,"detail",255)
    box(k,"tee-branch-clasp","tee","K",BAND,(362,373),(235,275),(-12,12),"detail")
    patch(k,"tee-branch-streak","tee","K",STEEL,(84,240),105,2.2,108,126,"v",250)
    patch(k,"tee-branch-streak-left","tee","K",STEEL,(96,240),105,2.2,36,50,"v",250)
    tube(k,"bend-leg","bend","W",STEEL,(0,82),105,75,32,side=-.2404)
    tube(k,"bend-leg-liner","bend","K",SOOT,(2,80),75,66,32,role="detail")
    eye(k,"bend-leg-eye","bend",(70,80),68,None,28)
    ring(k,"bend-tint","bend","L",TINT,(1,60),106,32,side=-.2403)
    swept(k,"bend-knee","W",STEEL,0,0,((0,105,105),(9,105,105),(18,105,105),(27,105,105),(36,105,105),(45,105,105)))
    swept(k,"bend-streak-left","K",STEEL,60,88,((1,2,2),(12,9,9),(26,10,10),(40,8,8),(47,2,2)),"texture")
    swept(k,"bend-streak-right","K",STEEL,60,-88,((1,2,2),(12,9,9),(26,10,10),(40,8,8),(47,2,2)),"texture")
    tube(k,"bend-out-shell","bend-out","W",STEEL,(0,80),105,75,32,side=-.2405)
    lining(k,"bend-out-lining","bend-out",(2,82),76,66,32)
    tube(k,"bend-out-spigot","bend-out","K",SOOT,(80,140),75,66,32,role="detail",side=-.2406)
    patch(k,"bend-out-glint","bend-out","W",SOOT,(92,140),75,1.6,246,260)
    eye(k,"bend-out-eye","bend-out",(40,50),68,None,28)
    ring(k,"bend-out-tint","bend-out","L",TINT,(22,79),106,32,side=-.2402)
    element(k,"cap",(0,160),4,30,9,32,((100,110),None),name="cap-collar")
    ring(k,"cap-tint-foot","cap","L",TINT,(1,60),106,32)
    ring(k,"cap-tint-top","cap","D",TINT,(118,158),106,32)
    cone(k,"cap-cone","cap","W",STEEL,((160,105),(200,80)),((200,70),(160,95)))
    for i,a in enumerate((90,210,330),1):
        patch(k,f"cap-strap-{i}","cap","K",BAND,(185,300),85,5,a-9,a+9)
    cone(k,"cap-hood","cap","W",STEEL,((275,150),(340,0)),((331,0),(275,130)))
    cone(k,"cap-hood-lining","cap","K",SOOT,((273.5,144),(334,0)),((324,0),(273.5,118)),"texture",(-.01,-.01,-.01))
    cone(k,"cap-hood-tint","cap","L",TINT,((288,121.5),(329,27)),((327,26),(286,120)),"texture",(.029,.029,.0115))
    wedge(k,"cap-wedge-front",312,(276.5,141,4,40),(336,6,3,2))
    wedge(k,"cap-wedge-slim",262,(277,146,4,11),(332,20,2,1))
    wedge(k,"cap-wedge-back",140,(277,145,4,18),(330,24,2,1))
    box(k,"console-plate","console","W",STEEL,(-155,130),(-10,0),(-130,130))
    for name,w,ink in (("right",(-130,-120),"W"),("left",(120,130),"L")):
        push(k,f"console-arm-{name}","console",ink,STEEL,"w",[(-155,-9),(130,-9),(130,-30),(-125,-300),(-155,-300)],*w)
    tube(k,"console-stub","console","W",STEEL,(0,60),105,75,32,"v")
    tube(k,"console-stub-liner","console","K",SOOT,(1,58),75,66,32,"v",0,"texture")
    eye(k,"console-stub-floor","console",(1,9),70,None,28,"v")
    tube(k,"console-band","console","K",BAND,(45,75),113,102,32,"v",0,"detail")
    push(k,"console-drain","console","K",STEEL,"v",circle(0,0,14,10),-50,-8,role="detail")
    for bone in ("clamp-1","clamp-2"):
        tube(k,f"{bone}-ring",bone,"K",BAND,(0,38),113,103,32,"v",true=True)
        box(k,f"{bone}-plate",bone,"K",BAND,(-155,-145),(0,38),(-100,100))
        for name,w in (("right",(-65,-55)),("left",(55,65))):
            box(k,f"{bone}-bar-{name}",bone,"K",BAND,(-145,-90),(0,38),w)
def hundred(k):
    for i,z in enumerate((-500,-350,-200,-50,100,250,400),1):
        box(k,f"deck-{i}","pallet","W",WOOD,(0,1200),(100,144),(z,z+100))
    for i,x in enumerate((0,527.5,1055),1):
        box(k,f"cross-{i}","pallet","K",WOOD,(x,x+145),(78,101),(-499,499))
        for name,z in (("right",-500),("middle",-50),("left",400)):
            box(k,f"block-{name}-{i}","pallet","L",WOOD,(x,x+145),(22,78),(z,z+100))
    for name,z in (("right",-500),("middle",-50),("left",400)):
        box(k,f"skid-{name}","pallet","K",WOOD,(0,1200),(0,22),(z,z+100))
    for i,x in enumerate((250,600,950),1):
        yoke(k,f"yoke-low-{i}","L",(x,x+60),144,244,None,299,107,7)
        yoke(k,f"yoke-top-{i}","L",(x,x+60),354,494,299,559,107,7)
        for j,z in enumerate((-270,-40),1):
            push(k,f"rod-{i}-{j}","frames","K",ROD,"v",circle(x+30,z,8,8),200,512,role="detail")
    streaks={"pipe-1":(((40,640),200,223),((300,820),32,50)),"pipe-2":(((40,820),200,223),((60,560),32,50)),"pipe-3":(((250,820),200,223),),"pipe-4":(((60,700),200,223),),"pipe-5":(((60,600),18,36),)}
    for bone in PIPES:
        element(k,bone,(0,940),4,38,12,28,((450,480),(24,8,10)))
        ring(k,f"{bone}-tint",bone,"L",TINT,(832,924),107,28)
        ring(k,f"{bone}-band",bone,"K",BAND,(922,956),114,28,role="detail",under=940)
        for i,(span,a,b) in enumerate(streaks[bone],1):
            patch(k,f"{bone}-streak-{i}",bone,"K",STEEL,span,105,3.4,a,b)
    for bone in ("pipe-1","pipe-3"):
        patch(k,f"{bone}-label",bone,"D",GHOST,(360,505),105,3,158,197)
    element(k,"tee",(0,500),4,38,12,28,((30,60),(24,8,10)))
    ring(k,"tee-tint","tee","L",TINT,(392,484),107,28)
    ring(k,"tee-band","tee","K",BAND,(482,516),114,28,role="detail",under=500)
    patch(k,"tee-streak","tee","K",STEEL,(20,150),105,3.4,-24,-4)
    cheeks(k,8)
    tube(k,"tee-branch","tee","W",STEEL,(76,255),105,67,28,"v",250)
    tube(k,"tee-branch-liner","tee","K",SOOT,(76,295),75,58,28,"v",250,"detail",side=-.7)
    eye(k,"tee-branch-eye","tee",(190,200),62,None,24,"v",250)
    saddle(k,7)
    ring(k,"tee-branch-tint","tee","L",TINT,(152,241),107,28,"v",250)
    ring(k,"tee-branch-band","tee","K",BAND,(239,273),114,28,"v",250,"detail",255)
    patch(k,"tee-branch-streak","tee","K",STEEL,(90,240),105,4.4,102,126,"v",250)
    tube(k,"bend-leg","bend","W",STEEL,(0,82),105,67,24,side=-.2404)
    eye(k,"bend-leg-eye","bend",(40,80),68,None,22)
    swept(k,"bend-knee","W",STEEL,0,0,((0,105,105),(11.25,105,105),(22.5,105,105),(33.75,105,105),(45,105,105)))
    swept(k,"bend-streak-left","K",STEEL,60,88,((2,3,3),(15,13,13),(31,13,13),(46,3,3)),"texture")
    swept(k,"bend-streak-right","K",STEEL,60,-88,((2,3,3),(15,13,13),(31,13,13),(46,3,3)),"texture")
    tube(k,"bend-out-shell","bend-out","W",STEEL,(0,80),105,67,24,side=-.2405)
    lining(k,"bend-out-lining","bend-out",(2,82),68,58,24)
    tube(k,"bend-out-spigot","bend-out","K",SOOT,(80,140),75,58,24,role="detail",side=-.2406)
    patch(k,"bend-out-glint","bend-out","W",SOOT,(94,140),75,3,240,260)
    eye(k,"bend-out-eye","bend-out",(40,55),62,None,22)
    element(k,"cap",(0,160),4,38,12,24,((90,105),None),name="cap-collar")
    ring(k,"cap-tint","cap","L",TINT,(80,158),107,24)
    cone(k,"cap-cone","cap","W",STEEL,((160,105),(200,80)),((200,62),(160,87)))
    for i,a in enumerate((90,210,330),1):
        patch(k,f"cap-strap-{i}","cap","K",BAND,(185,297),84,10,a-10,a+10)
    cone(k,"cap-hood","cap","W",STEEL,((275,150),(340,0)),((326,0),(275,122)))
    cone(k,"cap-hood-lining","cap","K",SOOT,((272.5,142),(330,0)),((318,0),(272.5,112)),"texture",(-.01,-.01,-.01))
    wedge(k,"cap-wedge-front",312,(276,139,6,46),(334,10,4,3))
    wedge(k,"cap-wedge-back",140,(276,144,5,24),(330,24,3,3))
    box(k,"console-plate","console","W",STEEL,(-155,130),(-18,0),(-130,130))
    for name,w in (("right",(-130,-112)),("left",(112,130))):
        push(k,f"console-arm-{name}","console","W",STEEL,"w",[(-155,-17),(130,-17),(130,-32),(-122,-300),(-155,-300)],*w)
    tube(k,"console-stub","console","W",STEEL,(0,60),105,67,24,"v")
    eye(k,"console-stub-floor","console",(2,20),68,None,22,"v")
    tube(k,"console-band","console","K",BAND,(43,77),114,102,24,"v",0,"detail")
    for bone in ("clamp-1","clamp-2"):
        tube(k,f"{bone}-ring",bone,"K",BAND,(0,37),117,103,24,"v",true=True)
        box(k,f"{bone}-plate",bone,"K",BAND,(-155,-137),(0,37),(-100,100))
        for name,w in (("right",(-69,-51)),("left",(51,69))):
            box(k,f"{bone}-bar-{name}",bone,"K",BAND,(-138,-90),(0,37),w)
def twohundred(k):
    for name,z in (("right",(-500,-255)),("middle",(-205,195)),("left",(245,500))):
        box(k,f"deck-{name}","pallet","W",WOOD,(0,1200),(72,144),z)
    for name,z in (("right",-500),("middle",-50),("left",400)):
        box(k,f"runner-{name}","pallet","K",WOOD,(0,1200),(0,73),(z,z+100))
    for i,x in enumerate((250,600,950),1):
        yoke(k,f"yoke-low-{i}","K",(x,x+60),144,244,None,299,109,5)
        yoke(k,f"yoke-top-{i}","K",(x,x+60),354,494,299,559,109,5)
        for j,z in enumerate((-280,-50),1):
            box(k,f"rod-{i}-{j}","frames","K",ROD,(x+15,x+45),(200,512),(z,z+20),role="detail")
    streaks={"pipe-1":((90,790),196,224),"pipe-2":((120,820),28,54),"pipe-3":((330,830),196,224),"pipe-4":None,"pipe-5":((120,640),12,38)}
    for bone in PIPES:
        element(k,bone,(0,940),8,45,14,22,((430,490),(23,6,8)))
        ring(k,f"{bone}-band",bone,"K",BAND,(916,958),116,22,role="detail",under=940)
        if streaks[bone]:
            span,a,b=streaks[bone]
            patch(k,f"{bone}-streak",bone,"K",STEEL,span,105,7,a,b)
    element(k,"tee",(0,500),8,45,14,22,((10,60),(23,6,8)))
    ring(k,"tee-band","tee","K",BAND,(476,518),116,22,role="detail",under=500)
    cheeks(k,6)
    tube(k,"tee-branch","tee","W",STEEL,(76,255),105,60,22,"v",250)
    tube(k,"tee-branch-liner","tee","K",SOOT,(80,295),75,48,22,"v",250,"detail",side=-.7)
    eye(k,"tee-branch-eye","tee",(180,200),56,None,18,"v",250)
    ring(k,"tee-branch-band","tee","K",BAND,(234,276),116,22,"v",250,"detail",255)
    tube(k,"bend-leg","bend","W",STEEL,(0,82),105,60,18,side=-.2404)
    eye(k,"bend-leg-eye","bend",(30,80),61,None,18)
    swept(k,"bend-knee","W",STEEL,0,0,((0,105,105),(15,105,105),(30,105,105),(45,105,105)))
    swept(k,"bend-streak","K",STEEL,58,88,((3,6,6),(23,21,21),(44,6,6)),"texture")
    tube(k,"bend-out-shell","bend-out","W",STEEL,(0,80),105,60,18,side=-.2405)
    lining(k,"bend-out-lining","bend-out",(2,82),61,48,18)
    tube(k,"bend-out-spigot","bend-out","K",SOOT,(80,140),75,48,18,role="detail",side=-.2406)
    eye(k,"bend-out-eye","bend-out",(40,60),52,None,16)
    tube(k,"cap-spigot","cap","K",SOOT,(-60,2),75,0,18,role="detail")
    tube(k,"cap-collar","cap","W",STEEL,(0,165),105,0,20)
    tube(k,"cap-neck","cap","K",SOOT,(163,262),82,0,18)
    cone(k,"cap-hood","cap","W",STEEL,((255,150),(275,150),(340,0)),((255,0),))
    wedge(k,"cap-wedge",312,(278,136,10,52),(332,14,7,6))
    box(k,"console-plate","console","W",STEEL,(-155,130),(-40,0),(-130,130))
    for name,w in (("right",(-130,-90)),("left",(90,130))):
        push(k,f"console-arm-{name}","console","W",STEEL,"w",[(-155,-39),(130,-39),(130,-52),(-110,-300),(-155,-300)],*w)
    tube(k,"console-stub","console","W",STEEL,(0,60),105,60,18,"v")
    eye(k,"console-stub-floor","console",(2,24),61,None,18,"v")
    tube(k,"console-band","console","K",BAND,(38,80),116,102,18,"v",0,"detail")
    for bone in ("clamp-1","clamp-2"):
        tube(k,f"{bone}-ring",bone,"K",BAND,(0,37),128,103,18,"v",true=True)
        box(k,f"{bone}-plate",bone,"K",BAND,(-155,-112),(0,37),(-100,100))
def fivehundred(k):
    box(k,"pallet-deck","pallet","W",WOOD,(0,1200),(68,144),(-500,500))
    box(k,"pallet-skids","pallet","K",WOOD,(0,1200),(0,69),(-500,500))
    for i,x in enumerate((240,590,940),1):
        box(k,f"yoke-low-{i}","frames","K",WOOD,(x,x+80),(140,244),(-500,200))
        box(k,f"yoke-top-{i}","frames","K",WOOD,(x,x+80),(354,494),(-500,200))
        for j,z in enumerate((-295,-65),1):
            box(k,f"rod-{i}-{j}","frames","K",ROD,(x+10,x+70),(240,358),(z,z+50),role="detail")
    for bone,length in (*((p,940) for p in PIPES),("tee",500)):
        tube(k,f"{bone}-shell",bone,"W",STEEL,(15,length-60),105,0,16)
        tube(k,f"{bone}-spigot",bone,"K",SOOT,(-60,16),80,0,14)
        tube(k,f"{bone}-band",bone,"K",BAND,(length-60,length+16),118,0,16)
        tube(k,f"{bone}-day",bone,"W",SOOT,(length,length+24),58,0,14,role="texture")
    tube(k,"tee-branch","tee","W",STEEL,(20,225),105,0,16,"v",250)
    tube(k,"tee-branch-mouth","tee","K",BAND,(222,297),116,0,16,"v",250)
    tube(k,"bend-leg","bend","W",STEEL,(0,185),105,0,16)
    tube(k,"bend-out-shell","bend-out","W",STEEL,(-70,136),104,0,16)
    tube(k,"cap-collar","cap","W",STEEL,(-60,172),105,0,16)
    tube(k,"cap-neck","cap","K",SOOT,(171,256),84,0,14)
    cone(k,"cap-hood","cap","W",STEEL,((250,150),(280,150),(340,0)),((250,0),))
    push(k,"console-plate","console","W",STEEL,"w",[(-155,0),(130,0),(130,-75),(-80,-300),(-155,-300)],-130,130)
    tube(k,"console-stub","console","K",BAND,(0,75),113,0,14,"v")
    for bone in ("clamp-1","clamp-2"):
        box(k,f"{bone}-plate",bone,"K",BAND,(-175,-82),(0,75),(-100,100))
def figure(k,s):
    {"50":fifty,"100":hundred,"200":twohundred,"500":fivehundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
