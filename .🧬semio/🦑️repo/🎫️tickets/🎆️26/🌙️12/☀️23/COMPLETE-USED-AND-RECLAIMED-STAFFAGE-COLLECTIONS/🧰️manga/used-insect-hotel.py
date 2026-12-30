"""🐝️ A little house on two white legs: black and toned felt roof with a white torn strip, a black cabinet whose fillings are five patterns of ink (ringed logs, a toned dotted block, white perforated bricks, white reed ends on black, one black empty field), a torn mesh with white curled ends in front."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-insect-hotel"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["larch-weathered","larch-new","hardwood-drilled","clay-brick","reed","pine-cone","bitumen-felt","galv-rusted","concrete-weathered"]
OLD,NEW,WOOD,CLAY,REED,CONE,FELT,GALV,PAD=range(9)
NOTES=text("A little house on two white legs: a felt roof, toned on the light side and black on the other, with a white torn strip; under it a black cabinet with five patterns of ink: ringed logs, a toned dotted block, white perforated bricks, white reed ends on black and one empty black field behind a torn mesh.","Ein kleines Haus auf zwei weißen Beinen: ein Pappdach, auf der Lichtseite getönt, auf der anderen schwarz, mit einem weißen abgerissenen Streifen; darunter ein schwarzer Kasten mit fünf Tuschemustern: geringte Stammscheiben, ein getönter gepunkteter Block, weiße Lochziegel, weiße Schilfenden auf Schwarz und ein leeres schwarzes Fach hinter einem zerrissenen Gitter.")
DECISIONS=bilingual_decisions([["Every board white with a black cast shadow under the roof; toned and black felt with laps, torn tongues and nail holes on the bare white strip; logs as white rings with drill holes, block toned with drill holes, bricks with eight holes each and a chipped corner, reed ends as white discs on black, three white cones in the black empty compartment; the mesh with a few wires, black over light fillings and white over black ones, its hole with curled ends.","Jedes Brett weiß mit schwarzem Schlagschatten unter dem Dach; getönte und schwarze Pappe mit Überlappungen, Risszungen und Nagellöchern auf dem nackten weißen Streifen; Stammscheiben als weiße Ringe mit Bohrlöchern, der Block getönt mit Bohrlöchern, Ziegel mit je acht Löchern und einer abgeschlagenen Ecke, Schilfenden als weiße Scheiben auf Schwarz, drei weiße Zapfen im schwarzen leeren Fach; das Gitter mit wenigen Drähten, schwarz über hellen und weiß über schwarzen Füllungen, sein Loch mit gebogenen Enden."],["Shelves and guard frame as black strokes between the fillings; logs with three holes, a toned block with five, bricks with two slots, eleven reed ends, two cones; three black wires and two white torn ends.","Fachböden und Gitterrahmen als schwarze Striche zwischen den Füllungen; Stammscheiben mit drei Löchern, ein getönter Block mit fünf, Ziegel mit zwei Schlitzen, elf Schilfenden, zwei Zapfen; drei schwarze Drähte und zwei weiße Rissenden."],["Two white rings, one white block with three holes, white bricks with four black squares, two white reed ends, one white cone mass in the black field; white posts with a black side; in the black guard frame three black wires, one white wire over the reeds and one white torn end; the torn strip and the torn mesh as the traces.","Zwei weiße Ringe, ein weißer Block mit drei Löchern, weiße Ziegel mit vier schwarzen Quadraten, zwei weiße Schilfenden, eine weiße Zapfenmasse im schwarzen Fach; weiße Pfosten mit schwarzer Seite; im schwarzen Gitterrahmen drei schwarze Drähte, ein weißer Draht über dem Schilf und ein weißes Rissende; der abgerissene Streifen und das zerrissene Gitter als Spuren."],["A sign: white and black roof plane, a chequer of two white and two black fields, two black legs on black feet.","Ein Zeichen: weiße und schwarze Dachfläche, ein Schachbrett aus zwei weißen und zwei schwarzen Feldern, zwei schwarze Beine auf schwarzen Füßen."]],["True 1.60 m ridge, 1.06 m roof width at 31 degrees, 0.72 by 0.75 m cabinet between 90 mm posts at 0.81 m centres.","Wahrer First in 1,60 m, 1,06 m Dachbreite bei 31 Grad, Kasten 0,72 auf 0,75 m zwischen 90-mm-Pfosten im Abstand von 0,81 m."],["Sealed drill holes, cobweb and straw, screws, annual rings, moss; from 1:200 the curled ends of the mesh but one, at 1:500 the whole guard and the torn strip.","Verschlossene Bohrlöcher, Spinnwebe und Stroh, Schrauben, Jahrringe, Moos; ab 1:200 die gebogenen Enden des Gitters bis auf eines, bei 1:500 das ganze Gitter und der abgerissene Streifen."])
VOLUME_DECISIONS=DECISIONS
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def prism(k,id,bone,ink,slot,outline,x0,x1,views="efp",role="body",order=(None,None,None)):
    """🏠️ A front outline `(z, y)` in millimetres pushed ahead from x0 to x1: one extrusion in the body, one polygon per named view."""
    pts=[(z/1000,y/1000) for z,y in outline]
    x0,x1=x0/1000,x1/1000
    zs,ys=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"front",clockwise([(y,z) for z,y in pts]),x0,x1,material=M[slot],role=role)
    e,f,p=[own if typed is None else typed for own,typed in zip((-min(zs),x1,max(ys)),order)]
    if "e" in views:
        k.el(id,bone,P([(x0,min(ys)),(x1,min(ys)),(x1,max(ys)),(x0,max(ys))]),SWATCH[ink],role=role,z=e)
    if "f" in views:
        k.fr(id,bone,P(pts),SWATCH[ink],role=role,z=f)
    if "p" in views:
        k.pl(id,bone,P([(x0,min(zs)),(x1,min(zs)),(x1,max(zs)),(x0,max(zs))]),SWATCH[ink],role=role,z=p)
def slab(k,id,bone,ink,slot,x0,x1,y0,y1,z0,z1,views="efp",role="body"):
    """🪵️ A fixed board between six planes in millimetres."""
    prism(k,id,bone,ink,slot,[(z0,y0),(z1,y0),(z1,y1),(z0,y1)],x0,x1,views,role)
def part(k,id,bone,ink,axis,slot,rows,exp=2,views="efp",role="body"):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`; it turns and slides with its bone."""
    rows=[tuple(v/1000 for v in row) for row in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    order=(reach(2,-1),reach(0,1),reach(1,1))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(v if view in views else None for v,view in zip(order,"efp")),material=M[slot],role=role)
def bar(k,id,bone,ink,slot,x0,x1,y0,y1,z0,z1,views="efp",role="body"):
    """📏️ A moving member between six planes in millimetres, lofted along its longest side."""
    dx,dy,dz=x1-x0,y1-y0,z1-z0
    xc,yc,zc=(x0+x1)/2,(y0+y1)/2,(z0+z1)/2
    if dz>=dx and dz>=dy:
        part(k,id,bone,ink,"z",slot,[(xc,yc,z0,dx/2,dy/2),(xc,yc,z1,dx/2,dy/2)],12,views,role)
    elif dy>=dx:
        part(k,id,bone,ink,"y",slot,[(xc,y0,zc,dx/2,dz/2),(xc,y1,zc,dx/2,dz/2)],12,views,role)
    else:
        part(k,id,bone,ink,"x",slot,[(x0,yc,zc,dy/2,dz/2),(x1,yc,zc,dy/2,dz/2)],12,views,role)
def disc(k,id,bone,ink,slot,x0,x1,y,z,r,views="f",role="texture"):
    """🪙️ A round face looking ahead, from x0 to x1."""
    part(k,id,bone,ink,"x",slot,[(x0,y,z,r,r),(x1,y,z,r,r)],2,views,role)
def line(k,id,bone,ink,slot,a,b,r,t=0,views="efp",order=(None,None,None)):
    """🖌️ A pen line from a (radius r) to b (radius t) in rest-pose millimetres."""
    a,b=[tuple(v/1000 for v in p) for p in (a,b)]
    r,t=r/1000,t/1000
    own=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t))
    z=tuple((o if typed is None else typed) if view in views else None for o,typed,view in zip(own,order,"efp"))
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=z,material=M[slot])
def pale(k,id,ink,a,b,r,t=0):
    """🕸️ A wire of the guard; a white one, inverted over the black fillings, turns black in the plan, where the raised flap lies on paper."""
    line(k,id,"guard",ink,GALV,a,b,r,t,"efp" if ink=="K" else "f")
    if ink=="W":
        (x,y,z),(u,v,w)=[tuple(c/1000 for c in p) for p in (a,b)]
        k.cone(id+"-plan","guard","black",(x,y,z),(u,v,w),r/1000,t/1000,z=(None,None,max(y,v)+r/1000),d3=False,material=M[GALV])
ON_LIGHT_ROOF=(0.54,None,1.61)
ON_DARK_ROOF=(None,None,1.61)
def fine(k):
    for n,s in (("l",1),("r",-1)):
        z=405*s
        post="post-"+n
        slab(k,"pad-"+n,"footing-"+n,"W",PAD,-150,150,0,20,z-150,z+150)
        slab(k,"shoe-base-"+n,post,"K",GALV,-53,53,20,40,z-30,z+30,"ef")
        slab(k,"shoe-front-"+n,post,"K",GALV,45,53,40,200,z-30,z+30,"ef")
        slab(k,"shoe-rear-"+n,post,"K",GALV,-53,-45,40,200,z-30,z+30,"e")
        prism(k,post,post,"W",OLD,[(360*s,40),(450*s,40),(450*s,1297),(360*s,1351)],-45,45,"ef")
        slab(k,"post-shade-"+n,post,"K",OLD,45,47,40,1200,z+23,z+45,"f","texture")
        slab(k,"post-side-shade-"+n,post,"K",OLD,-43,45,42,1290 if s>0 else 498,z+45,z+47,"","texture")
        prism(k,"post-eave-shadow-"+n,post,"K",OLD,[(360*s,1235 if s<0 else 1205),(450*s,1205 if s<0 else 1170),(450*s,1297),(360*s,1351)],45,48,"f","texture")
    slab(k,"eave-shadow-side","post-r","K",OLD,-45,45,1205,1250,-452,-450,"e","texture")
    line(k,"check-post-r-front","post-r","K",OLD,(47,1080,-425),(47,760,-418),5,0,"f")
    line(k,"check-post-r-foot","post-r","K",OLD,(47,210,-428),(47,430,-420),5,0,"f")
    line(k,"check-post-l-front","post-l","K",OLD,(47,860,385),(47,520,392),5,0,"f")
    line(k,"check-post-r-side","post-r","K",OLD,(-14,980,-451),(-8,560,-451),5,0,"e")
    line(k,"check-post-r-side-low","post-r","K",OLD,(20,205,-451),(14,440,-451),5,0,"e")
    slab(k,"bottom","cabinet","W",NEW,-100,100,503,528,-360,360,"ef")
    slab(k,"bottom-shade","cabinet","K",NEW,-98,98,500,503,-358,358,"ef","texture")
    slab(k,"top","cabinet","W",OLD,-88,100,1222,1250,-340,340,"ef")
    slab(k,"side-l","cabinet","D",OLD,-100,100,528,1250,340,360,"ef")
    slab(k,"side-r","cabinet","W",OLD,-100,100,528,1250,-360,-340,"ef")
    slab(k,"side-r-eave-shadow","cabinet","K",OLD,-98,98,1195,1250,-362,-360,"e","texture")
    line(k,"check-side-r","cabinet","K",OLD,(-72,1150,-361),(-68,800,-361),5,0,"e")
    slab(k,"back","cabinet","W",OLD,-100,-88,528,1250,-340,340,"f")
    for i,y in enumerate((700,880,1060)):
        slab(k,f"back-joint-{i+1}","cabinet","K",OLD,-102,-100,y-5,y+5,-338,338,"","texture")
    slab(k,"void","cabinet","K",OLD,-88,-80,528,1222,-340,340,"f")
    slab(k,"void-side","cabinet","K",OLD,-80,92,1034,1222,-340,-337,"f","texture")
    slab(k,"void-ceiling","cabinet","K",OLD,-80,92,1219,1222,-337,64,"f","texture")
    slab(k,"divider","cabinet","W",OLD,-80,100,528,1222,64,88,"f")
    slab(k,"shelf-a","cabinet","W",OLD,-80,100,867,891,88,340,"f")
    slab(k,"shelf-b","cabinet","W",OLD,-80,100,760,784,-340,64,"f")
    slab(k,"shelf-c","cabinet","W",OLD,-80,100,1010,1034,-340,64,"f")
    gable=[(-360,1250),(360,1250),(360,1351),(0,1565),(-360,1351)]
    prism(k,"gable-rear","cabinet","W",OLD,gable,-100,-85,"f")
    prism(k,"gable-front","cabinet","W",OLD,gable,85,100,"f")
    prism(k,"gable-shadow","cabinet","K",OLD,[(-360,1351),(0,1565),(360,1351),(360,1278),(0,1528),(-360,1333)],100,103,"f","texture")
    for i,(z,y0,y1) in enumerate(((-110,1325,1400),(0,1365,1455),(110,1325,1400))):
        slab(k,f"slot-{i+1}","cabinet","K",OLD,100,103,y0,y1,z-7,z+7,"f","texture")
    for i,(z,y0,y1) in enumerate(((-300,1360,1262),(-262,1382,1300),(-222,1405,1345))):
        line(k,f"stain-{i+1}","cabinet","K",OLD,(101,y0,z),(101,y1,z+4),6,0,"f")
    prism(k,"roof-board-l","roof","W",OLD,[(530,1250),(0,1565),(0,1587),(530,1272)],-130,180)
    prism(k,"roof-board-r","roof","W",OLD,[(-530,1250),(0,1565),(0,1587),(-530,1272)],-130,180)
    prism(k,"felt-l","roof","K",FELT,[(530,1272),(0,1587),(0,1592),(530,1277)],-130,180)
    prism(k,"felt-r-rear","roof","D",FELT,[(-530,1272),(0,1587),(0,1592),(-530,1277)],-130,90,order=(0.531,None,None))
    prism(k,"felt-r-front","roof","D",FELT,[(-220,1456),(0,1587),(0,1592),(-220,1461)],90,180,order=(0.531,None,None))
    prism(k,"ridge-strip","roof","K",FELT,[(-70,1550),(0,1592),(70,1550),(70,1558),(0,1600),(-70,1558)],-130,180,order=(0.532,None,None))
    line(k,"lap-r","roof","K",FELT,(-130,1396,-330),(90,1396,-330),6,5,"ep",ON_LIGHT_ROOF)
    line(k,"lap-l","roof","W",FELT,(-126,1419,292),(176,1419,292),5,4,"p",ON_DARK_ROOF)
    line(k,"torn-side","roof","K",FELT,(90,1462,-220),(90,1277,-530),6,6,"ep",ON_LIGHT_ROOF)
    for i,(x,z,y) in enumerate(((104,-300,1409),(133,-258,1434),(164,-322,1396))):
        line(k,f"torn-tongue-{i+1}","roof","K",FELT,(x,1461,-216),(x+4,y,z),14,0,"ep",ON_LIGHT_ROOF)
    for i,(x,z,y) in enumerate(((118,-390,1355),(156,-390,1355),(118,-490,1296),(156,-490,1296))):
        line(k,f"nail-{i+1}","roof","K",OLD,(x,y-2,z),(x,y+2,z),7,7,"ep",ON_LIGHT_ROOF)
    for i,(x,z,y,r) in enumerate(((-60,180,1484,15),(70,420,1341,19),(-85,470,1311,12))):
        line(k,f"lichen-{i+1}","roof","W",FELT,(x,y-3,z),(x,y+1,z),r,r,"p",ON_DARK_ROOF)
    logs(k)
    block(k)
    bricks(k)
    cassette(k)
    cones(k)
    guard(k)
def logs(k):
    disc(k,"log-a","fill-logs","L",WOOD,-70,80,628,-238,99,"f","body")
    disc(k,"log-a-heart","fill-logs","W",WOOD,80,82,628,-238,73)
    disc(k,"log-b","fill-logs","L",WOOD,-70,76,623,-41,94,"f","body")
    disc(k,"log-b-heart","fill-logs","W",WOOD,76,78,623,-41,68)
    for i,(z,y,r) in enumerate(((-268,668,9),(-204,670,8),(-280,612,8),(-202,612,9),(-250,583,8))):
        disc(k,f"log-a-hole-{i+1}","fill-logs","K",WOOD,82,84,y,z,r)
    for i,(z,y,r) in enumerate(((-74,664,8),(-12,662,9),(-80,606,9),(-4,606,8),(-30,580,8))):
        disc(k,f"log-b-hole-{i+1}","fill-logs","K",WOOD,78,80,y,z,r)
    line(k,"log-a-crack","fill-logs","K",WOOD,(83,560,-168),(83,618,-226),8,0,"f")
    line(k,"log-b-crack","fill-logs","K",WOOD,(79,714,-26),(79,630,-38),7,0,"f")
def block(k):
    slab(k,"block","fill-block","L",WOOD,-70,80,784,1004,-335,59,"f")
    for i,(z,y,r) in enumerate(((-288,822,9),(-185,820,8),(-95,824,10),(5,820,8),(-262,894,8),(-198,892,10),(-110,896,8),(-20,892,9),(36,896,8),(-292,968,8),(-184,966,9),(-92,970,8),(0,966,10))):
        disc(k,f"block-hole-{i+1}","fill-block","K",WOOD,80,82,y,z,r)
    line(k,"block-crack","fill-block","K",WOOD,(81,990,-335),(81,972,-215),7,0,"f")
def bricks(k):
    slab(k,"brick-core","fill-bricks","K",CLAY,-35,70,528,867,96,332,"f")
    slab(k,"brick-1","fill-bricks","W",CLAY,-30,80,528,638,94,334,"f")
    slab(k,"brick-2","fill-bricks","L",CLAY,-30,80,644,751,94,334,"f")
    prism(k,"brick-3","fill-bricks","W",CLAY,[(94,757),(334,757),(334,820),(306,832),(288,864),(94,864)],-30,80,"f")
    for b,y in ((1,0),(2,115),(3,228)):
        for j in range(2):
            for i,z in enumerate((131,186,241,296)):
                if (b,j,i)==(3,1,3):
                    continue
                slab(k,f"brick-{b}-hole-{j+1}{i+1}","fill-bricks","K",CLAY,80,82,546+y+46*j,574+y+46*j,z-17,z+17,"f","texture")
def cassette(k):
    b="reed-box"
    bar(k,"case-back",b,"K",OLD,-80,-66,905,1197,108,320)
    bar(k,"case-bottom",b,"W",OLD,-80,80,891,905,94,334)
    bar(k,"case-top",b,"W",OLD,-80,80,1197,1211,94,334)
    bar(k,"case-l",b,"W",OLD,-80,80,905,1197,320,334)
    bar(k,"case-r",b,"W",OLD,-80,80,905,1197,94,108)
    bar(k,"reed-bundle",b,"K",REED,-66,74,905,1060,108,320)
    for j,(y,row) in enumerate(((927,(130,172,214,256,298)),(963,(151,193,235,277)),(999,(130,172,214,256,298)),(1035,(151,193,235,277)))):
        for i,z in enumerate(row):
            disc(k,f"reed-{j+1}{i+1}",b,"W",REED,74,77,y,z,15)
    for i,(z,x0,x1) in enumerate(((148,-60,82),(214,-40,70),(281,-60,64))):
        line(k,f"loose-stem-{i+1}",b,"W",REED,(x0,1069,z),(x1,1069,z),9,9)
def cones(k):
    for i,(x,z,r) in enumerate(((40,-262,24),(50,-130,27),(20,-15,23))):
        part(k,f"cone-{i+1}","fill-cones","W","y",CONE,[(x,1034,z,r*.55,r*.55),(x,1034+r*.9,z,r,r),(x,1034+r*2.4,z,r*.25,r*.25)],2,"f","body")
        line(k,f"cone-{i+1}-scale","fill-cones","K",CONE,(x+r,1034+r*1.15,z-r*.8),(x+r,1034+r*.75,z+r*.9),5,2,"f")
def guard(k):
    g="guard"
    bar(k,"guard-top",g,"W",OLD,100,120,1205,1235,-340,340)
    bar(k,"guard-bottom",g,"W",OLD,100,120,515,545,-340,340)
    bar(k,"guard-stile-l",g,"W",OLD,100,120,545,1205,310,340)
    bar(k,"guard-stile-r",g,"W",OLD,100,120,545,1205,-340,-310)
    for n,z in (("l",215),("r",-215)):
        bar(k,"hinge-"+n,g,"K",GALV,120,124,1216,1240,z-24,z+24,role="texture")
    bar(k,"hook",g,"K",GALV,120,124,508,546,-6,6,role="texture")
    x=112
    for id,ink,a,b in (("upright-1","K",(545,-230),(1036,-230)),("upright-2","K",(545,-140),(1036,-140)),("upright-3","K",(545,-50),(1036,-50)),("upright-3-high","W",(1036,-50),(1205,-50)),("upright-4","K",(545,214),(891,214)),("upright-4-high","W",(1078,214),(1205,214)),("cross-1","K",(641,-310),(641,310)),("cross-2","K",(754,-310),(754,310)),("cross-3","K",(858,-310),(858,310)),("cross-5","W",(1112,-84),(1112,310)),("cross-6","W",(1162,-104),(1162,310))):
        pale(k,"mesh-"+id,ink,(x,*a),(x,*b),3.5,3.5)
    for id,rows in (("a",((1036,-230),(1078,-236),(1098,-262))),("b",((1036,-140),(1074,-146),(1080,-172))),("c",((1205,-230),(1168,-224),(1156,-198))),("d",((1205,-140),(1184,-146),(1180,-166))),("e",((1112,-310),(1118,-286),(1136,-278))),("f",((1112,-84),(1098,-106),(1106,-122)))):
        pale(k,"curl-"+id+"-1","W",(x,*rows[0]),(x+3,*rows[1]),4,4)
        pale(k,"curl-"+id+"-2","W",(x+3,*rows[1]),(x+6,*rows[2]),4,2)
def medium(k):
    for n,s in (("l",1),("r",-1)):
        z=405*s
        post="post-"+n
        slab(k,"pad-"+n,"footing-"+n,"W",PAD,-150,150,0,20,z-150,z+150)
        slab(k,"shoe-"+n,post,"K",GALV,-58,58,20,190,z-35,z+35,"ef")
        prism(k,post,post,"W",OLD,[(360*s,40),(450*s,40),(450*s,1297),(360*s,1351)],-45,45,"ef")
        slab(k,"post-shade-"+n,post,"K",OLD,45,50,40,1200,z+17,z+45,"f","texture")
        slab(k,"post-side-shade-"+n,post,"K",OLD,-43,45,42,1290 if s>0 else 498,z+45,z+49,"","texture")
        prism(k,"post-eave-shadow-"+n,post,"K",OLD,[(360*s,1225 if s<0 else 1190),(450*s,1190 if s<0 else 1150),(450*s,1297),(360*s,1351)],45,51,"f","texture")
    slab(k,"eave-shadow-side","post-r","K",OLD,-45,45,1190,1250,-454,-450,"e","texture")
    line(k,"check-post-r","post-r","K",OLD,(48,900,-420),(48,480,-412),10,0,"f")
    line(k,"check-post-r-side","post-r","K",OLD,(-6,940,-452),(4,480,-452),10,0,"e")
    slab(k,"bottom","cabinet","W",NEW,-100,100,504,532,-360,360,"ef")
    slab(k,"bottom-shade","cabinet","K",NEW,-98,98,500,504,-358,358,"ef","texture")
    slab(k,"top","cabinet","K",OLD,-85,100,1220,1250,-340,340,"ef")
    slab(k,"side-l","cabinet","D",OLD,-100,100,532,1250,340,360,"ef")
    slab(k,"side-r","cabinet","W",OLD,-100,100,532,1250,-360,-340,"ef")
    slab(k,"side-r-eave-shadow","cabinet","K",OLD,-98,98,1180,1250,-364,-360,"e","texture")
    slab(k,"back","cabinet","W",OLD,-100,-85,532,1250,-340,340,"f")
    slab(k,"back-joint","cabinet","K",OLD,-104,-100,870,890,-336,336,"","texture")
    slab(k,"void","cabinet","K",OLD,-85,-74,532,1220,-340,340,"f")
    slab(k,"void-side","cabinet","K",OLD,-74,92,1034,1220,-340,-335,"f","texture")
    slab(k,"divider","cabinet","K",OLD,-74,100,532,1220,60,92,"f")
    slab(k,"shelf-a","cabinet","K",OLD,-74,100,865,893,92,340,"f")
    slab(k,"shelf-b","cabinet","K",OLD,-74,100,757,787,-340,60,"f")
    slab(k,"shelf-c","cabinet","K",OLD,-74,100,1007,1034,-340,60,"f")
    slab(k,"shelf-c-light","cabinet","W",OLD,-74,92,1034,1039,-335,60,"f","texture")
    gable=[(-360,1250),(360,1250),(360,1351),(0,1565),(-360,1351)]
    prism(k,"gable-rear","cabinet","W",OLD,gable,-100,-85,"f")
    prism(k,"gable-front","cabinet","W",OLD,gable,85,100,"f")
    prism(k,"gable-shadow","cabinet","K",OLD,[(-360,1351),(0,1565),(360,1351),(360,1262),(0,1508),(-360,1325)],100,106,"f","texture")
    slab(k,"slot-1","cabinet","K",OLD,100,105,1310,1400,-95,-71,"f","texture")
    slab(k,"slot-2","cabinet","K",OLD,100,105,1310,1400,37,61,"f","texture")
    line(k,"stain","cabinet","K",OLD,(102,1375,-262),(102,1268,-254),10,0,"f")
    prism(k,"roof-board-l","roof","W",OLD,[(530,1250),(0,1565),(0,1590),(530,1275)],-130,180)
    prism(k,"roof-board-r","roof","W",OLD,[(-530,1250),(0,1565),(0,1590),(-530,1275)],-130,180)
    prism(k,"felt-l","roof","K",FELT,[(530,1275),(0,1590),(0,1600),(530,1285)],-130,180)
    prism(k,"felt-r-rear","roof","D",FELT,[(-530,1275),(0,1590),(0,1600),(-530,1285)],-130,85,order=(0.531,None,None))
    prism(k,"felt-r-front","roof","D",FELT,[(-215,1462),(0,1590),(0,1600),(-215,1472)],85,180,order=(0.531,None,None))
    line(k,"lap-r","roof","K",FELT,(-130,1404,-330),(85,1404,-330),10,9,"ep",ON_LIGHT_ROOF)
    line(k,"lap-l","roof","W",FELT,(-122,1424,296),(172,1424,296),9,8,"p",ON_DARK_ROOF)
    line(k,"torn-tongue-1","roof","K",FELT,(108,1470,-212),(112,1400,-322),20,0,"ep",ON_LIGHT_ROOF)
    line(k,"torn-tongue-2","roof","K",FELT,(158,1470,-212),(160,1428,-275),19,0,"ep",ON_LIGHT_ROOF)
    disc(k,"log-a","fill-logs","W",WOOD,-70,80,632,-234,97,"f","body")
    disc(k,"log-b","fill-logs","W",WOOD,-70,76,627,-41,92,"f","body")
    for i,(z,y) in enumerate(((-262,672),(-208,612),(-276,596))):
        disc(k,f"log-a-hole-{i+1}","fill-logs","K",WOOD,80,85,y,z,14)
    for i,(z,y) in enumerate(((-66,662),(-8,634),(-62,592))):
        disc(k,f"log-b-hole-{i+1}","fill-logs","K",WOOD,76,81,y,z,14)
    slab(k,"block","fill-block","L",WOOD,-70,80,787,1004,-335,56,"f")
    for i,(z,y) in enumerate(((-262,842),(-75,842),(20,842),(-215,948),(-60,948))):
        disc(k,f"block-hole-{i+1}","fill-block","K",WOOD,80,85,y,z,20)
    slab(k,"brick-core","fill-bricks","K",CLAY,-35,68,532,865,96,332,"f")
    for b,y,ink in ((1,532,"W"),(2,645,"W"),(3,758,"W")):
        outline=[(96,y),(332,y),(332,y+102),(96,y+102)] if b<3 else [(96,y),(332,y),(332,y+52),(280,y+102),(96,y+102)]
        prism(k,f"brick-{b}","fill-bricks",ink,CLAY,outline,-30,80,"f")
        slab(k,f"brick-{b}-slot-1","fill-bricks","K",CLAY,80,85,y+32,y+70,122,196,"f","texture")
        slab(k,f"brick-{b}-slot-2","fill-bricks","K",CLAY,80,85,y+32,y+70,232,306 if b<3 else 284,"f","texture")
    bar(k,"case-back","reed-box","K",OLD,-80,-64,910,1190,112,316)
    bar(k,"case-bottom","reed-box","W",OLD,-80,80,893,910,94,334)
    bar(k,"case-top","reed-box","W",OLD,-80,80,1190,1210,94,334)
    bar(k,"case-l","reed-box","W",OLD,-80,80,910,1190,316,334)
    bar(k,"case-r","reed-box","W",OLD,-80,80,910,1190,94,112)
    bar(k,"reed-bundle","reed-box","K",REED,-64,72,910,1074,112,316)
    for i,(z,y) in enumerate(((139,942),(189,942),(239,942),(289,942),(164,992),(214,992),(264,992),(139,1042),(189,1042),(239,1042),(289,1042))):
        disc(k,f"reed-{i+1}","reed-box","W",REED,72,78,y,z,19)
    part(k,"cone-1","fill-cones","W","y",CONE,[(40,1036,-225,18,18),(40,1064,-225,32,32),(40,1108,-225,9,9)],2,"f")
    part(k,"cone-2","fill-cones","W","y",CONE,[(40,1036,-60,18,18),(40,1060,-60,34,34),(40,1098,-60,9,9)],2,"f")
    bar(k,"guard-top","guard","W",OLD,100,120,1205,1235,-340,340)
    bar(k,"guard-bottom","guard","W",OLD,100,120,515,545,-340,340)
    bar(k,"guard-stile-l","guard","W",OLD,100,120,545,1205,310,340)
    bar(k,"guard-stile-r","guard","W",OLD,100,120,545,1205,-340,-310)
    for id,ink,a,b in (("upright-1","K",(545,-140),(1036,-140)),("upright-2","K",(545,214),(866,214)),("cross-1","K",(640,-310),(640,310)),("cross-2","K",(895,-310),(895,60)),("cross-3","W",(1150,-90),(1150,310))):
        pale(k,"mesh-"+id,ink,(112,*a),(112,*b),6,6)
    pale(k,"curl-a","W",(112,1040,-140),(118,1110,-152),9,3)
    pale(k,"curl-b","W",(112,1205,-225),(118,1138,-250),9,3)
def coarse(k):
    for n,s in (("l",1),("r",-1)):
        z=405*s
        post="post-"+n
        slab(k,"pad-"+n,"footing-"+n,"W",PAD,-150,150,0,30,z-150,z+150)
        slab(k,"shoe-"+n,post,"K",GALV,-60,60,30,190,z-45,z+45,"ef")
        prism(k,post,post,"W",OLD,[(360*s,190),(450*s,190),(450*s,1297),(360*s,1351)],-45,45,"ef")
        slab(k,"post-side-shade-"+n,post,"K",OLD,-45,45,190,1280 if s>0 else 498,z+45,z+53,"f","texture")
        prism(k,"post-eave-shadow-"+n,post,"K",OLD,[(360*s,1200),(450*s,1150),(450*s,1297),(360*s,1351)],45,55,"f","texture")
    slab(k,"bottom","cabinet","W",NEW,-100,100,500,540,-360,360,"ef")
    slab(k,"top","cabinet","K",OLD,-70,100,1215,1250,-330,330,"ef")
    slab(k,"side-l","cabinet","K",OLD,-100,100,540,1250,330,360,"ef")
    slab(k,"side-r","cabinet","W",OLD,-100,100,540,1250,-360,-330,"ef")
    slab(k,"side-r-eave-shadow","cabinet","K",OLD,-100,100,1180,1250,-370,-360,"e","texture")
    slab(k,"back","cabinet","W",OLD,-100,-78,540,1250,-330,330,"f")
    slab(k,"void","cabinet","K",OLD,-78,-60,540,1215,-330,330,"f")
    slab(k,"divider","cabinet","K",OLD,-60,100,540,1215,56,94,"f")
    slab(k,"shelf-a","cabinet","K",OLD,-60,100,862,898,94,330,"f")
    slab(k,"shelf-b","cabinet","K",OLD,-60,100,752,788,-330,56,"f")
    slab(k,"shelf-c","cabinet","K",OLD,-60,100,1002,1036,-330,56,"f")
    gable=[(-360,1250),(360,1250),(360,1351),(0,1565),(-360,1351)]
    prism(k,"gable-rear","cabinet","W",OLD,gable,-100,-70,"f")
    prism(k,"gable-front","cabinet","W",OLD,gable,70,100,"f")
    prism(k,"gable-shadow","cabinet","K",OLD,[(0,1565),(360,1351),(360,1250),(0,1480)],100,110,"f","texture")
    prism(k,"roof-board-l","roof","W",OLD,[(530,1250),(0,1565),(0,1580),(530,1265)],-130,180)
    prism(k,"roof-board-r","roof","W",OLD,[(-530,1250),(0,1565),(0,1580),(-530,1265)],-130,180)
    prism(k,"felt-l","roof","K",FELT,[(530,1265),(0,1580),(0,1600),(530,1285)],-130,180)
    prism(k,"felt-r-rear","roof","D",FELT,[(-530,1265),(0,1580),(0,1600),(-530,1285)],-130,75,order=(0.531,None,None))
    prism(k,"felt-r-front","roof","D",FELT,[(-200,1461),(0,1580),(0,1600),(-200,1481)],75,180,order=(0.531,None,None))
    disc(k,"log-a","fill-logs","W",WOOD,-60,85,644,-230,98,"f","body")
    disc(k,"log-b","fill-logs","W",WOOD,-60,85,640,-38,92,"f","body")
    disc(k,"log-a-hole","fill-logs","K",WOOD,85,95,644,-230,28)
    disc(k,"log-b-hole","fill-logs","K",WOOD,85,95,640,-38,28)
    slab(k,"block","fill-block","W",WOOD,-60,85,788,1002,-325,54,"f")
    for i,z in enumerate((-250,-135,-20)):
        disc(k,f"block-hole-{i+1}","fill-block","K",WOOD,85,95,895,z,30)
    slab(k,"brick-stack","fill-bricks","W",CLAY,-35,85,540,862,96,328,"f")
    for i,(z,y) in enumerate(((156,625),(268,625),(156,777),(268,777))):
        slab(k,f"brick-hole-{i+1}","fill-bricks","K",CLAY,85,95,y-32,y+32,z-30,z+30,"f","texture")
    bar(k,"reed-bundle","reed-box","K",REED,-60,76,898,1070,100,324)
    bar(k,"case-l","reed-box","W",OLD,-80,80,1070,1180,294,324)
    bar(k,"case-r","reed-box","W",OLD,-80,80,1070,1180,100,130)
    bar(k,"case-top","reed-box","W",OLD,-80,80,1180,1210,100,324)
    for i,(z,y) in enumerate(((158,980),(256,980))):
        disc(k,f"reed-{i+1}","reed-box","W",REED,76,86,y,z,36)
    part(k,"cone-rest","fill-cones","W","y",CONE,[(20,1036,-150,44,60),(20,1070,-150,48,75),(20,1112,-150,20,28)],2,"f")
    bar(k,"guard-top","guard","K",OLD,100,130,1200,1235,-330,330)
    bar(k,"guard-bottom","guard","K",OLD,100,130,515,545,-330,330)
    bar(k,"guard-stile-l","guard","K",OLD,100,130,545,1200,300,330)
    bar(k,"guard-stile-r","guard","K",OLD,100,130,545,1200,-330,-300)
    for id,ink,a,b in (("upright-1","K",(545,-135),(1036,-135)),("upright-2","K",(545,212),(862,212)),("cross-1","K",(700,-300),(700,300)),("cross-2","K",(950,-300),(950,56)),("cross-3","W",(1043,100),(1043,300))):
        pale(k,"mesh-"+id,ink,(112,*a),(112,*b),10,10)
    pale(k,"curl","W",(112,1200,-240),(118,1120,-266),12,5)
def sign(k):
    for n,s in (("l",1),("r",-1)):
        z=405*s
        slab(k,"pad-"+n,"footing-"+n,"K",PAD,-150,150,0,100,z-150,z+150)
        prism(k,"post-"+n,"post-"+n,"K",OLD,[(355*s,100),(450*s,100),(450*s,1255),(355*s,1310)],-50,50,"ef")
    prism(k,"house","cabinet","W",OLD,[(-355,500),(355,500),(355,1284),(0,1495),(-355,1284)],-100,60,"ef")
    slab(k,"wood-field","fill-logs","W",WOOD,60,100,500,1000,-355,75,"f")
    slab(k,"cone-field","fill-cones","K",CONE,60,100,1000,1230,-355,75,"f")
    slab(k,"brick-field","fill-bricks","K",CLAY,60,100,500,870,75,355,"f")
    bar(k,"reed-field","reed-box","W",REED,0,100,870,1230,75,355)
    prism(k,"roof-l","roof","K",FELT,[(530,1180),(0,1495),(0,1600),(530,1285)],-130,180)
    prism(k,"roof-r","roof","W",FELT,[(-530,1180),(0,1495),(0,1600),(-530,1285)],-130,180)
def figure(k,s):
    {"50":fine,"100":medium,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
