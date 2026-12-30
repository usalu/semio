"""🏭️ An industrial steel window of four by five panes stands on two timber bearers against an L-shaped rack: black bars over toned dirty glass, three black panes with a glint, the heavier vent leaf in the middle, one empty bay, a cracked pane, white putty lines and black lugs with mortar."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-steel-window"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["sheet-glass","rusted-window-steel","linseed-putty","rack-steel","bearer-softwood"]
NOTES=text("An industrial steel window of four by five panes stands on two timber bearers against an L-shaped rack: black bars over toned dirty glass, three black panes with a glint, the heavier vent leaf in the middle, one empty bay, a cracked pane, white putty lines and black lugs with mortar.","Ein Industriestahlfenster mit vier mal fünf Scheiben steht auf zwei Kanthölzern am L-förmigen Fensterbock: schwarze Sprossen über getöntem, schmutzigem Glas, drei schwarze Scheiben mit Glanzlicht, der schwerere Lüftungsflügel in der Mitte, ein leeres Feld, eine gesprungene Scheibe, weiße Kittlinien und schwarze Maueranker mit Mörtel.")
DECISIONS=bilingual_decisions([["Black frame and T bars at true width over toned panes, three panes black with white glints, the vent leaf as a second black frame with a white gap and its own cross, the empty bay with the toned rack post behind, the crack as three tapered strokes, putty as broken white lines on the lit edges, black lugs with the short flame-cut one and three toned mortar lumps, the latch on the room side; white runners, toned posts and bearers, black struts, rail and ties.","Schwarzer Rahmen und T-Sprossen in wahrer Breite über getönten Scheiben, drei Scheiben schwarz mit weißem Glanzlicht, der Lüftungsflügel als zweiter schwarzer Rahmen mit weißer Fuge und eigenem Kreuz, das leere Feld mit dem getönten Bockpfosten dahinter, der Sprung als drei spitze Striche, Kitt als unterbrochene weiße Linien an den Lichtkanten, schwarze Maueranker mit dem kurzen abgebrannten und drei getönten Mörtelklumpen, der Riegel auf der Raumseite; weiße Kufen, getönte Pfosten und Lager, schwarze Streben, Riegel und Zugbänder."],["Frame and bars, the vent leaf merged with its bars into a heavy black band, glass in toned fields with two black panes and one glint each, the crack as two strokes, black lugs and latch; white runners, black posts, struts and rail, toned bearers.","Rahmen und Sprossen, der Lüftungsflügel mit seinen Sprossen zu einem schweren schwarzen Band verschmolzen, Glas in getönten Feldern mit zwei schwarzen Scheiben und je einem Glanzlicht, der Sprung als zwei Striche, schwarze Maueranker und Riegel; weiße Kufen, schwarze Pfosten, Streben und Riegel, getönte Lager."],["The grid at true width over the glass as the one tone, the vent as a heavy black square frame, the empty bay; the rack as black strokes on white bearers.","Das Raster in wahrer Breite über dem Glas als einzigem Ton, der Flügel als schwerer schwarzer Quadratrahmen, das leere Feld; der Bock als schwarze Striche auf weißen Lagern."],["A sign: toned glass in a black frame drawn as an ink line, the vent as a black square, the empty bay open; rack and bearers as black strokes.","Ein Zeichen: getöntes Glas im schwarzen Rahmen als Tuschelinie, der Flügel als schwarzes Quadrat, das leere Feld offen; Bock und Lager als schwarze Striche."]],["True 2.00 by 2.50 m window of 500 mm panes on 80 mm bearers, 35 mm bars and a 40 mm frame, lugs 90 mm out of both jambs; the rack posts lean five degrees to 2.15 m on 1 m runners.","Wahres Fenster 2,00 auf 2,50 m mit 500-mm-Scheiben auf 80-mm-Lagern, 35-mm-Sprossen und 40-mm-Rahmen, Maueranker 90 mm aus beiden Laibungen; die Bockpfosten lehnen fünf Grad bis 2,15 m auf 1-m-Kufen."],["The T and angle sections, weather stops, weld seams, the putty on the shaded edges; lugs from 1:200, bars and putty at 1:500, where the frame is widened to the 75 mm ink line.","Die T- und Winkelquerschnitte, Wetterschenkel, Schweißnähte, der Kitt an den Schattenkanten; Maueranker ab 1:200, Sprossen und Kitt bei 1:500, wo der Rahmen zur 75-mm-Tuschelinie verbreitert ist."])
VOLUME_DECISIONS=DECISIONS
def part(k,id,bone,ink,axis,slot,rows,exp=12,role="body",views="efp"):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    order=(reach(2,-1),reach(0,1),reach(1,1))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(v if view in views else None for v,view in zip(order,"efp")),material=M[slot],role=role)
def bar(k,id,bone,ink,slot,x0,x1,y0,y1,z0,z1,views="efp",role="body"):
    """📏️ A razor-edged member between six planes in millimetres, lofted along its longest side so that its faces stay sharp."""
    dx,dy,dz=x1-x0,y1-y0,z1-z0
    xc,yc,zc=(x0+x1)/2,(y0+y1)/2,(z0+z1)/2
    if dz>dx and dz>dy:
        part(k,id,bone,ink,"z",slot,[(xc,yc,z0,dx/2,dy/2),(xc,yc,z1,dx/2,dy/2)],views=views,role=role)
    elif dy>=dx:
        part(k,id,bone,ink,"y",slot,[(xc,y0,zc,dx/2,dz/2),(xc,y1,zc,dx/2,dz/2)],views=views,role=role)
    else:
        part(k,id,bone,ink,"x",slot,[(x0,yc,zc,dy/2,dz/2),(x1,yc,zc,dy/2,dz/2)],views=views,role=role)
def mark(k,id,bone,ink,slot,a,b,r,role="texture"):
    """🖌️ A tapered stroke from `a` (radius r) to the tip `b` in rest-pose millimetres."""
    a,b=[(p[0]/1000,p[1]/1000+k.lift[1],p[2]/1000) for p in (a,b)]
    r=r/1000
    k.cone(id,bone,SWATCH[ink],a,b,r,0.0,z=(max(r-a[2],-b[2])+0.001,max(a[0]+r,b[0])+0.001,max(a[1]+r,b[1])+0.001),material=M[slot],role=role)
def grid(k,s):
    w=75 if s=="500" else 40
    bar(k,"frame-sill","window","K",1,0,2000,160,160+w,-30,10)
    bar(k,"frame-head","window","K",1,0,2000,2660-w,2660,-30,10)
    bar(k,"frame-jamb-left","window","K",1,0,w,160+w,2660-w,-30,10)
    bar(k,"frame-jamb-right","window","K",1,2000-w,2000,160+w,2660-w,-30,10)
    if s=="500":
        bar(k,"bar-v15-lower","window","K",1,1425,1500,235,660,-30,10)
        bar(k,"bar-h05","window","K",1,75,1925,660,735,-28,8)
        return
    bar(k,"bar-v05","window","K",1,482.5,517.5,200,2620,-30,5)
    bar(k,"bar-v15","window","K",1,1482.5,1517.5,200,2620,-30,5)
    bar(k,"bar-v10-lower","window","K",1,982.5,1017.5,200,1142.5,-30,5)
    bar(k,"bar-v10-upper","window","K",1,982.5,1017.5,2177.5,2620,-30,5)
    bar(k,"bar-h05","window","K",1,40,1960,642.5,677.5,-28,3)
    bar(k,"bar-h10","window","K",1,40,1960,1142.5,1177.5,-28,3)
    bar(k,"bar-h20","window","K",1,40,1960,2142.5,2177.5,-28,3)
    bar(k,"bar-h15-left","window","K",1,40,482.5,1642.5,1677.5,-28,3)
    bar(k,"bar-h15-right","window","K",1,1517.5,1960,1642.5,1677.5,-28,3)
def vent(k,s):
    if s=="500":
        bar(k,"vent-leaf","vent","K",1,500,1500,1160,2160,-45,25)
        return
    if s=="50":
        bar(k,"vent-stile-left","vent","K",1,527.5,557.5,1187.5,2132.5,-32,8)
        bar(k,"vent-stile-right","vent","K",1,1442.5,1472.5,1187.5,2132.5,-32,8)
        bar(k,"vent-rail-bottom","vent","K",1,557.5,1442.5,1187.5,1217.5,-32,8)
        bar(k,"vent-rail-top","vent","K",1,557.5,1442.5,2102.5,2132.5,-32,8)
        bar(k,"pivot-pin-left","vent","K",1,516,529,1650,1670,-20,0)
        bar(k,"pivot-pin-right","vent","K",1,1471,1484,1650,1670,-20,0)
    elif s=="100":
        bar(k,"vent-stile-left","vent","K",1,517.5,557.5,1177.5,2142.5,-32,8)
        bar(k,"vent-stile-right","vent","K",1,1442.5,1482.5,1177.5,2142.5,-32,8)
        bar(k,"vent-rail-bottom","vent","K",1,557.5,1442.5,1177.5,1217.5,-32,8)
        bar(k,"vent-rail-top","vent","K",1,557.5,1442.5,2102.5,2142.5,-32,8)
    else:
        bar(k,"vent-stile-left","vent","K",1,517.5,582.5,1177.5,2142.5,-34,10)
        bar(k,"vent-stile-right","vent","K",1,1417.5,1482.5,1177.5,2142.5,-34,10)
        bar(k,"vent-rail-bottom","vent","K",1,582.5,1417.5,1177.5,1242.5,-34,10)
        bar(k,"vent-rail-top","vent","K",1,582.5,1417.5,2077.5,2142.5,-34,10)
        bar(k,"vent-glass","vent","L",0,570,1430,1230,2090,-18,-4)
        return
    bar(k,"vent-bar-upright","vent","K",1,985,1015,1217.5,2102.5,-30,6)
    bar(k,"vent-bar-pivot","vent","K",1,557.5,1442.5,1645,1675,-28,4)
    if s=="50":
        for id,x0,x1,y0,y1 in (("lower-left",545,995,1205,1655),("lower-right",1005,1455,1205,1655),("upper-left",545,995,1665,2115),("upper-right",1005,1455,1665,2115)):
            bar(k,"vent-glass-"+id,"vent","L",0,x0,x1,y0,y1,-14,-8)
        for i,(x0,x1,y) in enumerate(((570,960,1217.5),(1030,1300,1217.5),(600,980,1675),(1020,1430,1675))):
            bar(k,f"vent-putty-h-{i+1}","vent","W",2,x0,x1,y,y+12,-20,-14)
        bar(k,"latch-lever","latch","K",1,991,1009,1105,1200,12,22)
        bar(k,"latch-knob","latch","K",1,988,1012,1100,1124,22,40)
    else:
        bar(k,"vent-glass","vent","L",0,545,1455,1205,2115,-16,-6)
        bar(k,"latch-lever","latch","K",1,990,1010,1105,1200,10,30)
def glass(k,s):
    if s=="50":
        dark=((0,3),(3,1),(1,0))
        for c in range(4):
            for r in range(5):
                if (c,r)==(3,0) or (c in (1,2) and r in (2,3)):
                    continue
                bar(k,f"glass-{c}-{r}","window","K" if (c,r) in dark else "L",0,500*c+5,500*c+495,165+500*r,655+500*r,-14,-8)
        for i,(a,b,r) in enumerate((((360,2060,-15),(150,1790,-15),14),((410,1960,-15),(300,1820,-15),8),((1860,1060,-15),(1650,790,-15),14),((860,560,-15),(650,290,-15),14))):
            mark(k,f"glint-{i+1}","window","W",0,a,b,r)
        for i,(a,b,r) in enumerate((((150,2445,-15),(45,2640,-15),7),((150,2445,-15),(340,2350,-15),7),((340,2350,-15),(480,2325,-15),6))):
            mark(k,f"crack-{i+1}","window","K",0,a,b,r)
        putty=((50,470,200),(540,800,200),(1020,1480,200),(60,300,677.5),(340,470,677.5),(530,960,677.5),(1040,1250,677.5),(30,200,1177.5),(260,480,1177.5),(1530,1800,1177.5),(1850,1950,1177.5),(530,700,2177.5),(760,960,2177.5),(1030,1470,2177.5),(1560,1940,2177.5))
        for i,(x0,x1,y) in enumerate(putty):
            bar(k,f"putty-h-{i+1}","window","W",2,x0,x1,y,y+12,-20,-14)
    elif s=="100":
        fields=(("row-1","L",5,1495,165,655),("row-2","L",5,1495,665,1155),("pane-3-1","K",1505,1995,665,1155),("pane-0-2","L",5,495,1165,1655),("pane-3-2","L",1505,1995,1165,1655),("pane-0-3","K",5,495,1665,2155),("pane-3-3","L",1505,1995,1665,2155),("row-5","L",5,1995,2165,2655))
        for id,ink,x0,x1,y0,y1 in fields:
            bar(k,"glass-"+id,"window",ink,0,x0,x1,y0,y1,-16,-6)
        mark(k,"glint-1","window","W",0,(370,2070,-17),(140,1780,-17),20)
        mark(k,"glint-2","window","W",0,(1870,1070,-17),(1640,780,-17),20)
        mark(k,"crack-1","window","K",0,(160,2440,-17),(40,2640,-17),10)
        mark(k,"crack-2","window","K",0,(160,2440,-17),(470,2330,-17),10)
    elif s=="200":
        fields=(("row-1",5,1495,165,655),("row-2",5,1995,665,1155),("left",5,495,1165,2155),("right",1505,1995,1165,2155),("row-5",5,1995,2165,2655))
        for id,x0,x1,y0,y1 in fields:
            bar(k,"glass-"+id,"window","L",0,x0,x1,y0,y1,-18,-4)
    else:
        bar(k,"glass-row-1","window","L",0,75,1425,235,660,-20,0)
        bar(k,"glass-upper","window","L",0,75,1925,735,2585,-20,0)
def lugs(k,s):
    for id,x0,x1,y in (("left-1",-50,0,510),("left-2",-90,0,1410),("left-3",-90,0,2310),("right-1",2000,2090,510),("right-2",2000,2090,1410),("right-3",2000,2090,2310)):
        bar(k,"lug-"+id,"window","K",1,x0,x1,y-20,y+20,*((-25,5) if s=="200" else (-18,-8)))
    if s=="50":
        bar(k,"mortar-left-2","window","L",1,-92,-45,1378,1442,-26,0)
        bar(k,"mortar-right-1","window","L",1,2040,2092,478,542,-26,0)
        bar(k,"mortar-right-3","window","L",1,2035,2092,2280,2345,-27,1)
def rack(k,s):
    fine=s in ("50","100")
    for tag,x in (("a",450),("b",1550)):
        hidden="fp" if s=="500" and tag=="a" else "efp"
        bar(k,"runner-"+tag,"rack","W" if fine else "K",3,x-40,x+40,0,80,-200,800)
        part(k,"post-"+tag,"rack","L" if s=="50" else "K","y",3,[(x,80,37,25,25),(x,2150,217,25,25)],views=hidden)
        part(k,"strut-"+tag,"rack","K","y",3,[(x,80,723,20,23),(x,1500,183,20,23)],views="fp" if s=="500" else "efp")
        bar(k,"bearer-"+tag,"bearer-"+tag,{"50":"L","100":"L","200":"W","500":"K"}[s],4,x-50,x+50,80,160,-190,10)
    if fine:
        bar(k,"top-rail","rack","K",3,475,1525,1550,1600,142,192)
        bar(k,"base-tie-front","rack","K",3,490,1510,0,50,-125,-75)
        bar(k,"base-tie-rear","rack","K",3,490,1510,0,50,625,675)
def figure(k,s):
    rack(k,s)
    grid(k,s)
    glass(k,s)
    vent(k,s)
    if s!="500":
        lugs(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
