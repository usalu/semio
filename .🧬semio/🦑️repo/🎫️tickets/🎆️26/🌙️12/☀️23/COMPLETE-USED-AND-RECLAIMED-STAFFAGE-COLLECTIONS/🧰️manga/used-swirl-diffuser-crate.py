"""🌀 Two white ceiling faces with a black swirl sun each glare through the black mesh of a crate; on top two white plenum lids with a round black mouth, one dragging a torn ribbon of dark flexible duct over the edge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-swirl-diffuser-crate"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["galvanised-steel","powder-coated-steel","black-polystyrene","softwood","aluminium-flex"]
ZINC,COAT,BLADE,WOOD,FLEX=range(5)
NOTES=text("Two white ceiling faces with a black swirl sun each glare through the black mesh of a crate; on top two white plenum lids with a round black mouth, one dragging a torn ribbon of dark flexible duct over the edge.","Zwei weiße Deckenplatten mit je einer schwarzen Drallsonne leuchten durch das schwarze Gitter einer Box; obenauf zwei weiße Kastendeckel mit rundem schwarzem Mund, einer zieht ein zerrissenes Band aus dunklem Flexschlauch über den Rand.")
DECISIONS=bilingual_decisions([
["White posts and rim on a black base frame with black feet and rust patches; black flap frame and rail; mesh of black wires; white faces with 24 swept black blades, one missing, dust behind the tips; toned plenum boxes in four rows with white spigots; white lids with a hollow spigot, black lugs, torn dark duct end with ribs; blank sign plate with a label ghost.","Weiße Pfosten und weißer Rand auf schwarzem Grundrahmen mit schwarzen Füßen und Rostflecken; schwarzer Klappenrahmen und Riegel; Gitter aus schwarzen Drähten; weiße Platten mit 24 geschwungenen schwarzen Lamellen, eine fehlt, Staub hinter den Spitzen; getönte Anschlusskästen in vier Reihen mit weißen Stutzen; weiße Deckel mit hohlem Stutzen, schwarze Laschen, zerrissenes dunkles Schlauchende mit Rippen; leeres Schild mit Etikettenschatten."],
["All-black frame; mesh of few wires; suns of twelve blades, one missing; one dust patch per face; toned boxes, white lids with a hollow spigot, the torn duct end with two ribs, sign plate.","Ganz schwarzer Rahmen; Gitter aus wenigen Drähten; Sonnen aus zwölf Lamellen, eine fehlt; je Platte ein Staubfleck; getönte Kästen, weiße Deckel mit hohlem Stutzen, das zerrissene Schlauchende mit zwei Rippen, Schild."],
["Black frame, a few wires round and between the suns; each sun one black ring, the left one notched where the blade is missing; white blocks with black spigot gaps; white lids with a black hollow spigot; the duct end is the one dark tone.","Schwarzer Rahmen, wenige Drähte um und zwischen den Sonnen; jede Sonne ein schwarzer Ring, der linke gekerbt, wo die Lamelle fehlt; weiße Blöcke mit schwarzen Stutzenfugen; weiße Deckel mit schwarzem hohlem Stutzen; das Schlauchende ist der eine dunkle Ton."],
["A sign: white block with two black rings on black skids, black rim round two white slabs with a black dot each.","Ein Zeichen: weißer Block mit zwei schwarzen Ringen auf schwarzen Kufen, schwarzer Rand um zwei weiße Platten mit je einem schwarzen Punkt."]],
["True crate, faces, plenum boxes, spigots and stacking; blades widen outwards and sweep by nine degrees; the mesh is opened from 50 mm to 100, about 140 and about 500 mm with wires of 6, 10 and 20 mm; hanger rods keep their 8 mm.","Wahre Box, Platten, Kästen, Stutzen und Stapelung; Lamellen werden nach außen breiter und sind um neun Grad geschwungen; das Gitter ist von 50 mm auf 100, etwa 140 und etwa 500 mm geöffnet, mit Drähten von 6, 10 und 20 mm; Abhängestäbe behalten ihre 8 mm."],
["Blades and lugs of the hidden middle rows, crossbars in the spigots, hollow post sections, board joints, latches and rivets; at 1:500 the mesh and the duct remnant.","Lamellen und Laschen der verdeckten mittleren Reihen, Traversen in den Stutzen, hohle Pfostenquerschnitte, Brettfugen, Verschlüsse und Nieten; bei 1:500 Gitter und Schlauchrest."])
VOLUME_DECISIONS=DECISIONS
ROWS=((1,-366.5,1),(3,-.5,-1),(5,.5,1),(7,366.5,-1))
YC=467.5
def ccw(ring):
    return ring if sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(ring,ring[1:]+ring[:1]))>0 else ring[::-1]
def disc(a,b,r,n=32):
    """⭕ A round outline about `(a, b)`."""
    return [(a+r*math.cos(math.tau*i/n),b+r*math.sin(math.tau*i/n)) for i in range(n)]
def rect(a,b):
    return [(a[0],b[0]),(a[1],b[0]),(a[1],b[1]),(a[0],b[1])]
def figure2d(k,view,id,bone,ink,rings,role,z):
    """✒️ One filled shape of several outlines in one view; the outlines after a leading `None` are holes."""
    if not k.a:
        return
    to,parts,hole=k.a.local(bone,view),[],False
    for ring in rings:
        if ring is None:
            hole=True
            continue
        ring=ccw(ring)[::-1] if hole else ccw(ring)
        parts.append("M "+" L ".join("{:.4f} {:.4f}".format(*to(a/1000,b/1000)) for a,b in ring)+" Z")
    if any(s["id"]==id for s in k.a.views[view]):
        raise SystemExit(f"duplicate {id} in {view}")
    k.a.views[view].append({"kind":"path","id":id,"bone":bone,"role":role,"z":round(z/1000,5),"filled":True,"tone":INKS[SWATCH[ink]],"swatch":SWATCH[ink],"d":" ".join(parts)})
def push(k,id,bone,ink,slot,plane,ring,span,hole=None,role="body",repeat=None):
    """🔪️ One outline pushed through in the frame of a bone that rests upright."""
    if not k.m:
        return
    o=[1000*v for v in k.W(bone,(0,0,0))]
    axes={"side":(0,1,2),"front":(1,2,0),"top":(2,0,1)}[plane]
    turn=lambda points:[[(p[0]-o[axes[0]])/1000,(p[1]-o[axes[1]])/1000] for p in points]
    fields={"profile":turn(ccw(ring)),"plane":{"side":"xy","front":"yz","top":"zx"}[plane],"from":(span[0]-o[axes[2]])/1000,"to":(span[1]-o[axes[2]])/1000}
    if hole:
        fields["holes"]=[turn(ccw(h)[::-1]) for h in hole]
    if repeat:
        fields["repeat"]=repeat
    k.m.put(id,bone,SWATCH[ink],"extrude",fields,centre=k.W(bone,(0,0,0)),role=role,material=M[slot])
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱️ One sharp box from its three spans, with its rectangle in the named views."""
    k.box(id,bone,SWATCH[ink],tuple(sum(v)/2000 for v in (x,y,z)),tuple((v[1]-v[0])/1000 for v in (x,y,z)),material=M[slot],role=role)
    for key,view,a,b,depth in (("e","elevation",x,y,-z[0]),("f","front",z,y,x[1]),("p","plan",x,z,y[1])):
        if key in views:
            figure2d(k,view,id,bone,ink,[rect(a,b)],role,depth)
def sheet(k,id,bone,ink,slot,plane,ring,span,hole=None,role="body",views="efp",lift=0):
    """🪟️ An outline with holes pushed through, its true face in one view and its edges in the other two; `ring` is `(x, y)`, `(z, y)` or `(x, z)`."""
    flip=plane!="side"
    turn=lambda points:[(b,a) for a,b in points] if flip else points
    push(k,id,bone,ink,slot,plane,turn(ring),span,[turn(h) for h in hole] if hole else None,role)
    a,b=[[p[i] for p in ring] for i in (0,1)]
    a,b,rings=(min(a),max(a)),(min(b),max(b)),[ring]+([None,*hole] if hole else [])
    faces={"side":(("e","elevation",rings,-span[0]+lift),("f","front",[rect(span,b)],a[1]),("p","plan",[rect(a,span)],b[1])),
           "front":(("f","front",rings,span[1]+lift),("e","elevation",[rect(span,b)],-a[0]),("p","plan",[rect(span,a)],b[1])),
           "top":(("p","plan",rings,span[1]+lift),("e","elevation",[rect(a,span)],-b[0]),("f","front",[rect(b,span)],a[1]))}[plane]
    for key,view,shapes,depth in faces:
        if key in views:
            figure2d(k,view,id,bone,ink,shapes,role,depth)
def pen(k,id,bone,ink,slot,a,b,views="efp",role="texture"):
    """🖌️ One tapered stroke between two points `(x, y, z, radius)`."""
    depth=(max(a[3]-a[2],b[3]-b[2]),max(a[0]+a[3],b[0]+b[3]),max(a[1]+a[3],b[1]+b[3]))
    p,q=[tuple(v/1000 for v in e[:3]) for e in (a,b)]
    k.cone(id,bone,SWATCH[ink],p,q,a[3]/1000,b[3]/1000,z=tuple(d/1000 if v in views else None for v,d in zip("efp",depth)),material=M[slot],role=role)
def tube(k,id,bone,ink,slot,x,y,z,r,inner,role="body",mouth=None):
    """🥫️ An open round pipe standing; `mouth` is the ink seen in it from above."""
    if k.m:
        a,b=[(v-y[0])/1000 for v in y]
        k.m.rev(id,bone,SWATCH[ink],(x/1000,y[0]/1000,z/1000),(0,1,0),[(a,inner/1000),(b,inner/1000),(b,r/1000),(a,r/1000),(a,inner/1000)],material=M[slot],role=role)
    figure2d(k,"elevation",id,bone,ink,[rect((x-r,x+r),y)],role,r-z)
    figure2d(k,"front",id,bone,ink,[rect((z-r,z+r),y)],role,x+r)
    figure2d(k,"plan",id,bone,ink,[disc(x,z,r),None,disc(x,z,inner)],role,y[1])
def wires(k,id,ink,axis,first,step,count,d,span,wall,at):
    """🧵️ Equal wires in one wall: `wall` is `side` or `end`, `at` its place across, `axis` the way the wires run; drawn in the one view that faces the wall."""
    half=d/2
    lows=[first+step*i for i in range(count)]
    if k.m:
        size={"y":(d,span[1]-span[0],d),"h":(span[1]-span[0],d,d) if wall=="side" else (d,d,span[1]-span[0])}[axis]
        middle=sum(span)/2
        centre={("y","side"):(first,middle,at),("y","end"):(at,middle,first),("h","side"):(middle,first,at),("h","end"):(at,first,middle)}[axis,wall]
        move={("y","side"):[step/1000,0,0],("y","end"):[0,0,step/1000]}.get((axis,wall),[0,step/1000,0])
        k.m.put(id,"mesh",SWATCH[ink],"box",{"size":[v/1000 for v in size],**({"repeat":{"count":count,"translation":move}} if count>1 else {})},[v/1000 for v in centre],material=M[ZINC],role="texture")
    if (wall=="side" and at<0) or (wall=="end" and at>0):
        figure2d(k,"elevation" if wall=="side" else "front",id,"mesh",ink,[rect((v-half,v+half),span) if axis=="y" else rect(span,(v-half,v+half)) for v in lows],"texture",abs(at)+half)
def cage(k,d,xs,ys,zs,inner):
    """🕸️ The mesh of the four walls: first wire, step and count along, up and across."""
    for name,at in (("near",-406.5),("far",406.5)):
        wires(k,f"mesh-{name}-upright","K","y",*xs,d,(150,930),"side",at)
        for part,(first,step,count) in zip(("low","high"),ys):
            wires(k,f"mesh-{name}-level-{part}","K","h",first,step,count,d,(-inner,inner),"side",at)
    for name,at in (("rear",-606.5),("front",606.5)):
        wires(k,f"mesh-{name}-upright","K","y",*zs,d,(150,930),"end",at)
        for part,(first,step,count) in zip(("low","high"),ys):
            wires(k,f"mesh-{name}-level-{part}","K","h",first,step,count,d,(-377,377),"end",at)
def blade(turn,half,sweep):
    """🌪️ One swept blade about the centre of a face, wide at its tip."""
    (r0,h0),(r1,h1)=half
    at=lambda r,h,a:(r*math.cos(a)-h*math.sin(a),r*math.sin(a)+h*math.cos(a))
    a,b=math.radians(turn),math.radians(turn+sweep)
    return [at(r0,-h0,a),at(r1,-h1,b),at(r1,h1,b),at(r0,h0,a)]
def sun(k,id,bone,x,z,start,count,half,gap=None):
    """☀️ The blades of a standing face at `z` (seen from the right when `z` is the near one); `gap` is the missing blade."""
    pitch=360/count
    runs=((0,count),) if gap is None else ((0,gap),(gap+1,count))
    near=z[0]<0
    for n,(a,b) in enumerate(runs):
        name=f"{id}-blades-{n+1}"
        push(k,name,bone,"K",BLADE,"side",[(x+p,YC+q) for p,q in blade(start+pitch*a,half,9)],z,role="texture",repeat={"count":b-a,"rotationAxis":[0,0,1],"rotationRad":math.radians(pitch),"origin":[v-o for v,o in zip((x/1000,YC/1000,0),k.W(bone,(0,0,0)))]})
        if near:
            figure2d(k,"elevation",name,bone,"K",[[(x+p,YC+q) for p,q in blade(start+pitch*i,half,9)] for i in range(a,b)],"texture",-z[0])
def underside(k,start,count,half,proud):
    """🌞️ The sun on the face of the top diffuser: it looks down in every pose, so only the body has it."""
    push(k,"d1-blades","diffuser-1","K",BLADE,"top",[(b,300+a) for a,b in blade(start,half,9)],(766-proud,766),role="texture",repeat={"count":count,"rotationAxis":[0,1,0],"rotationRad":math.tau/count,"origin":[v-o for v,o in zip((.3,0,0),k.W("diffuser-1",(0,0,0)))]})
def feet(k):
    for end,x in (("rear",((-620,-460),(-480,-600))),("front",((460,620),(600,480)))):
        for side,z in (("right",(-417.5,-317.5)),("left",(317.5,417.5))):
            sheet(k,f"foot-{end}-{side}","crate","K",ZINC,"side",[(x[0][0],100),(x[0][1],100),(max(x[1]),0),(min(x[1]),0)],z)
def frame(k,ink,plan):
    """🏗️ Base, four posts and the rim between them; `plan` is the width of the rim."""
    slab(k,"base-frame","crate","K",ZINC,(-620,620),(100,150),(-417.5,417.5))
    for end,x in (("rear",(-620,-580)),("front",(580,620))):
        for side,z in (("right",(-417.5,-377.5)),("left",(377.5,417.5))):
            slab(k,f"post-{end}-{side}","crate",ink,ZINC,x,(150,970),z)
    slab(k,"rim-right","crate",ink,ZINC,(-580,580),(930,970),(-417.5,-417.5+plan))
    slab(k,"rim-left","crate",ink,ZINC,(-580,580),(930,970),(417.5-plan,417.5))
    slab(k,"rim-rear","crate",ink,ZINC,(-620,-620+plan),(930,970),(-377.5,377.5))
    slab(k,"rim-front","crate",ink,ZINC,(620-plan,620),(930,970),(-377.5,377.5))
def grid(k,flange,web,top=804):
    """🔳️ The piece of ceiling grid with two fields: flange sheet and five standing webs."""
    outer,b=rect((-611.5,611.5),(-312,312)),"ceiling-grid"
    half=flange/2
    fields=[rect((-611.5+flange,-half),(-312+flange,312-flange)),rect((half,611.5-flange),(-312+flange,312-flange))]
    sheet(k,"grid-flange",b,"K",COAT,"top",outer,(764.5,767),fields,role="detail")
    for name,z in (("right",(-297.5-web,-297.5)),("left",(297.5,297.5+web))):
        slab(k,f"grid-runner-{name}",b,"K",COAT,(-599.5,599.5),(766,top),z,role="detail")
    for name,x in (("rear",(-597.5-web,-597.5)),("middle",(-web/2,web/2)),("front",(597.5,597.5+web))):
        slab(k,f"grid-cross-{name}",b,"K",COAT,x,(766,top),(-297.5,297.5),role="detail")
def rods(k,r,y,rear,front,tip=(540,70,530,60)):
    """🪝️ Four hanger rods, folded down along the lugs."""
    for side,s in (("right",-1),("left",1)):
        pen(k,f"hanger-rear-{side}","hangers-rear","K",ZINC,(tip[1],y,s*rear,r),(tip[2],y,s*rear,r),role="detail")
        pen(k,f"hanger-front-{side}","hangers-front","K",ZINC,(tip[0]-10,y,s*front,r),(tip[3]+10,y,s*front,r),role="detail")
def mouth(k,id,bone,x,top,r,floor=None):
    """🕳️ The black inside of a spigot down to the back of the face, with the lit part of its floor."""
    if k.m:
        k.m.rev(id+"-inside",bone,"black",(x/1000,.774,0),(0,1,0),[(0,0),(.004,0),(.004,(r-6)/1000),((top-776)/1000,(r-6)/1000),((top-776)/1000,r/1000),(0,r/1000),(0,0)],material=M[ZINC],role="texture")
    figure2d(k,"plan",id+"-inside",bone,"K",[disc(x,0,r)],"texture",top+.5)
    if floor:
        push(k,id+"-floor",bone,"L",ZINC,"top",[(b,a) for a,b in disc(x+floor[0],-floor[0],floor[1])],(778,780),role="texture")
        figure2d(k,"plan",id+"-floor",bone,"L",[disc(x+floor[0],-floor[0],floor[1])],"texture",top+1)
def tail(k,ink,ribs,fringe):
    """🪢️ The torn end of the flexible duct: a flat ribbon over the lid and its ragged flap in front of the box."""
    slab(k,"u9-duct-ribbon","stack",ink,FLEX,(-420,-180),(904,928),(-342,-96))
    sheet(k,"u9-duct-flap","stack",ink,FLEX,"side",[(-420,904),(-180,904),*fringe],(-342,-318))
    for n,z in enumerate(ribs[0]):
        pen(k,f"u9-duct-rib-{n+1}","stack","K",FLEX,(-414,929,z,ribs[2]),(-186,929,z,ribs[2]),views="p")
    for n,y in enumerate(ribs[1]):
        pen(k,f"u9-duct-crease-{n+1}","stack","K",FLEX,(-414,y,-343,ribs[2]),(-186,y,-343,ribs[2]),views="e")
def standing(k,box,spigot):
    """📚️ Eight diffusers on edge in four rows: white face, toned box, spigots meeting mouth to mouth."""
    for first,face,s in ROWS:
        z=lambda a,b:tuple(sorted((face+s*a,face+s*b)))
        for id,x in ((f"u{first}",-300),(f"u{first+1}",300)):
            views=("e" if first==1 else "")+("f" if x>0 else "")+"p"
            slab(k,id+"-face","stack","W",COAT,(x-297.5,x+297.5),(170,765),z(0,8),views=views)
            slab(k,id+"-box","stack",box,ZINC,(x-283.5,x+283.5),(184,751),z(8,138),views=views)
            sheet(k,id+"-spigot","stack",spigot,ZINC,"side",disc(x,YC,99,24),z(138,183.5),views=views.replace("e",""))
def lying(k,id,bone,x,box,hole,skin=3):
    """📦️ A diffuser face down: white face, toned box with a round shaft, white lid."""
    slab(k,id+"-face",bone,"W",COAT,(x-297.5,x+297.5),(766,774),(-297.5,297.5))
    sheet(k,id+"-box",bone,box,ZINC,"top",rect((x-283.5,x+283.5),(-283.5,283.5)),(774,904-skin),[disc(x,0,hole)])
    sheet(k,id+"-lid",bone,"W",ZINC,"top",rect((x-283.5,x+283.5),(-283.5,283.5)),(904-skin,904),[disc(x,0,hole)])
def duct(k,ink,ribs,r=2):
    """🌬️ The loose piece of flexible duct, hidden in the shaft wall at rest."""
    tube(k,"duct-collar","duct-collar",ink,FLEX,300,(774,884),0,106,94)
    for n,y in enumerate(ribs):
        tube(k,f"duct-collar-rib-{n+1}","duct-collar","K",FLEX,300,(y-r,y+r),0,107.5,100,role="texture")
def fifty(k):
    feet(k)
    for n,(x0,x1) in enumerate(((-592,-530),(505,585))):
        sheet(k,f"foot-rust-{n+1}","crate","L",ZINC,"side",[(x0,96),(x1,96),(x1-14,66),(x1-34,78),(x0+22,40)],(-419,-417.5),role="texture",views="e")
    for n,(z0,z1) in enumerate(((-404,-344),(332,400))):
        sheet(k,f"foot-end-rust-{n+1}","crate","L",ZINC,"front",[(z0,96),(z1,96),(z1-12,58),(z1-30,74),(z0+16,50)],(598,621.5),role="texture",views="f")
    frame(k,"W",25)
    for end,x in (("rear",(-590,-580)),("front",(610,620))):
        slab(k,f"post-{end}-shade","crate","K",ZINC,x,(150,930),(-418.5,-417.5),role="texture",views="e")
    for side,z in (("right",(-387.5,-377.5)),("left",(407.5,417.5))):
        slab(k,f"post-end-{side}-shade","crate","K",ZINC,(620,621),(150,930),z,role="texture",views="f")
    slab(k,"floor-boards","crate","L",WOOD,(-600,600),(150,170),(-400,400))
    slab(k,"mid-rail","crate","K",ZINC,(-580,580),(550,580),(-417.5,-409.5),role="detail")
    sheet(k,"flap-frame","crate","K",ZINC,"side",rect((-570,570),(580,930)),(-417.5,-409.5),[rect((-545,545),(605,905))],role="detail")
    slab(k,"sign-plate","crate","W",ZINC,(-130,130),(190,340),(-414.5,-411))
    sheet(k,"sign-ghost","crate","L",ZINC,"side",[(-100,220),(64,220),(74,232),(74,306),(-100,306)],(-415.5,-414.5),role="texture",views="e")
    pen(k,"sign-scratch","crate","K",ZINC,(-70,238,-416,5),(20,292,-416,0),views="e")
    cage(k,6,(-500,100,11),((250,100,3),(692,75,3)),(-300,100,7),580)
    standing(k,"L","W")
    swept=((75,5),(205,11))
    sun(k,"u1","stack",-300,(-368,-366.5),0,24,swept,15)
    sun(k,"u2","stack",300,(-368,-366.5),0,24,swept)
    sun(k,"u7","stack",-300,(366.5,368),0,24,swept)
    sun(k,"u8","stack",300,(366.5,368),0,24,swept)
    for id,x in (("u1",-300),("u2",300)):
        sheet(k,id+"-cap","stack","K",COAT,"side",disc(x,YC,16,16),(-368,-366.5),role="texture",views="e")
    for id,ring in (("u1-dust-1",[(-546,392),(-516,378),(-496,318),(-540,330)]),("u1-dust-2",[(-270,240),(-196,262),(-160,206),(-250,196)]),("u2-dust-1",[(500,322),(536,378),(566,356),(552,296)]),("u2-dust-2",[(170,246),(246,228),(236,192),(150,204)])):
        sheet(k,id,"stack","L",COAT,"side",ring,(-367.5,-366.5),role="texture",views="e")
    for id,x,z,y0,y1 in (("u2-streak",585,-318,700,470),("u4-streak",585,-66,640,330),("u8-streak-1",585,316,720,520),("u8-streak-2",585,274,560,400)):
        pen(k,id,"stack","K",ZINC,(x,y0,z,5),(x,y1,z,0),views="f")
    underside(k,0,24,swept,1.5)
    grid(k,24,5)
    for x,id,bone in ((-300,"u9","stack"),(300,"d1","diffuser-1")):
        lying(k,id,bone,x,"L",90)
        mouth(k,id,bone,x,967 if id=="u9" else 949,90,(15,62))
        for a,u in (("rear",-220),("front",220)):
            for side,z in (("right",(-283.5,-279.5)),("left",(279.5,283.5))):
                slab(k,f"{id}-lug-{a}-{side}",bone,"K",ZINC,(x+u-20,x+u+20),(904,934),z,role="detail")
    tube(k,"d1-spigot","diffuser-1","W",ZINC,300,(904,949),0,99,90)
    tube(k,"u9-duct-sleeve","stack","D",FLEX,-300,(904,967),0,107,90)
    tail(k,"D",((-128,-164,-200,-236,-272,-308),(884,862),4),[(-180,838),(-204,822),(-216,856),(-238,812),(-262,844),(-284,806),(-312,850),(-338,818),(-366,834),(-392,808),(-420,846)])
    for id,bone,a,b in (("u9-wipe-1","stack",(-540,905,206,6),(-420,905,240,0)),("u9-wipe-2","stack",(-540,905,176,5),(-446,905,202,0)),("d1-wipe-1","diffuser-1",(80,905,-236,6),(170,905,-186,0)),("d1-wipe-2","diffuser-1",(122,905,-240,5),(200,905,-196,0)),("d1-wipe-3","diffuser-1",(420,905,176,6),(530,905,232,0))):
        pen(k,id,bone,"K",ZINC,a,b,views="p")
    rods(k,4,922,278,286.5)
    duct(k,"D",(792,814,836,858,876))
def hundred(k):
    feet(k)
    frame(k,"K",25)
    slab(k,"floor-boards","crate","K",WOOD,(-600,600),(150,170),(-400,400))
    slab(k,"mid-rail","crate","K",ZINC,(-580,580),(550,585),(-417.5,-405.5),role="detail")
    slab(k,"sign-plate","crate","W",ZINC,(-130,130),(190,340),(-416.5,-412))
    cage(k,10,(-435,145,7),((283,134,2),(700,115,2)),(-226,113,5),580)
    standing(k,"L","W")
    for side,z in (("right",(-358.5,-312)),("left",(312,358.5))):
        for id,x in (("rear",-300),("front",300)):
            slab(k,f"row-top-{side}-{id}","stack","W",ZINC,(x-283.5,x+283.5),(751,754),z,role="texture",views="p")
    swept=((78,9),(205,19))
    sun(k,"u1","stack",-300,(-369.5,-366.5),15,12,swept,7)
    sun(k,"u2","stack",300,(-369.5,-366.5),15,12,swept)
    sun(k,"u7","stack",-300,(366.5,369.5),15,12,swept)
    sun(k,"u8","stack",300,(366.5,369.5),15,12,swept)
    for id,ring in (("u1-dust",[(-560,352),(-486,322),(-450,232),(-548,226)]),("u2-dust",[(452,250),(520,330),(566,312),(560,214)])):
        sheet(k,id,"stack","L",COAT,"side",ring,(-368.5,-366.5),role="texture",views="e")
    underside(k,15,12,swept,3)
    grid(k,24,10)
    for x,id,bone in ((-300,"u9","stack"),(300,"d1","diffuser-1")):
        lying(k,id,bone,x,"L",82,5)
        mouth(k,id,bone,x,967 if id=="u9" else 949,82)
    tube(k,"d1-spigot","diffuser-1","W",ZINC,300,(904,949),0,99,82)
    tube(k,"u9-duct-sleeve","stack","D",FLEX,-300,(904,967),0,107,82)
    tail(k,"D",((-160,-230,-300),(868,),6),[(-180,826),(-222,852),(-262,808),(-306,848),(-352,810),(-392,842),(-420,816)])
    pen(k,"d1-wipe","diffuser-1","K",ZINC,(86,906,-226,10),(200,906,-160,0),views="p")
    rods(k,4,922,272,266)
    duct(k,"D",(805,854),4)
def twohundred(k):
    feet(k)
    frame(k,"K",30)
    slab(k,"floor-boards","crate","K",WOOD,(-600,600),(150,170),(-400,400))
    slab(k,"mid-rail","crate","K",ZINC,(-580,580),(545,585),(-417.5,-387.5),role="detail")
    for name,at in (("near",-407),("far",407)):
        wires(k,f"mesh-{name}-outer","K","y",-540,1080,2,20,(150,930),"side",at)
        wires(k,f"mesh-{name}-middle","K","y",0,0,1,20,(150,930),"side",at)
        wires(k,f"mesh-{name}-level","K","h",245,495,2,20,(-580,580),"side",at)
    for name,at in (("rear",-607),("front",607)):
        wires(k,f"mesh-{name}-level","K","h",245,247.5,3,20,(-377,377),"end",at)
    for first,face,s in ROWS:
        z=lambda a,b:tuple(sorted((face+s*a,face+s*b)))
        for id,x in ((f"u{first}",-300),(f"u{first+1}",300)):
            views=("e" if first==1 else "")+("f" if x>0 else "")+"p"
            slab(k,id+"-block","stack","W",COAT,(x-297.5,x+297.5),(170,765),z(0,138),views=views)
            slab(k,id+"-gap","stack","K",ZINC,(x-250,x+250),(200,735),z(138,183.5),views=views.replace("e",""))
    notch=[(-300+r*math.cos(math.radians(a)),YC+r*math.sin(math.radians(a))) for r,a in [(200,-128+10.6*i) for i in range(33)]+[(82,-107-19.2*i-13) for i in range(17)]]
    for id,x,z in (("u2",300,(-374.5,-366.5)),("u7",-300,(366.5,374.5)),("u8",300,(366.5,374.5))):
        sheet(k,id+"-sun","stack","K",BLADE,"side",disc(x,YC,200),z,[disc(x,YC,80,20)],role="texture",views="e" if id=="u2" else "")
    sheet(k,"u1-sun","stack","K",BLADE,"side",notch,(-374.5,-366.5),role="texture",views="e")
    push(k,"d1-sun","diffuser-1","K",BLADE,"top",[(b,a) for a,b in disc(300,0,200)],(760,766),[[(b,a) for a,b in disc(300,0,80,20)]],role="texture")
    grid(k,30,20)
    for x,id,bone in ((-300,"u9","stack"),(300,"d1","diffuser-1")):
        sheet(k,id+"-block",bone,"W",COAT,"top",rect((x-297.5,x+297.5),(-297.5,297.5)),(766,904),[disc(x,0,80)])
        mouth(k,id,bone,x,967 if id=="u9" else 949,80)
    tube(k,"d1-spigot","diffuser-1","K",ZINC,300,(904,949),0,99,80,role="detail")
    tube(k,"u9-duct-sleeve","stack","D",FLEX,-300,(904,967),0,107,80)
    tail(k,"D",((),(),0),[(-180,806),(-250,836),(-320,802),(-420,826)])
    rods(k,4,916,276,276)
    duct(k,"W",())
def fivehundred(k):
    for end,x in (("rear",(-620,-470)),("front",(470,620))):
        slab(k,f"skid-{end}","crate","K",ZINC,x,(0,100),(-417.5,417.5))
    slab(k,"base-frame","crate","K",ZINC,(-620,620),(100,150),(-417.5,417.5))
    slab(k,"stack-block","stack","W",COAT,(-605,605),(150,766),(-402.5,402.5))
    sheet(k,"rim-wall","mesh","K",ZINC,"top",rect((-620,620),(-417.5,417.5)),(766,970),[rect((-565,565),(-362.5,362.5))])
    for side,z in (("near",(-417.5,-402.5)),("far",(402.5,417.5))):
        for id,x in (("left",-300),("right",300)):
            sheet(k,f"sun-{side}-{id}","stack","K",BLADE,"side",disc(x,YC-10,200),z,[disc(x,YC-10,75,20)],role="texture",views="e" if side=="near" else "")
    for id,z in (("right",(-228.5,-138.5)),("left",(138.5,228.5))):
        slab(k,f"gap-{id}","stack","K",ZINC,(-620,620),(200,716),z,role="texture",views="f")
    sheet(k,"grid-frame","ceiling-grid","K",COAT,"top",rect((-611.5,611.5),(-312,312)),(764.5,804),[rect((-561.5,-25),(-262,262)),rect((25,561.5),(-262,262))])
    for x,id,bone in ((-300,"u9","stack"),(300,"d1","diffuser-1")):
        slab(k,id+"-block",bone,"W",COAT,(x-297.5,x+297.5),(766,904),(-297.5,297.5))
        sheet(k,id+"-spigot",bone,"K",ZINC,"top",disc(x,0,99,24),(904,949),role="detail")
    rods(k,4,922,284,284)
    sheet(k,"duct-collar","duct-collar","K",FLEX,"top",disc(300,0,106,24),(774,884),role="detail")
def figure(k,s):
    {"50":fifty,"100":hundred,"200":twohundred,"500":fivehundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
