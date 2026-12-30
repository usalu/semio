"""🧯 Three used fire dampers, two below and one across the joint on battens: white casings round a black throat with the white fire blade in it, a black drive on every right side, toned mortar shards, and the white block wall with its mortared opening beside the pallet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-fire-dampers"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["galvanised-steel","calcium-silicate","actuator-housing","mortar","aerated-concrete","softwood","cable-sheath","brass","sealing-tape","aluminium"]
STACK=((1,80,174),(2,620,174),(3,350,574))
NOTES=text("Three used fire dampers, two below and one across the joint on battens: white casings round a black throat with the white fire blade in it, a black drive on every right side, toned mortar shards, and the white block wall with its mortared opening beside the pallet.","Drei gebrauchte Brandschutzklappen, zwei unten und eine auf Latten über der Fuge: weiße Gehäuse um einen schwarzen Schlund mit dem weißen Klappenblatt darin, ein schwarzer Antrieb an jeder rechten Seite, getönte Mörtelscherben und daneben die weiße Blockwand mit ihrer vermörtelten Öffnung.")
DECISIONS=bilingual_decisions([
["White hollow casings with 36 mm flange frames, a black lined throat on a toned floor and the white blade standing in it with soot strokes; the black drive with white hub and glint, the toned release box, its white probe and black fusible link; toned mortar shards with black pits, different on every damper; black tape rests on two flanges, cut cable stubs, blank type plates, black shadows under the battens; the fork-bitten pallet block; a wall of nine blocks with a toned mortar ring.","Weiße hohle Gehäuse mit 36-mm-Flanschrahmen, ein schwarz ausgekleideter Schlund auf getöntem Boden und darin das weiße Klappenblatt mit Rußstrichen; der schwarze Antrieb mit weißer Nabe und Glanzstrich, der getönte Auslösekasten, sein weißer Fühler und das schwarze Schmelzlot; getönte Mörtelscherben mit schwarzen Poren, an jeder Klappe andere; schwarze Dichtbandreste an zwei Flanschen, gekappte Kabelstummel, leere Typenschilder, schwarze Schatten unter den Latten; der vom Stapler angebissene Palettenklotz; eine Wand aus neun Steinen mit getöntem Mörtelring."],
["Hollow casings with 45 mm frames and the white blade in the black throat with one soot stroke, black drive with white hub, toned release box; one mortar shard per face with two pits, one tape rest on two flanges; black battens and skids, one white deck; the wall in four pieces with its toned ring.","Hohle Gehäuse mit 45-mm-Rahmen und dem weißen Blatt im schwarzen Schlund mit einem Rußstrich, schwarzer Antrieb mit weißer Nabe, getönter Auslösekasten; je Fläche eine Mörtelscherbe mit zwei Poren, ein Dichtbandrest an zwei Flanschen; schwarze Latten und Kufen, eine weiße Deckplatte; die Wand in vier Teilen mit getöntem Ring."],
["Hollow casings with 60 mm frames, a white blade in a black throat, one black drive block each, black battens and pallet legs; one tapered stroke on each lower casing stands for the mortar edge; the wall white with a black edge on its end face and a black mortar ring round its opening.","Hohle Gehäuse mit 60-mm-Rahmen, ein weißes Blatt im schwarzen Schlund, je ein schwarzer Antriebsblock, schwarze Latten und Palettenfüße; ein Strich auf jedem unteren Gehäuse steht für die Mörtelkante; die Wand weiß mit schwarzer Kante an der Stirnseite und schwarzem Mörtelring um ihre Öffnung."],
["A sign: three white boxes, two and one, each with a black throat, a white blade and a black drive, on a white pallet slab and a black batten line; the white wall with a black mortar ring round its opening.","Ein Zeichen: drei weiße Kästen, zwei und einer, jeder mit schwarzem Schlund, weißem Blatt und schwarzem Antrieb, auf weißer Palettenplatte und schwarzer Lattenlinie; die weiße Wand mit schwarzem Mörtelring um ihre Öffnung."]],
["True casings, stack, pallet and wall. The blade is drawn 50 mm smaller at 1:50 and up to 150 mm smaller at 1:500, so that a black gap parts it from the frame; the frames grow from 36 to 45, 60 and 75 mm and the sheet is 6 to 75 mm thick. The duct is open from end to end: with the blade turned one sees through the casing, and the black ring between frame and blade is the lined throat. The mortar ring of the wall opening is 50 mm and drawn black with 60 mm at 1:200 and 100 mm at 1:500.","Wahre Gehäuse, Stapel, Palette und Wand. Das Blatt ist bei 1:50 um 50 mm und bei 1:500 um bis zu 150 mm kleiner gezeichnet, damit ein schwarzer Spalt es vom Rahmen trennt; die Rahmen wachsen von 36 auf 45, 60 und 75 mm, und das Blech ist 6 bis 75 mm dick. Der Kanal ist durchgehend offen: bei gedrehtem Blatt sieht man durch das Gehäuse, und der schwarze Ring zwischen Rahmen und Blatt ist der ausgekleidete Schlund. Der Mörtelring der Wandöffnung misst 50 mm und ist bei 1:200 mit 60 mm und bei 1:500 mit 100 mm schwarz gezeichnet."],
["Blade stops and axle, slot row of the thermal break, screws; from 1:100 on fusible link, type plate, cable stub and bearings; from 1:200 on release box, probe, mortar shards, tape and soot; at 1:500 the mortar edge.","Blattanschläge und Achse, Schlitzreihe der thermischen Trennung, Schrauben; ab 1:100 Schmelzlot, Typenschild, Kabelstummel und Lager; ab 1:200 Auslösekasten, Fühler, Mörtelscherben, Dichtband und Ruß; bei 1:500 die Mörtelkante."])
VOLUME_DECISIONS=DECISIONS
def order(bone,el,fr,pl):
    """🪜 The upper damper is painted at the depth of its place in the wall opening; at rest nothing overlaps it there."""
    return (el-1.0,fr+.6,pl) if bone.endswith("-3") else (el,fr,pl)
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body",lift=0):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right; `lift` brings a part in the throat before the frame in the front view."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=order(bone,reach(2,-1),lift/1000 or reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture",lift=0):
    """🖌️ As the library stroke, with the same depths."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=order(bone,max(r-a[2],t-b[2]),lift/1000 or max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def clockwise(points):
    """🔁 The ring in the turning sense the body builder expects."""
    area=sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def rect(a,b):
    return [(a[0],b[0]),(a[1],b[0]),(a[1],b[1]),(a[0],b[1])]
def flat(k,view,id,bone,ink,points,depth,role="body"):
    """📄 One polygon in millimetres on the sheet of one view."""
    z=order(bone,*[depth/1000]*3)[("el","fr","pl").index(view)]
    getattr(k,view)(id,bone,P(metres(points)),SWATCH[ink],role=role,z=z)
def solid(k,id,bone,ink,slot,plane,points,start,end,hole=None,role="body"):
    """🔪 One extrusion in millimetres, in the body only: `side` (x, y), `front` (y, z), `top` (z, x)."""
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],plane,clockwise(metres(points)),start/1000,end/1000,material=M[slot],role=role,**({"holes":[clockwise(metres(hole))]} if hole else {}))
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans, with its rectangle in every view."""
    k.box(id,bone,SWATCH[ink],tuple(sum(v)/2000 for v in (x,y,z)),tuple((v[1]-v[0])/1000 for v in (x,y,z)),material=M[slot],role=role)
    flat(k,"el",id,bone,ink,rect(x,y),-z[0],role)
    flat(k,"fr",id,bone,ink,rect(z,y),x[1],role)
    flat(k,"pl",id,bone,ink,rect(x,z),y[1],role)
def ring(outer,inner,slit=.4):
    """⭕ A frame as one outline of square corners from its outer and inner spans (z, y): round the outside, in through a hair slit below the shaded lower corner of the opening, back round the opening."""
    (a,b),(c,d)=outer
    (e,f),(g,h)=inner
    return [(f,c),(b,c),(b,d),(a,d),(a,c),(f-slit,c),(f-slit,g),(e,g),(e,h),(f,h)]
def opening(k,ring_y,ring_z,hole_y=(550,850),hole_z=(800,1200)):
    """🕳️ The mortar ring of the wall opening as one black frame through the wall; the opening itself stays empty."""
    solid(k,"wall-mortar","wall","K",3,"front",rect(ring_y,ring_z),920,1120,hole=rect(hole_y,hole_z))
    flat(k,"fr","wall-mortar","wall","K",ring((ring_z,ring_y),(hole_z,hole_y)),1120)
def span(points,i):
    return (min(p[i] for p in points),max(p[i] for p in points))
def side_shard(k,id,bone,ink,points,z):
    """🪨 A mortar shard on a side of the casing from its outline (x, y)."""
    solid(k,id,bone,ink,3,"side",points,*z)
    flat(k,"el",id,bone,ink,points,-z[0])
    flat(k,"fr",id,bone,ink,rect(z,span(points,1)),span(points,0)[1])
    flat(k,"pl",id,bone,ink,rect(span(points,0),z),span(points,1)[1])
def top_shard(k,id,bone,ink,points,y):
    """🪨 A mortar shard on top of the casing from its outline (x, z)."""
    solid(k,id,bone,ink,3,"top",[(b,a) for a,b in points],*y)
    flat(k,"el",id,bone,ink,rect(span(points,0),y),-span(points,1)[0])
    flat(k,"fr",id,bone,ink,rect(span(points,1),y),span(points,0)[1])
    flat(k,"pl",id,bone,ink,points,y[1])
def casing(k,n,x,y,depth,hole_y,hole_z,inner_y,inner_z,skin,leaf,outer=((-30,330),(-230,230)),length=(0,500),tube=((0,300),(-200,200)),far=0):
    """🔲 One hollow damper casing, open from end to end: a white tube over a black skin on a toned floor and a flange frame at each end; in the front view the frame and the black throat down to the blade outline `leaf` are rings; all spans local to the damper."""
    bone,d=f"damper-{n}",f"d{n}-"
    a,b=x+length[0],x+length[1]
    up=lambda v:(y+v[0],y+v[1])
    body=(a+depth,b-depth)
    solid(k,d+"tube",bone,"W",0,"front",rect(up(tube[0]),tube[1]),*body,hole=rect(up(inner_y),inner_z))
    flat(k,"el",d+"tube",bone,"W",rect(body,up(tube[0])),-tube[1][0])
    flat(k,"pl",d+"tube",bone,"W",rect(body,tube[1]),y+tube[0][1])
    lined=((inner_y[0]+skin,inner_y[1]-skin),(inner_z[0]+skin,inner_z[1]-skin))
    solid(k,d+"skin",bone,"K",0,"front",rect(up((inner_y[0]-1,inner_y[1]+1)),(inner_z[0]-1,inner_z[1]+1)),a+3,b-3,hole=rect(up(lined[0]),lined[1]),role="texture")
    solid(k,d+"floor",bone,"L",0,"front",rect(up((lined[0][0],lined[0][0]+skin/2)),lined[1]),a+16,b-3,role="texture")
    for end,s in (("rear",(a,a+depth)),("front",(b-depth,b))):
        solid(k,d+"frame-"+end,bone,"W",0,"front",rect(up(outer[0]),outer[1]),*s,hole=rect(up(hole_y),hole_z))
        flat(k,"el",d+"frame-"+end,bone,"W",rect(s,up(outer[0])),-outer[1][0])
        flat(k,"pl",d+"frame-"+end,bone,"W",rect(s,outer[1]),y+outer[0][1])
    flat(k,"fr",d+"frame-front",bone,"W",ring((outer[1],up(outer[0])),(hole_z,up(hole_y))),b)
    flat(k,"fr",d+"throat",bone,"K",ring((hole_z,up(hole_y)),(leaf[1],up(leaf[0]))),b+.2,"texture")
    if far:
        slab(k,d+"far",bone,"L",0,(a+depth,b-depth),up(tube[0]),(tube[1][1],tube[1][1]+far))
def blade(k,n,x,y,half_t,half_y,half_z,front):
    """🚪 The fire blade on its own bone, one block that turns about the axle in all three views."""
    profile(k,f"d{n}-blade",f"blade-{n}","W","z",M[1],f"{x+170},{y+150},{-half_z},{half_t},{half_y} {x+170},{y+150},{half_z},{half_t},{half_y}",exp=12,lift=front+.4)
def soot(k,n,id,x,front,ends):
    """🔥 A soot stroke on the front face of the blade, typed as (y, z, r) twice."""
    (a,b,r),(c,d,t)=ends
    stroke(k,f"d{n}-soot-{id}",f"blade-{n}","K",M[1],f"{x},{a},{b},{r} {x},{c},{d},{t}",lift=front+.6)
def tape(k,n,id,x,y,z,half):
    """🩹 A torn strip of sealing tape on the face of the front flange, thick at one end."""
    profile(k,f"d{n}-tape-{id}",f"damper-{n}","K","z",M[8],f"{x},{y},{z[0]},1,{half} {x},{y},{z[1]},1,{half*.55}",exp=12,role="texture")
def disc(k,id,bone,ink,slot,x,y,z,r,role="body"):
    profile(k,id,bone,ink,"z",M[slot],f"{x},{y},{z[0]},{r},{r} {x},{y},{z[1]},{r},{r}",exp=2,role=role)
def fifty(k):
    for name,z in (("right",(-400,-300)),("middle",(-72.5,72.5)),("left",(300,400))):
        slab(k,f"skid-{name}","pallet","W",5,(0,1200),(0,22),z)
        for at,x in (("rear",(0,145)),("centre",(527.5,672.5)),("front",(1055,1200))):
            if (name,at)==("right","centre"):
                bitten=[(527.5,22),(622,22),(638,46),(664,58),(672.5,100),(527.5,100)]
                solid(k,"block-right-centre","pallet","L",5,"side",bitten,*z)
                flat(k,"el","block-right-centre","pallet","L",bitten,400)
                flat(k,"fr","block-right-centre","pallet","L",rect(z,(22,100)),672.5)
                flat(k,"pl","block-right-centre","pallet","L",rect((527.5,672.5),z),100)
            else:
                slab(k,f"block-{name}-{at}","pallet","L",5,x,(22,100),z)
    for at,x in (("rear",(0,145)),("centre",(527.5,672.5)),("front",(1055,1200))):
        slab(k,f"cross-board-{at}","pallet","L",5,x,(100,122),(-400,400))
    for i,z in enumerate(((-400,-255),(-227.5,-127.5),(-72.5,72.5),(127.5,227.5),(255,400))):
        slab(k,f"deck-{i+1}","pallet","W",5,(0,1200),(122,144),z)
    stroke(k,"bite-crack-long","pallet","K",M[5],"634,48,-401,6 588,84,-401,0")
    stroke(k,"bite-crack-short","pallet","K",M[5],"628,30,-401,5 596,38,-401,0")
    stroke(k,"grain-right","pallet","K",M[5],"180,144,-330,4 690,144,-342,0")
    stroke(k,"grain-right-short","pallet","K",M[5],"1150,144,-372,4 860,144,-364,0")
    stroke(k,"grain-left","pallet","K",M[5],"1080,144,322,4 520,144,334,0")
    for name,z in (("right",(-170,-110)),("left",(110,170))):
        slab(k,f"batten-{name}","spacers","W",5,(70,1130),(504,544),z)
    stroke(k,"batten-grain","spacers","K",M[5],"1100,520,-171,4 700,528,-171,0")
    stroke(k,"batten-split","spacers","K",M[5],"72,516,-171,5 230,524,-171,0")
    for name,y,z in (("0-right",(0,250),(502,1080)),("0-left",(0,250),(1080,1500)),("1-right",(250,500),(502,830)),("1-left",(250,500),(830,1500)),("2-right",(500,750),(502,750)),("2-left",(500,750),(1250,1500)),("3-right",(750,900),(502,750)),("3-left",(750,900),(1250,1500)),("lintel",(900,1150),(502,1500))):
        slab(k,f"wall-block-{name}","wall","W",4,(920,1120),y,z)
    for i,y in enumerate(((0,250),(250,500),(500,750),(750,900),(900,1150))):
        slab(k,f"wall-end-{i}","wall","L",4,(920,1120),y,(500,502))
    for name,y,z in (("sill",(500,550),(750,1250)),("head",(850,900),(750,1250)),("right",(550,850),(750,800)),("left",(550,850),(1200,1250))):
        slab(k,f"wall-mortar-{name}","wall","L",3,(920,1120),y,z)
    for i,(a,b,c,d) in enumerate(((60,1420,128,1352),(84,1440,152,1372),(190,600,130,540),(318,1290,392,1216),(342,1312,404,1250),(1086,570,1022,634),(1062,560,1010,612),(972,1330,1040,1398),(668,1400,610,1458))):
        stroke(k,f"wall-rasp-{i+1}","wall","K",M[4],f"1121,{a},{b},5 1121,{c},{d},0")
    for i,(a,b,c,d) in enumerate(((520,905,536,930),(524,1085,540,1062),(872,1010,888,1040),(640,772,668,780),(790,1226,760,1234))):
        stroke(k,f"wall-pit-{i+1}","wall","K",M[3],f"1121,{a},{b},5 1121,{c},{d},1")
    stroke(k,"wall-top-rasp-a","wall","K",M[4],"960,1147,640,5 1070,1149,720,0")
    stroke(k,"wall-top-rasp-b","wall","K",M[4],"980,1147,1330,5 1080,1149,1400,0")
    stroke(k,"wall-crack-a","wall","K",M[4],"1121,900,1252,7 1121,968,1282,4")
    stroke(k,"wall-crack-b","wall","K",M[4],"1121,968,1282,4 1121,1040,1262,0")
    for n,x,y in STACK:
        bone,d,front=f"damper-{n}",f"d{n}-",x+500
        casing(k,n,x,y,12,(6,294),(-194,194),(6,294),(-194,194),4,((28,272),(-170,170)),far=2)
        blade(k,n,x,y,20,122,170,front)
        disc(k,d+"bearing",bone,"K",0,x+170,y+150,(-210,-199),17)
        disc(k,d+"bearing-far",bone,"K",0,x+170,y+150,(201,211),17)
        slab(k,d+"bracket",bone,"W",0,(x+360,x+480),(y+18,y+282),(-208,-200))
        slab(k,d+"drive",bone,"K",2,(x+375,x+465),(y+25,y+275),(-288,-208))
        disc(k,d+"hub",bone,"W",2,x+420,y+78,(-298,-287),22)
        stroke(k,d+"hub-slot",bone,"K",M[2],f"{x+408},{y+68},-299,4 {x+432},{y+88},-299,4")
        slab(k,d+"drive-window",bone,"W",2,(x+396,x+444),(y+172,y+236),(-290,-288),"texture")
        stroke(k,d+"drive-glint",bone,"W",M[2],f"{x+386},{y+262},-289,5 {x+386},{y+130},-289,0")
        slab(k,d+"release",bone,"L",2,(x+294,x+356),(y+190,y+272),(-240,-200))
        disc(k,d+"release-button",bone,"K",2,x+325,y+216,(-243,-239),9,"texture")
        profile(k,d+"probe",bone,"W","z",M[0],f"{x+325},{y+226},-190,8,8 {x+325},{y+226},-104,8,8",exp=2,lift=front+.8)
        profile(k,d+"link",bone,"K","y",M[7],f"{x+325},{y+208},-100,8,7 {x+325},{y+244},-100,8,7",exp=12,lift=front+1)
        slab(k,d+"plate",bone,"W",9,(x+292,x+356),(y+56,y+104),(-203,-200),"texture")
        stroke(k,d+"plate-line-a",bone,"K",M[9],f"{x+300},{y+90},-204,3 {x+346},{y+90},-204,3")
        stroke(k,d+"plate-line-b",bone,"K",M[9],f"{x+300},{y+72},-204,3 {x+330},{y+72},-204,3")
        profile(k,d+"dust",bone,"L","x",M[0],f"{x+60},{y+3},-200.5,3,1 {x+358},{y+16},-200.5,16,1",exp=12,role="texture")
    for n,ends in ((1,"498,440,-248,6 470,494,-248,5"),(2,"1040,440,-248,6 1062,498,-248,5"),(3,"770,840,-248,6 734,892,-248,5")):
        stroke(k,f"d{n}-cable",f"damper-{n}","K",M[6],ends,role="body")
    for n,x in ((1,(92,568)),(2,(632,1108))):
        profile(k,f"d{n}-batten-shadow",f"damper-{n}","K","x",M[0],f"{x[0]},468,-201,6,1 {x[0]+262},462,-201,12,1",exp=12,role="texture")
    top_shard(k,"d1-top-a","damper-1","L",[(146,-186),(238,-174),(330,-196),(352,-62),(272,-26),(214,-52),(160,-34)],(474,486))
    top_shard(k,"d1-top-b","damper-1","L",[(172,98),(262,66),(338,104),(322,186),(196,192)],(474,483))
    side_shard(k,"d1-right","damper-1","L",[(142,196),(222,184),(330,208),(340,268),(286,262),(252,290),(178,272),(150,240)],(-211,-200))
    side_shard(k,"d1-left","damper-1","W",[(156,214),(280,206),(352,290),(276,378),(182,352)],(202,213))
    top_shard(k,"d2-top","damper-2","L",[(694,-92),(776,-150),(894,-78),(898,72),(820,166),(764,118),(700,132)],(474,488))
    side_shard(k,"d2-right","damper-2","L",[(706,372),(792,352),(888,378),(896,444),(812,452),(764,436),(716,446)],(-212,-200))
    side_shard(k,"d2-left","damper-2","W",[(688,352),(780,326),(874,370),(862,452),(716,444)],(202,212))
    top_shard(k,"d3-top-a","damper-3","L",[(414,-190),(492,-180),(520,-96),(438,-64)],(874,885))
    top_shard(k,"d3-top-b","damper-3","L",[(496,-8),(612,-46),(634,104),(560,186),(528,122),(470,138)],(874,887))
    side_shard(k,"d3-right-a","damper-3","L",[(414,612),(478,600),(506,662),(470,704),(422,690)],(-210,-200))
    side_shard(k,"d3-right-b","damper-3","L",[(546,772),(622,760),(634,838),(570,862)],(-209,-200))
    side_shard(k,"d3-left","damper-3","W",[(438,604),(594,622),(614,708),(500,726),(428,674)],(202,214))
    for n,ends in ((1,("180,218,-212,5 200,226,-212,2","244,250,-212,5 262,244,-212,2","296,226,-212,5 312,240,-212,2","196,486,-150,5 218,486,-136,2","286,486,-148,5 300,486,-120,2","236,486,-84,5 258,486,-78,2","240,483,140,5 264,483,132,2")),(2,("738,400,-213,5 758,392,-213,2","812,414,-213,5 832,406,-213,2","856,428,-213,5 870,416,-213,2","744,488,-60,5 768,488,-44,2","834,488,-10,5 850,488,18,2","800,488,96,5 818,488,112,2")),(3,("442,634,-211,5 458,646,-211,2","462,676,-211,5 478,668,-211,2","578,802,-210,5 596,790,-210,2","594,838,-210,5 608,828,-210,2","456,885,-150,5 472,885,-136,2","540,887,40,5 562,887,30,2","588,887,96,5 594,887,120,2"))):
        for i,line in enumerate(ends):
            stroke(k,f"d{n}-pit-{i+1}",f"damper-{n}","K",M[3],line)
    soot(k,1,"a",271,580,((230,-90,6),(330,-20,0)))
    soot(k,2,"a",811,1120,((236,-124,7),(364,6,0)))
    soot(k,2,"b",811,1120,((222,-72,6),(306,20,0)))
    soot(k,2,"c",811,1120,((404,132,6),(330,66,0)))
    soot(k,3,"a",541,850,((632,120,7),(752,-4,0)))
    soot(k,3,"b",541,850,((630,72,6),(706,-10,0)))
    soot(k,3,"c",541,850,((812,96,6),(772,142,0)))
    tape(k,2,"high-right",1121,489,(-206,-40),6)
    tape(k,2,"high-left",1121,488,(204,74),6)
    tape(k,2,"low",1121,159,(-96,122),6)
    tape(k,3,"high",851,889,(-206,34),6)
    tape(k,3,"low",851,559,(176,-52),6)
def hundred(k):
    for name,z in (("right",(-400,-300)),("middle",(-72.5,72.5)),("left",(300,400))):
        slab(k,f"skid-{name}","pallet","K",5,(0,1200),(0,25),z)
        for at,x in (("rear",(0,145)),("centre",(527.5,672.5)),("front",(1055,1200))):
            slab(k,f"block-{name}-{at}","pallet","L",5,x,(25,95),z)
    slab(k,"deck","pallet","W",5,(0,1200),(95,144),(-400,400))
    stroke(k,"deck-joint-right","pallet","K",M[5],"6,144,-262,9 1194,144,-262,3")
    stroke(k,"deck-joint-left","pallet","K",M[5],"1194,144,262,9 6,144,262,3")
    for name,z in (("right",(-170,-110)),("left",(110,170))):
        slab(k,f"batten-{name}","spacers","K",5,(70,1130),(504,544),z)
    for name,y,z in (("foot",(0,500),(506,1500)),("right",(500,900),(506,750)),("left",(500,900),(1250,1500)),("lintel",(900,1150),(506,1500))):
        slab(k,f"wall-{name}","wall","W",4,(920,1120),y,z)
    slab(k,"wall-end","wall","L",4,(920,1120),(0,1150),(500,506))
    for name,y,z in (("sill",(500,550),(750,1250)),("head",(850,900),(750,1250)),("right",(550,850),(750,800)),("left",(550,850),(1200,1250))):
        slab(k,f"wall-mortar-{name}","wall","L",3,(920,1120),y,z)
    stroke(k,"wall-bed","wall","K",M[4],"1122,250,512,10 1122,250,1494,4")
    stroke(k,"wall-crack","wall","K",M[4],"1122,900,1262,12 1122,1050,1330,0")
    stroke(k,"wall-top-rasp","wall","K",M[4],"960,1143,1240,10 1080,1149,1340,0")
    stroke(k,"wall-rasp-a","wall","K",M[4],"1122,90,1400,10 1122,180,1310,0")
    stroke(k,"wall-rasp-b","wall","K",M[4],"1122,380,640,10 1122,460,560,0")
    for n,x,y in STACK:
        bone,d,front=f"damper-{n}",f"d{n}-",x+500
        casing(k,n,x,y,22,(15,285),(-185,185),(10,290),(-190,190),8,((42,258),(-158,158)),far=4)
        blade(k,n,x,y,22,108,158,front)
        slab(k,d+"drive",bone,"K",2,(x+372,x+468),(y+22,y+278),(-288,-200))
        disc(k,d+"hub",bone,"W",2,x+420,y+82,(-298,-287),29)
        slab(k,d+"release",bone,"L",2,(x+280,x+354),(y+190,y+274),(-242,-200))
        profile(k,d+"probe",bone,"W","z",M[0],f"{x+318},{y+216},-182,13,13 {x+318},{y+216},-96,13,13",exp=2,lift=front+.8)
    top_shard(k,"d1-top","damper-1","L",[(150,-184),(322,-190),(344,-52),(246,-14),(168,-40)],(474,489))
    side_shard(k,"d1-right","damper-1","L",[(144,192),(318,200),(332,284),(236,300),(152,264)],(-214,-200))
    side_shard(k,"d1-left","damper-1","W",[(150,212),(338,224),(320,368),(180,352)],(204,217))
    top_shard(k,"d2-top","damper-2","L",[(706,-94),(872,-84),(892,94),(800,150),(716,116)],(474,489))
    side_shard(k,"d2-right","damper-2","L",[(704,346),(876,352),(882,438),(716,440)],(-215,-200))
    side_shard(k,"d2-left","damper-2","W",[(684,342),(876,350),(860,452),(700,446)],(204,216))
    top_shard(k,"d3-top","damper-3","L",[(478,-26),(612,-50),(628,122),(540,172),(484,120)],(874,889))
    side_shard(k,"d3-right","damper-3","L",[(414,604),(512,602),(516,704),(424,712)],(-214,-200))
    side_shard(k,"d3-left","damper-3","W",[(436,604),(602,616),(610,722),(436,710)],(204,218))
    for id,n,ends in (("a",1,"196,232,-215,10 244,252,-215,3"),("b",1,"206,489,-132,10 262,489,-96,3"),("a",2,"752,392,-216,10 808,404,-216,3"),("b",2,"770,489,-20,10 818,489,36,3"),("a",3,"446,644,-215,10 484,672,-215,3"),("b",3,"524,889,30,10 572,889,72,3")):
        stroke(k,f"d{n}-pit-{id}",f"damper-{n}","K",M[3],ends)
    soot(k,1,"a",273,580,((250,-80,11),(370,30,0)))
    soot(k,2,"a",813,1120,((240,-110,11),(390,40,0)))
    soot(k,3,"a",543,850,((646,112,11),(786,-20,0)))
    tape(k,2,"low",1122,163,(-120,130),11)
    tape(k,3,"high",851.5,886,(-190,50),11)
def twohundred(k):
    for name,z in (("right",(-400,-300)),("middle",(-72.5,72.5)),("left",(300,400))):
        for at,x in (("rear",(0,145)),("centre",(527.5,672.5)),("front",(1055,1200))):
            slab(k,f"leg-{name}-{at}","pallet","K",5,x,(0,92),z)
    slab(k,"deck","pallet","W",5,(0,1200),(92,144),(-400,400))
    for name,z in (("right",(-168,-112)),("left",(112,168))):
        slab(k,f"batten-{name}","spacers","K",5,(70,1130),(504,544),z)
    for name,y,z in (("foot",(0,490),(530,1500)),("right",(490,910),(530,740)),("left",(490,910),(1260,1500)),("lintel",(910,1150),(530,1500))):
        slab(k,f"wall-{name}","wall","W",4,(920,1120),y,z)
    opening(k,(490,910),(740,1260))
    slab(k,"wall-end","wall","W",4,(920,1050),(0,1150),(500,530))
    slab(k,"wall-end-dark","wall","K",4,(1050,1120),(0,1150),(500,530))
    for n,x,y in STACK:
        bone,d,front=f"damper-{n}",f"d{n}-",x+500
        casing(k,n,x,y,32,(30,270),(-170,170),(18,282),(-182,182),12,((62,238),(-138,138)))
        blade(k,n,x,y,28,88,138,front)
        slab(k,d+"drive",bone,"K",2,(x+348,x+462),(y+20,y+280),(-292,-200))
    stroke(k,"d1-mortar-edge","damper-1","K",M[3],"146,232,-203,20 340,330,-203,5")
    stroke(k,"d2-mortar-edge","damper-2","K",M[3],"686,404,-203,20 880,312,-203,5")
def fivehundred(k):
    slab(k,"pallet-block","pallet","W",5,(0,1200),(0,144),(-400,400))
    slab(k,"batten-line","spacers","K",5,(70,1130),(503,555),(-85,85))
    for name,y,z in (("foot",(0,450),(500,1500)),("right",(450,950),(500,700)),("left",(450,950),(1300,1500)),("lintel",(950,1150),(500,1500))):
        slab(k,f"wall-{name}","wall","W",4,(920,1120),y,z)
    opening(k,(450,950),(700,1300))
    for n,x,y in STACK:
        bone,d,front=f"damper-{n}",f"d{n}-",x+500
        bottom=-20 if n==3 else -30
        outer=((bottom,330),(-230,230))
        mouth=((45,255),(-155,155))
        a,b={1:(0,518),2:(-18,500),3:(0,500)}[n]
        solid(k,d+"box",bone,"W",0,"front",rect((y+bottom,y+330),outer[1]),x+a,x+b,hole=rect((y+45,y+255),mouth[1]))
        flat(k,"el",d+"box",bone,"W",rect((x+a,x+b),(y+bottom,y+330)),230)
        flat(k,"pl",d+"box",bone,"W",rect((x+a,x+b),outer[1]),y+330)
        flat(k,"fr",d+"box",bone,"W",ring((outer[1],(y+bottom,y+330)),(mouth[1],(y+45,y+255))),x+b)
        solid(k,d+"skin",bone,"K",0,"front",rect((y+44,y+256),(-156,156)),x+a+6,x+b-6,hole=rect((y+60,y+240),(-140,140)),role="texture")
        flat(k,"fr",d+"throat",bone,"K",ring((mouth[1],(y+45,y+255)),((-122,122),(y+78,y+222))),x+b+.2,"texture")
        blade(k,n,x,y,37.5,72,122,x+b)
        slab(k,d+"drive",bone,"K",2,(x+290,x+470),(y+20,y+280),(-305,-230))
def figure(k,s):
    {"50":fifty,"100":hundred,"200":twohundred,"500":fivehundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
