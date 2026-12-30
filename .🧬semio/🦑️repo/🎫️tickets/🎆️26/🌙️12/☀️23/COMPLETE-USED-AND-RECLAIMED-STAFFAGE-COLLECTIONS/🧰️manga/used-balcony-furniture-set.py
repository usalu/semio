"""🪴️ A folding balcony set in three scissors: white weathered boards on black inner legs, a white outer leg crossing a black one in every X, one toned oiled board in the table and one in the back of chair B, a splintered corner, a flowerpot ring and black rust running from the bolts."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-balcony-furniture-set"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["hardwood-weathered","hardwood-oiled","steel-galvanised"]
NOTES=text("A folding balcony table and two folding chairs lean as three thin packs against the wall: white weathered boards, white outer legs crossing black inner legs, one toned replacement board in the table and one in the back of chair B, a splintered table corner, a flowerpot ring and black rust below the bolts.","Ein Balkonklapptisch und zwei Klappstühle lehnen als drei dünne Pakete an der Wand: weiße verwitterte Bretter, weiße Außenbeine über schwarzen Innenbeinen, ein getöntes Ersatzbrett im Tisch und eines in der Lehne von Stuhl B, eine abgesplitterte Tischecke, ein Blumentopfring und schwarzer Rost unter den Bolzen.")
DECISIONS=bilingual_decisions([
["Every board stands alone: six table slats, five seat slats and two back slats per chair in white, the two oiled replacements in light tone; the outer frame of each scissor is white, the inner one black, so each X is a white stroke over a black one; black cleats, seat rails and notched rack; a splintered far corner, a black flowerpot ring, four tapered checks, black bolt heads each with a broken rust run, a black wedge of shade under the table top on the white legs.","Jedes Brett steht für sich: sechs Tischlatten, je Stuhl fünf Sitz- und zwei Lehnenlatten in Weiß, die zwei geölten Ersatzbretter hell getönt; der äußere Rahmen jeder Schere ist weiß, der innere schwarz, jedes X also ein weißer Strich über einem schwarzen; schwarze Einschubleisten, Sitzleisten und gekerbte Raste; eine abgesplitterte äußere Ecke, ein schwarzer Blumentopfring, vier spitze Risse, schwarze Bolzenköpfe mit je einer unterbrochenen Rostspur, ein schwarzer Schattenkeil unter der Tischplatte auf den weißen Beinen."],
["The outer frames stay white and the inner ones black at their true section, parted by a fine line; table top and seats are one white slab each with 20 mm black joints, the seat on a black under plate; the toned boards in table and back of chair B, the broken corner cut straight, a plain black rack.","Die äußeren Rahmen bleiben weiß, die inneren schwarz in wahrem Querschnitt, getrennt durch eine feine Linie; Tischplatte und Sitze sind je eine weiße Platte mit schwarzen Fugen von 20 mm, der Sitz auf schwarzer Unterplatte; die getönten Bretter in Tisch und Lehne von Stuhl B, die abgebrochene Ecke gerade geschnitten, eine schlichte schwarze Raste."],
["Three white slabs and two white back boards on black strokes; the replacement board of the table is one band in light tone, the one in the back of chair B is merged.","Drei weiße Platten und zwei weiße Lehnenbretter auf schwarzen Strichen; das Ersatzbrett des Tischs ist ein hell getöntes Band, das in der Lehne von Stuhl B ist eingeschmolzen."],
["A sign: a white table slab and two white seats on black crossed legs, each chair with a black board as its back.","Ein Zeichen: eine weiße Tischplatte und zwei weiße Sitze auf schwarzen gekreuzten Beinen, jeder Stuhl mit einem schwarzen Brett als Lehne."]],
["True table of 600 by 600 by 740 mm and chairs of 400 mm width; legs 20 by 35 mm, rear chair legs 20 by 28 mm; at 1:200 back boards and rails are 30 mm thick, at 1:500 the legs are widened to 72 by 40 mm.","Wahrer Tisch von 600 mal 600 mal 740 mm und Stühle von 400 mm Breite; Beine 20 mal 35 mm, hintere Stuhlbeine 20 mal 28 mm; in 1:200 sind Lehnenbretter und Stege 30 mm dick, in 1:500 die Beine auf 72 mal 40 mm verbreitert."],
["Seat pins and their grooves, wood grain; from 1:100 on bolts, rust, ring, checks, shade and the notch of the rack; from 1:200 on joints, cleats, rack, the broken corner and the rails of the inner frames; at 1:500 all rails, dowel and the replacement boards.","Sitzstifte und ihre Nuten, Holzmaserung; ab 1:100 Bolzen, Rost, Ring, Risse, Schatten und die Kerbe der Raste; ab 1:200 Fugen, Einschubleisten, Raste, die abgebrochene Ecke und die Stege der inneren Rahmen; in 1:500 alle Stege, Rundholz und die Ersatzbretter."])
VOLUME_DECISIONS=DECISIONS
SIDES=(("l",1),("r",-1))
CHAIRS=(("chair-b",-1),("chair-a",1))
PACKS={"chair-b":(0,.98769,.15643),"chair-a":(1,.98325,.18224),"table":(2,.97815,.20791)}
def depth(k,bone,points,r=0.0):
    """📏️ The paint order in the stored stack: nearest to the right in the elevation; in front and plan pack before pack, chair B, chair A, table, and within a pack along its own normal (order, ahead, up)."""
    pack,ahead,up=PACKS[bone.rsplit("-",1)[0]]
    over=pack+max(p[0]*ahead+(p[1]-k.lift[1])*up for p in points)+r
    return (max(-p[2] for p in points)+r,over,over)
def board(k,id,bone,ink,slot,rows,e=12,roles="body body body",m=1):
    """🪵️ A board in the frame of its bone in millimetres, rows of (along, off the face, left, half thickness, half width); one role per view, `m` = -1 mirrors chair B."""
    rows=[(u/1000,m*v/1000,w/1000,a/1000,b/1000) for u,v,w,a,b in rows]
    near=depth(k,bone,[k.W(bone,(u,v+i*a,w+j*b)) for u,v,w,a,b in rows for i in (-1,1) for j in (-1,1)])
    roles=roles.split()
    if k.m:
        k.limb(id,bone,SWATCH[ink],rows,e=e,role="texture" if roles[1]=="texture" else "body",material=M[slot])
        return
    for i,role in enumerate(roles):
        k.limb(id,bone,SWATCH[ink],rows,e=e,z=tuple(near[j] if j==i else None for j in range(3)),role=role,material=M[slot])
def rod(k,id,bone,ink,slot,a,b,r,t=None,role="body",m=1):
    """🖌️ A round bar, a bead or a tapered stroke between two points in the frame of its bone in millimetres."""
    t=r if t is None else t
    a,b=[(p[0]/1000,m*p[1]/1000,p[2]/1000) for p in (a,b)]
    k.cone(id,bone,SWATCH[ink],a,b,r/1000,t/1000,z=depth(k,bone,[k.W(bone,a),k.W(bone,b)],max(r,t)/1000),role=role,local=True,material=M[slot])
def table_50(k):
    board(k,"table-slat-0","table-top","W",0,[(425,-26.5,0,7.5,300),(470,-26.5,0,7.5,300),(476,-26.5,-10,7.5,290),(494,-26.5,-8,7.5,292),(504,-26.5,-20,7.5,280),(520,-26.5,-19,7.5,281)])
    for i,u in ((1,324),(2,223),(4,21),(5,-80)):
        board(k,f"table-slat-{i}","table-top","W",0,[(u,-26.5,0,7.5,300),(u+95,-26.5,0,7.5,300)])
    board(k,"table-slat-3","table-top","L",1,[(122,-25.5,0,6.5,300),(217,-25.5,0,6.5,300)])
    board(k,"table-rack","table-top","K",0,[(240,-4,0,15,20),(260,5.5,0,24.5,20),(402,5.5,0,24.5,20),(410,-5,0,14,20),(430,-5,0,14,20),(438,5.5,0,24.5,20),(470,5.5,0,24.5,20)])
    for a,(u,w,to,r) in enumerate(((359,298,176,4.5),(66,-298,-138,5),(-22,298,214,4))):
        rod(k,f"table-check-{a+1}","table-top","K",0,(u,-32.5,w),(u+6,-32.5,to),r,0,role="texture")
    ring=[(200+57*math.cos(math.radians(a)),-31,92+57*math.sin(math.radians(a))) for a in (24,52,80,108,136,164,192,220,248,276,304,326)]
    for i,(a,b) in enumerate(zip(ring,ring[1:])):
        rod(k,f"table-ring-{i+1}","table-top","K",0,a,b,6,6 if i<10 else 3,role="texture")
    board(k,"table-rail-c","table-legs","W",0,[(100,27.5,0,10,260),(135,27.5,0,10,260)])
    board(k,"table-rail-d","table-cross","K",0,[(-362,0,0,10,219),(-327,0,0,10,219)])
    rod(k,"table-dowel","table-cross","K",0,(366.6,0,-222),(366.6,0,222),12.5)
    for side,z in SIDES:
        board(k,f"table-cleat-{side}","table-top","K",0,[(-60,-12,z*275,7,14),(-50,-8,z*275,11,14),(490,-8,z*275,11,14),(500,-12,z*275,7,14)])
        board(k,f"table-leg-c-{side}","table-legs","W",0,[(-11.6,16.5,z*250,1,10),(11.6,0,z*250,17.5,10),(848,0,z*250,17.5,10),(860.5,0,z*250,12.4,10),(865.6,0,z*250,3,10)])
        board(k,f"table-leg-d-{side}","table-cross","K",0,[(-463.7,-16.5,z*229,1,10),(-440.7,0,z*229,17.5,10),(366.6,0,z*229,17.5,10),(379,0,z*229,12.4,10),(384.1,0,z*229,3,10)])
        board(k,f"table-shade-{side}","table-legs","K",0,[(700,14.5,z*260.5,1.5,1),(764,8,z*260.5,8.5,1),(846,0,z*260.5,16.5,1)],roles="texture texture texture")
        rod(k,f"table-bolt-x-{side}","table-legs","K",2,(453.8,0,z*257),(453.8,0,z*260),9,role="texture")
        rod(k,f"table-bolt-hinge-{side}","table-top","W",2,(0,-1,z*284),(0,-1,z*286),7,role="texture")
        rod(k,f"table-rust-{side}","table-legs","K",2,(434,0,z*259),(362,2,z*259),5.5,1.5,role="texture")
        rod(k,f"table-rust-low-{side}","table-legs","K",2,(344,-2,z*259),(304,-1,z*259),4,0,role="texture")
def chair_50(k,c,m):
    back,legs,seat=c+"-back",c+"-legs",c+"-seat"
    board(k,c+"-back-slat-0",back,"L" if m<0 else "W",1 if m<0 else 0,[(895.6,0,0,6,180),(940.6,0,0,6,180)])
    board(k,c+"-back-slat-1",back,"W",0,[(835.6,0,0,6,180),(880.6,0,0,6,180)])
    board(k,c+"-front-rail",back,"W",0,[(90,-25,0,7.5,200),(125,-25,0,7.5,200)],m=m)
    board(k,c+"-rear-rail",legs,"K",0,[(-357.6,0,0,10,159),(-329.6,0,0,10,159)])
    for j,u in enumerate((-45,29,103,177,251)):
        board(k,f"{c}-seat-slat-{j}",seat,"W",0,[(u,-18,0,6,158),(u+64,-18,0,6,158)],roles="detail detail body",m=m)
    for side,z in SIDES:
        board(k,f"{c}-stile-{side}",back,"W",0,[(-9.3,-16.5,z*190,1,10),(9.3,0,z*190,17.5,10),(950.6,0,z*190,17.5,10),(963,0,z*190,12.4,10),(968,0,z*190,3,10)],m=m)
        board(k,f"{c}-leg-{side}",legs,"K",0,[(-461.7,13,z*169,1,10),(-433.4,0,z*169,14,10),(157,0,z*169,14,10),(167,0,z*169,10,10),(171,0,z*169,3,10)],m=m)
        board(k,f"{c}-seat-rail-{side}",seat,"K",0,[(-40,0,z*148,12,10),(312,0,z*148,12,10)],m=m)
        rod(k,f"{c}-bolt-x-{side}",back,"K",2,(356,0,z*197),(356,0,z*200),9,role="texture")
        rod(k,f"{c}-rust-{side}",back,"K",2,(337,0,z*199),(276,-2 if m>0 else 3,z*199),5.5,1.5,role="texture",m=m)
        rod(k,f"{c}-rust-low-{side}",back,"K",2,(259,1,z*199),(224,1,z*199),4,0,role="texture",m=m)
    if m>0:
        rod(k,"chair-a-check",seat,"K",0,(134,-22.5,-156),(140,-22.5,-18),4.5,0,role="texture")
def table_100(k):
    board(k,"table-slab","table-top","W",0,[(-80,-26.5,0,7.5,300),(476,-26.5,0,7.5,300),(520,-26.5,-22,7.5,278)],roles="detail body body")
    board(k,"table-fresh","table-top","L",1,[(122,-26.5,0,9,297),(217,-26.5,0,9,297)],roles="texture texture texture")
    for i,u in enumerate((18,119,220,321,422)):
        board(k,f"table-joint-{i+1}","table-top","K",0,[(u-10,-35.5,0,1.5,297),(u+10,-35.5,0,1.5,297)],roles="texture texture texture")
        board(k,f"table-joint-under-{i+1}","table-top","K",0,[(u-10,-17.5,0,1.5,297),(u+10,-17.5,0,1.5,297)],roles="texture texture texture")
    board(k,"table-rack","table-top","K",0,[(240,-4,0,15,20),(262,5.5,0,24.5,20),(470,5.5,0,24.5,20)],roles="detail detail detail")
    board(k,"table-rail-c","table-legs","W",0,[(100,27.5,0,10,260),(135,27.5,0,10,260)],roles="detail detail detail")
    board(k,"table-rail-d","table-cross","K",0,[(-362,0,0,10,219),(-327,0,0,10,219)],roles="detail detail detail")
    rod(k,"table-dowel","table-cross","K",0,(366.6,0,-222),(366.6,0,222),12.5,role="detail")
    for side,z in SIDES:
        board(k,f"table-cleat-{side}","table-top","K",0,[(-60,-8,z*275,11,14),(500,-8,z*275,11,14)],roles="detail detail detail")
        board(k,f"table-leg-c-{side}","table-legs","W",0,[(-11.6,16.5,z*250,1,10),(11.6,0,z*250,17.5,10),(850,0,z*250,17.5,10),(865,0,z*250,8,10)],roles="detail detail detail")
        board(k,f"table-leg-d-{side}","table-cross","K",0,[(-463.7,-16.5,z*229,1,10),(-440.7,0,z*229,17.5,10),(368,0,z*229,17.5,10),(384,0,z*229,8,10)],roles="detail detail detail")
def chair_100(k,c,m):
    back,legs,seat=c+"-back",c+"-legs",c+"-seat"
    board(k,c+"-back-panel",back,"W",0,[(835.6,0,0,7.5,180),(940.6,0,0,7.5,180)],roles="detail body body")
    if m<0:
        board(k,c+"-back-fresh",back,"L",1,[(898,0,0,10.5,177),(938,0,0,10.5,177)],roles="texture texture texture")
    board(k,c+"-back-joint",back,"K",0,[(878,0,0,12,177),(898,0,0,12,177)],roles="texture texture texture")
    board(k,c+"-front-rail",back,"W",0,[(90,-25,0,7.5,200),(125,-25,0,7.5,200)],roles="detail detail detail",m=m)
    board(k,c+"-rear-rail",legs,"K",0,[(-357.6,0,0,10,159),(-329.6,0,0,10,159)],roles="detail detail detail")
    board(k,c+"-seat-slab",seat,"W",0,[(-45,-15,0,9,158),(315,-15,0,9,158)],roles="detail detail body",m=m)
    board(k,c+"-seat-under",seat,"K",0,[(-38,3,0,9,157),(312,3,0,9,157)],roles="texture texture texture",m=m)
    for j,u in enumerate((24,98,172,246)):
        board(k,f"{c}-seat-joint-{j+1}",seat,"K",0,[(u-10,-25.5,0,1.5,155),(u+10,-25.5,0,1.5,155)],roles="texture texture texture",m=m)
    for side,z in SIDES:
        board(k,f"{c}-stile-{side}",back,"W",0,[(-9.3,-16.5,z*190,1,10),(9.3,0,z*190,17.5,10),(952,0,z*190,17.5,10),(967,0,z*190,8,10)],roles="detail detail detail",m=m)
        board(k,f"{c}-leg-{side}",legs,"K",0,[(-461.7,13,z*169,1,10),(-433.4,0,z*169,14,10),(158,0,z*169,14,10),(171,0,z*169,6,10)],roles="detail detail detail",m=m)
def table_200(k):
    board(k,"table-slab","table-top","W",0,[(-80,-15.5,0,18.5,300),(520,-15.5,0,18.5,300)],roles="detail body body")
    board(k,"table-fresh","table-top","L",1,[(122,-15.5,0,26,294),(217,-15.5,0,26,294)],roles="texture texture texture")
    board(k,"table-rail-c","table-legs","K",0,[(98,32.5,0,15,260),(138,32.5,0,15,260)],roles="texture texture texture")
    rod(k,"table-dowel","table-cross","K",0,(366.6,0,-222),(366.6,0,222),15)
    for side,z in SIDES:
        board(k,f"table-leg-c-{side}","table-legs","K",0,[(-11.6,16.5,z*250,1,10),(11.6,0,z*250,17.5,10),(865,0,z*250,17.5,10)],roles="detail detail detail")
        board(k,f"table-leg-d-{side}","table-cross","K",0,[(-463.7,-16.5,z*229,1,10),(-440.7,0,z*229,17.5,10),(384,0,z*229,17.5,10)],roles="detail detail detail")
def chair_200(k,c,m):
    back,legs,seat=c+"-back",c+"-legs",c+"-seat"
    board(k,c+"-back-panel",back,"W",0,[(835,0,0,15,180),(941,0,0,15,180)],roles="detail body body")
    board(k,c+"-front-rail",back,"K",0,[(88,-32.5,0,15,200),(128,-32.5,0,15,200)],roles="texture texture texture",m=m)
    board(k,c+"-seat-slab",seat,"W",0,[(-45,-6,0,18,158),(315,-6,0,18,158)],roles="detail detail body",m=m)
    for side,z in SIDES:
        board(k,f"{c}-stile-{side}",back,"K",0,[(-9.3,-16.5,z*190,1,10),(9.3,0,z*190,17.5,10),(967,0,z*190,17.5,10)],roles="detail detail detail",m=m)
        board(k,f"{c}-leg-{side}",legs,"K",0,[(-461.7,13,z*169,1,10),(-433.4,0,z*169,14,10),(171,0,z*169,14,10)],roles="detail detail detail",m=m)
def table_500(k):
    board(k,"table-slab","table-top","W",0,[(-80,-17.5,0,22.5,300),(520,-17.5,0,22.5,300)],roles="detail detail detail")
    for side,z in SIDES:
        board(k,f"table-leg-c-{side}","table-legs","K",0,[(-11.6,18.75,z*252,1.25,36),(13.3,0,z*252,20,36),(866,0,z*252,20,36)],roles="texture texture texture")
        board(k,f"table-leg-d-{side}","table-cross","K",0,[(-463.5,-18.75,z*250,1.25,34),(-439.3,0,z*250,20,34),(384,0,z*250,20,34)],roles="texture texture texture")
def chair_500(k,c,m):
    back,legs,seat=c+"-back",c+"-legs",c+"-seat"
    board(k,c+"-back-panel",back,"K",0,[(835,0,0,20,200),(968,0,0,20,200)],roles="texture texture texture")
    board(k,c+"-seat-slab",seat,"W",0,[(-45,-6,0,22,158),(315,-6,0,22,158)],roles="detail detail detail",m=m)
    for side,z in SIDES:
        board(k,f"{c}-stile-{side}",back,"K",0,[(-9.3,-18.75,z*164,1.25,36),(10.6,0,z*164,20,36),(850,0,z*164,20,36)],roles="texture texture texture",m=m)
        board(k,f"{c}-leg-{side}",legs,"K",0,[(-461.7,17,z*162,3,34),(-427.3,0,z*162,20,34),(171,0,z*162,20,34)],roles="texture texture texture",m=m)
def figure(k,s):
    table,chair={"50":(table_50,chair_50),"100":(table_100,chair_100),"200":(table_200,chair_200),"500":(table_500,chair_500)}[s]
    for c,m in CHAIRS:
        chair(k,c,m)
    table(k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
