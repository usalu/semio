"""☀️ Six flat black panes with thin white rims stand on edge like sheets in a glazier's rack inside a rough timber cage; a white fence rail crosses the glass, a toned brace crosses the ends, and the front pane is fogged in its lower corner."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-solar-collector-pallet"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["softwood","anodised-aluminium","aluminium-sheet","selective-absorber","solar-glass","copper"]
NOTES=text("Six flat black panes with thin white rims stand on edge like sheets in a glazier's rack inside a rough timber cage; a white fence rail crosses the glass, a toned brace crosses the ends, and the front pane is fogged in its lower corner.","Sechs flache schwarze Scheiben mit schmalen weißen Rahmen stehen hochkant wie Tafeln in einem Glasergestell in einem rauen Holzkäfig; ein weißer Riegel kreuzt das Glas, eine getönte Strebe kreuzt die Enden, und die vordere Scheibe ist in der unteren Ecke beschlagen.")
DECISIONS=bilingual_decisions([["White rims around recessed black panes with two diagonal glints, black capped stubs on the short sides, black mounting rails and toned back sheets; the fog a toned field with the black risers showing through it, a dark dirt band above the lower rim, toned type plates; white timber with a shadow plane on the front posts, toned bearers, toned brace with a black under edge, nail heads and grain.","Weiße Rahmen um vertiefte schwarze Scheiben mit zwei schrägen Lichtern, schwarze Stutzenkappen an den Schmalseiten, schwarze Montageschienen und getönte Rückbleche; der Beschlag ein getöntes Feld, durch das die schwarzen Steigrohre scheinen, ein dunkles Schmutzband über dem unteren Rahmen, getönte Typenschilder; weißes Holz mit Schattenfläche an den vorderen Pfosten, getönte Lager, getönte Strebe mit schwarzer Unterkante, Nagelköpfe und Maserung."],["White rims, black panes with one glint each, the fog as one toned field; the pack as one body with three black joints; black stubs, rails and sole plates; white cage with toned brace and bearers.","Weiße Rahmen, schwarze Scheiben mit je einem Licht, der Beschlag als ein getöntes Feld; der Stapel als ein Körper mit drei schwarzen Fugen; schwarze Stutzen, Schienen und Schwellen; weißer Käfig mit getönter Strebe und getönten Lagern."],["White slabs with a black pane in a black cage, the white fence rail across the glass; one glint, and the fog is the one tone; one black joint in the pack.","Weiße Tafeln mit schwarzer Scheibe in einem schwarzen Käfig, der weiße Riegel quer über dem Glas; ein Licht, und der Beschlag ist der eine Ton; eine schwarze Fuge im Stapel."],["A sign: three white slabs with a black pane between two braced black end frames on a black plinth; the fog is the bitten corner of the front pane.","Ein Zeichen: drei weiße Tafeln mit schwarzer Scheibe zwischen zwei verstrebten schwarzen Endrahmen auf schwarzem Sockel; der Beschlag ist die angebissene Ecke der vorderen Scheibe."]],["True collectors, spacing and timber frame; the visible rim is 35, 55, 90 and 180 mm wide instead of 25 mm, the fence rail 90 mm at 1:200 and 130 mm at 1:500 instead of 80 mm, posts 80 mm at 1:200 and 75 mm at 1:500.","Wahre Kollektoren, Abstände und Holzrahmen; der sichtbare Rahmen ist 35, 55, 90 und 180 mm breit statt 25 mm, der Riegel bei 1:200 90 mm und bei 1:500 130 mm statt 80 mm, die Pfosten 80 mm bei 1:200 und 75 mm bei 1:500."],["Risers outside the fogged field, header pipes, solder joints, rail end caps and the joints between back sheet and rim.","Steigrohre außerhalb des beschlagenen Feldes, Sammelrohre, Lötstellen, Endkappen der Schienen und die Fugen zwischen Rückblech und Rahmen."])
VOLUME_DECISIONS=DECISIONS
FRONTS={"stack":120,"collector-b":520,"collector-a":650}
def rect(a,b):
    return P([(a[0],b[0]),(a[1],b[0]),(a[1],b[1]),(a[0],b[1])])
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp",front=None,plan=None):
    """🧱️ One sharp box from its three spans in millimetres; on a loose collector its side profile is swept across, so it turns with the tilt."""
    x,y,z=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x[0]+x[1])/2,(y[0]+y[1])/2,(z[0]+z[1])/2),(x[1]-x[0],y[1]-y[0],z[1]-z[0]),material=M[slot],role=role)
    turns={"solid":{"kind":"extruded","sweep":"w","z0":z[0],"z1":z[1]}} if bone.startswith("collector") else {}
    if "e" in views:
        k.el(id,bone,rect(x,y),SWATCH[ink],role=role,z=-z[0])
    if "f" in views:
        k.fr(id,bone,rect(x,y) if turns else rect(z,y),SWATCH[ink],role=role,z=x[1] if front is None else front,**turns)
    if "p" in views:
        k.pl(id,bone,rect(x,y) if turns else rect(x,z),SWATCH[ink],role=role,z=y[1] if plan is None else plan,**turns)
def on_glass(k,id,bone,ink,slot,x,points,front,plan,role="texture"):
    """🪟️ One flat figure on a pane between two depths ahead, its corners `(z, y)` in millimetres as seen from ahead."""
    foot=FRONTS[bone]
    k.ext(id,bone,SWATCH[ink],"front",[(y/1000,z/1000) for z,y in points],x[0]/1000,x[1]/1000,material=M[slot],role=role)
    solid={"kind":"extruded","sweep":"v","z0":round((foot-x[1])/1000,4),"z1":round((foot-x[0])/1000,4)}
    flat=R([((y-100)/1000,z/1000) for z,y in points])
    k.fr(id,bone,flat,SWATCH[ink],role=role,z=front,solid=solid)
    k.pl(id,bone,flat,SWATCH[ink],role=role,z=plan,solid=solid)
def board(k,id,ink,points,z,role="body"):
    """🪵️ One sloping board of an end frame, its side outline in millimetres between two lateral planes."""
    x=[p[0]/1000 for p in points]
    y=[p[1]/1000 for p in points]
    w=(z[0]/1000,z[1]/1000)
    k.ext(id,"frame",SWATCH[ink],"side",list(zip(x,y)),w[0],w[1],material=M[0],role=role)
    k.el(id,"frame",P(list(zip(x,y))),SWATCH[ink],role=role,z=-w[0])
    k.fr(id,"frame",rect(w,(min(y),max(y))),SWATCH[ink],role=role,z=max(x)-.001)
    k.pl(id,"frame",rect((min(x),max(x)),w),SWATCH[ink],role=role,z=max(y))
def pen(k,id,bone,slot,ends):
    """🖌️ One tapered black stroke, two ends `x,y,z,radius` in millimetres."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in e.split(",")[:3]),float(e.split(",")[3])/1000) for e in ends.split()]
    k.cone(id,bone,"black",a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=M[slot])
def stub(k,id,bone,x,y,z0,z1,r):
    """🔩️ One soldered copper stub lying across."""
    x,y,z0,z1,r=[v/1000 for v in (x,y,z0,z1,r)]
    over=.1 if bone.startswith("collector") else 0
    k.loft(id,bone,"black","z",[(x,y,z0,r,r),(x,y,z1,r,r)],e=2,z=(-z0,x+r,y+r+over),material=M[5])
def rim(k,name,bone,x,w):
    """🖼️ Four white bars of one collector rim: the lower bar hides the pane from ahead, the upper one from above, as the tilt on the roof needs it."""
    f,o=x[1]/1000,.1 if bone.startswith("collector") else 0
    i=1025-w
    slab(k,name+"-rim-top",bone,"W",1,x,(1250-w,1250),(-i,i),front=f-.002,plan=1.25+o)
    slab(k,name+"-rim-right",bone,"W",1,x,(100,1250),(-1025,-i),front=f-.0015,plan=1.249+o)
    slab(k,name+"-rim-left",bone,"W",1,x,(100,1250),(i,1025),front=f-.0015,plan=1.249+o)
    slab(k,name+"-rim-foot",bone,"W",1,x,(100,100+w),(-i,i),front=f,plan=1.2+o)
def pane(k,name,bone,x,w,face):
    """⬛️ The black glass set in the rim."""
    i,o=1025-w,.1 if bone.startswith("collector") else 0
    slab(k,name+"-pane",bone,"K",4,x,(100+w,1250-w),(-i,i),views="fp",front=face/1000-.001,plan=1.24+o)
def fifty(k):
    for n,z in (("right",-850),("mid",0),("left",850)):
        slab(k,"bearer-"+n,"frame","L",0,(0,860),(0,100),(z-50,z+50))
    for n,x in (("rear",(20,80)),("front",(780,840))):
        slab(k,"sole-"+n,"frame","W",0,x,(100,140),(-1130,1130))
        slab(k,f"post-{n}-right","frame","W",0,x,(140,1040),(-1130,-1070))
        slab(k,f"post-{n}-left","frame","W",0,x,(140,1040),(1070,1130))
    slab(k,"post-shade-right","frame","L",0,(840,842),(140,1040),(-1106,-1070),role="texture")
    slab(k,"post-shade-left","frame","L",0,(840,842),(140,1040),(1094,1130),role="texture")
    slab(k,"top-rail-right","frame","W",0,(20,840),(1040,1100),(-1130,-1070))
    slab(k,"top-rail-left","frame","W",0,(20,840),(1040,1100),(1070,1130))
    slab(k,"fence-rear","frame","W",0,(80,120),(780,860),(-1130,1130))
    slab(k,"fence-front","frame","W",0,(740,780),(780,860),(-1130,1130))
    board(k,"brace-right","L",[(20,140),(840,940),(840,1040),(20,240)],(-1150,-1130))
    board(k,"brace-left","L",[(20,140),(840,940),(840,1040),(20,240)],(1130,1150))
    board(k,"brace-right-shade","K",[(20,140),(840,940),(840,956),(20,156)],(-1152,-1150),role="texture")
    board(k,"brace-left-shade","K",[(20,140),(840,940),(840,956),(20,156)],(1150,1152),role="texture")
    for n,x,y in ((1,40,190),(2,62,216),(3,796,948),(4,818,1000)):
        pen(k,f"brace-nail-{n}","frame",0,f"{x},{y},-1150,8 {x},{y},-1153,8")
    pen(k,"brace-grain-1","frame",0,"150,335,-1151,5 430,602,-1151,0")
    pen(k,"brace-grain-2","frame",0,"730,882,-1151,5 540,694,-1151,0")
    pen(k,"fence-grain-1","frame",0,"780,832,-930,5 780,820,-420,0")
    pen(k,"fence-grain-2","frame",0,"780,806,820,5 780,820,180,0")
    pen(k,"fence-split","frame",0,"780,836,1128,8 780,826,900,0")
    pen(k,"post-grain-rear","frame",0,"56,980,-1130,5 50,560,-1130,0")
    pen(k,"post-grain-front","frame",0,"804,240,-1130,5 812,640,-1130,0")
    pen(k,"top-rail-grain-right","frame",0,"100,1100,-1096,5 560,1100,-1104,0")
    pen(k,"top-rail-grain-left","frame",0,"760,1100,1104,5 330,1100,1096,0")
    pen(k,"bearer-grain","frame",0,"60,38,-900,5 520,54,-900,0")
    for n,x in ((1,120),(2,210),(3,300)):
        slab(k,f"stack-{n}","stack","W",1,(x,x+90),(100,1250),(-1025,1025))
    rim(k,"stack-4","stack",(390,480),35)
    pane(k,"stack-4","stack",(450,474),35,480)
    on_glass(k,"stack-4-glint","stack","W",4,(474,476),[(-560,240),(-470,240),(-120,740),(-210,740)],.4795,1.241)
    slab(k,"stack-back-sheet","stack","L",2,(118,120),(135,1215),(-990,990),role="texture",views="")
    slab(k,"stack-shade","stack","L",1,(126,474),(106,1244),(1025,1027),role="texture",views="fp")
    for n,x in ((1,165),(2,255),(3,345),(4,435)):
        for h,y in (("low",150),("high",1200)):
            stub(k,f"stack-stub-{n}-{h}-right","stack",x,y,-1060,-1025,14)
            stub(k,f"stack-stub-{n}-{h}-left","stack",x,y,1025,1060,14)
    for n,x in (("b",520),("a",650)):
        c,f="collector-"+n,(x+90)/1000
        rim(k,c,c,(x,x+90),35)
        pane(k,c,c,(x+60,x+84),35,x+90)
        slab(k,c+"-back-sheet",c,"L",2,(x+4,x+20),(135,1215),(-990,990),views="p",plan=1.21)
        slab(k,c+"-shade",c,"L",1,(x+6,x+84),(106,1244),(1025,1027),role="texture",views="f",front=f-.0012)
        on_glass(k,c+"-dirt",c,"D",4,(x+84,x+85),[(-990,135),(990,135),(990,166),(420,172),(-180,164),(-700,174),(-990,168)],f-.0009,1.3405)
        for h,z in (("right",-600),("left",600)):
            slab(k,f"rail-{n}-{h}",c,"K",1,(x-40,x),(100,1250),(z-20,z+20),plan=1.22)
        for h,y in (("low",150),("high",1200)):
            stub(k,f"{c}-stub-{h}-right",c,x+45,y,-1060,-1025,14)
            stub(k,f"{c}-stub-{h}-left",c,x+45,y,1025,1060,14)
        slab(k,c+"-type-plate",c,"L",1,(x+20,x+70),(400,490),(-1027,-1025),views="e")
    on_glass(k,"collector-a-fog","collector-a","L",4,(734,736),[(-970,170),(-970,400),(-780,500),(-420,520),(-120,430),(220,330),(310,210),(190,170)],.7392,1.341)
    for n,z,top in ((1,-900,430),(2,-800,480),(3,-700,496),(4,-600,502),(5,-500,508),(6,-400,506),(7,-300,474),(8,-200,444),(9,-100,414),(10,0,386),(11,100,356),(12,200,326)):
        on_glass(k,f"collector-a-riser-{n}","collector-a","K",3,(736,737),[(z-5,176),(z+5,176),(z+2,top),(z-2,top)],.7393,1.3415)
    on_glass(k,"collector-a-glint-1","collector-a","W",4,(734,736),[(150,560),(270,560),(710,1180),(590,1180)],.7392,1.341)
    on_glass(k,"collector-a-glint-2","collector-a","W",4,(734,736),[(330,560),(365,560),(805,1180),(770,1180)],.7392,1.341)
    on_glass(k,"collector-b-glint-1","collector-b","W",4,(604,606),[(-620,300),(-500,300),(120,1180),(0,1180)],.6092,1.341)
    on_glass(k,"collector-b-glint-2","collector-b","W",4,(604,606),[(-440,300),(-405,300),(215,1180),(180,1180)],.6092,1.341)
def hundred(k):
    for n,z in (("right",-850),("mid",0),("left",850)):
        slab(k,"bearer-"+n,"frame","L",0,(0,860),(0,100),(z-50,z+50))
    for n,x in (("rear",(20,80)),("front",(780,840))):
        slab(k,"sole-"+n,"frame","K",0,x,(100,140),(-1130,1130))
        slab(k,f"post-{n}-right","frame","W",0,x,(140,1040),(-1130,-1070))
        slab(k,f"post-{n}-left","frame","W",0,x,(140,1040),(1070,1130))
    slab(k,"top-rail-right","frame","W",0,(20,840),(1040,1100),(-1130,-1070))
    slab(k,"top-rail-left","frame","W",0,(20,840),(1040,1100),(1070,1130))
    slab(k,"fence-rear","frame","W",0,(80,120),(780,860),(-1130,1130))
    slab(k,"fence-front","frame","W",0,(740,780),(780,860),(-1130,1130))
    board(k,"brace-right","L",[(20,140),(840,940),(840,1040),(20,240)],(-1150,-1130))
    board(k,"brace-left","L",[(20,140),(840,940),(840,1040),(20,240)],(1130,1150))
    rim(k,"stack","stack",(120,480),55)
    pane(k,"stack","stack",(440,470),55,480)
    slab(k,"stack-back-sheet","stack","L",2,(128,150),(155,1195),(-970,970),views="")
    on_glass(k,"stack-glint","stack","W",4,(470,475),[(-560,250),(-440,250),(-90,740),(-210,740)],.4795,1.241)
    for n,x in ((1,210),(2,300),(3,390)):
        slab(k,f"stack-joint-{n}","stack","K",1,(x-10,x+10),(104,1254),(-1029,1029),role="texture",views="ep")
    for n,x in ((1,165),(2,255),(3,345),(4,435)):
        for h,y in (("low",155),("high",1195)):
            stub(k,f"stack-stub-{n}-{h}-right","stack",x,y,-1060,-1025,16)
            stub(k,f"stack-stub-{n}-{h}-left","stack",x,y,1025,1060,16)
    for n,x in (("b",520),("a",650)):
        c="collector-"+n
        rim(k,c,c,(x,x+90),55)
        pane(k,c,c,(x+55,x+80),55,x+90)
        slab(k,c+"-back-sheet",c,"L",2,(x+8,x+30),(155,1195),(-970,970),views="p",plan=1.21)
        for h,z in (("right",-600),("left",600)):
            slab(k,f"rail-{n}-{h}",c,"K",1,(x-40,x),(100,1250),(z-20,z+20),plan=1.22)
        for h,y in (("low",155),("high",1195)):
            stub(k,f"{c}-stub-{h}-right",c,x+45,y,-1060,-1025,16)
            stub(k,f"{c}-stub-{h}-left",c,x+45,y,1025,1060,16)
    on_glass(k,"collector-a-fog","collector-a","L",4,(730,735),[(-970,155),(-970,410),(-760,520),(-400,540),(-60,420),(250,330),(330,155)],.7392,1.341)
    on_glass(k,"collector-a-glint","collector-a","W",4,(730,735),[(180,580),(330,580),(740,1170),(590,1170)],.7392,1.341)
    on_glass(k,"collector-b-glint","collector-b","W",4,(600,605),[(-620,280),(-470,280),(150,1170),(0,1170)],.6092,1.341)
def two_hundred(k):
    for n,z in (("right",-850),("mid",0),("left",850)):
        slab(k,"bearer-"+n,"frame","K",0,(0,860),(0,100),(z-50,z+50))
    for n,x in (("rear",(20,100)),("front",(760,840))):
        slab(k,"sole-"+n,"frame","K",0,x,(100,140),(-1150,1150))
        slab(k,f"post-{n}-right","frame","K",0,x,(140,1030),(-1150,-1070))
        slab(k,f"post-{n}-left","frame","K",0,x,(140,1030),(1070,1150))
    slab(k,"top-rail-right","frame","K",0,(20,840),(1030,1100),(-1150,-1070))
    slab(k,"top-rail-left","frame","K",0,(20,840),(1030,1100),(1070,1150))
    slab(k,"fence-rear","frame","W",0,(60,120),(775,865),(-1070,1070))
    slab(k,"fence-front","frame","W",0,(740,800),(775,865),(-1070,1070))
    board(k,"brace-right","K",[(100,218),(760,862),(760,962),(100,318)],(-1150,-1110))
    board(k,"brace-left","K",[(100,218),(760,862),(760,962),(100,318)],(1110,1150))
    slab(k,"stack-slab","stack","W",1,(120,470),(100,1250),(-1025,1025))
    slab(k,"stack-pane","stack","K",4,(470,480),(190,1160),(-935,935),role="texture",views="f")
    slab(k,"stack-joint","stack","K",1,(280,320),(106,1256),(-1031,1031),role="texture",views="ep")
    for n,x in (("b",520),("a",650)):
        c,f="collector-"+n,(x+90)/1000
        slab(k,c+"-slab",c,"W",1,(x,x+80),(100,1250),(-1025,1025),front=f-.002,plan=1.33)
        slab(k,c+"-pane",c,"K",4,(x+80,x+90),(190,1160),(-935,935),role="texture",views="fp",front=f-.001,plan=1.34)
        for h,z in (("right",-600),("left",600)):
            slab(k,f"rail-{n}-{h}",c,"K",1,(x-40,x),(100,1250),(z-20,z+20),plan=1.22)
    on_glass(k,"collector-a-fog","collector-a","L",4,(740,746),[(-935,190),(-935,470),(-660,580),(-260,560),(160,400),(320,190)],.7392,1.341)
    on_glass(k,"collector-a-glint","collector-a","W",4,(740,746),[(330,560),(520,560),(850,1110),(660,1110)],.7392,1.341)
def sign(k):
    slab(k,"plinth","frame","K",0,(0,860),(0,100),(-1150,1150))
    board(k,"end-frame-right","K",[(20,100),(95,100),(95,1025),(765,1025),(765,100),(840,100),(840,1100),(20,1100)],(-1150,-1060))
    board(k,"end-frame-left","K",[(20,100),(95,100),(95,1025),(765,1025),(765,100),(840,100),(840,1100),(20,1100)],(1060,1150))
    board(k,"brace-right","K",[(95,170),(765,850),(765,960),(95,280)],(-1150,-1060))
    board(k,"brace-left","K",[(95,170),(765,850),(765,960),(95,280)],(1060,1150))
    slab(k,"fence-rear","frame","K",0,(45,120),(780,860),(-1060,1060))
    slab(k,"fence-front","frame","W",0,(740,815),(755,885),(-1060,1060),role="texture")
    slab(k,"stack-slab","stack","W",1,(120,450),(100,1250),(-1060,1060))
    slab(k,"stack-pane","stack","K",4,(450,480),(280,1070),(-880,880),role="texture",views="f")
    slab(k,"collector-b-slab","collector-b","W",1,(480,580),(100,1250),(-1060,1060),front=.608,plan=1.33)
    slab(k,"collector-b-pane","collector-b","K",4,(580,610),(280,1070),(-880,880),role="texture",views="fp",front=.609,plan=1.34)
    slab(k,"collector-a-slab","collector-a","W",1,(610,710),(100,1250),(-1060,1060),front=.738,plan=1.33)
    on_glass(k,"collector-a-pane","collector-a","K",4,(710,740),[(-880,500),(-420,530),(-60,280),(880,280),(880,1070),(-880,1070)],.739,1.34)
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
