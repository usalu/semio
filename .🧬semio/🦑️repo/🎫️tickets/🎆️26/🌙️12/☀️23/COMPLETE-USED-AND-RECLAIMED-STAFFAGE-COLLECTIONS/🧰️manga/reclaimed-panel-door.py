"""🗝️ A tall four-panel door leans in its own frame in an A-shaped timber rack: white members around toned panels with black cast shadows, the dark brass plate with its drooping black lever, paint flakes, a scuffed foot and one architrave leg sawn off above the floor."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-panel-door"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["painted-softwood","tarnished-brass","painted-hinge-steel","lime-plaster","sawn-softwood"]
NOTES=text("A tall four-panel door leans in its own frame in an A-shaped timber rack: white members around toned panels with black cast shadows, the dark brass plate with its drooping black lever, paint flakes, a scuffed foot and one architrave leg sawn off above the floor.","Eine hohe Vierfüllungstür lehnt in ihrer eigenen Zarge in einem A-förmigen Holzbock: weiße Friese um getönte Füllungen mit schwarzen Schlagschatten, das dunkle Messingschild mit hängendem schwarzem Drücker, Farbabplatzer, ein verschrammter Fuß und ein über dem Boden abgesägter Bekleidungsschenkel.")
DECISIONS=bilingual_decisions([["White stiles, rails and muntins around four toned panels, each with a white raised field and a black cast shadow under its top rail and beside its hinge-side member; white architraves on a toned lining, the lock-side leg sawn off 90 mm above the floor with a toned cut; black hinge knuckles split between frame and leaf, dark brass plates with black keyhole, neck and drooping lever on both faces, black forend; five toned paint flakes, a toned scuff band with three pen strokes on the bottom rail, black screw and nail holes, white plaster lumps on the lining backs; toned bearers and posts, black stop batten and struts, white rails with their ends sticking out.","Weiße Friese und Mittelfriese um vier getönte Füllungen, jede mit weißem Spiegel und schwarzem Schlagschatten unter ihrem oberen Fries und neben dem bandseitigen Holz; weiße Bekleidungen auf getöntem Futter, der schlossseitige Schenkel 90 mm über dem Boden abgesägt mit getöntem Schnitt; schwarze Bandrollen, geteilt zwischen Zarge und Blatt, dunkle Messingschilder mit schwarzem Schlüsselloch, Hals und hängendem Drücker auf beiden Seiten, schwarzer Stulp; fünf getönte Farbabplatzer, ein getöntes Schrammband mit drei Federstrichen am unteren Fries, schwarze Schraub- und Nagellöcher, weiße Putzreste auf den Futterrücken; getönte Lagerhölzer und Pfosten, schwarze Anschlagleiste und Streben, weiße Riegel mit überstehenden Enden."],["White members around four toned panels with one black shadow under each top member, white architraves on a toned lining with the sawn-off leg, one black block per hinge, black plates and levers, two toned flakes, the toned scuff band with one heavy stroke, one white plaster lump per jamb; rack as at 1:50.","Weiße Friese um vier getönte Füllungen mit je einem schwarzen Schatten unter dem oberen Holz, weiße Bekleidungen auf getöntem Futter mit dem abgesägten Schenkel, ein schwarzer Klotz je Band, schwarze Schilder und Drücker, zwei getönte Abplatzer, das getönte Schrammband mit einem kräftigen Strich, ein weißer Putzrest je Futter; Bock wie in 1:50."],["White leaf slab with four toned panels in a black portal, a black bar per lever; white bearers, posts and rails that part the portal from the black struts and batten.","Weiße Blattplatte mit vier getönten Füllungen in schwarzer Zarge, ein schwarzer Stab je Drücker; weiße Lagerhölzer, Pfosten und Riegel, die die Zarge von den schwarzen Streben und der Leiste trennen."],["A sign: white leaf in a black portal with a black lever block, leaning in a black A with black rail ends left and right.","Ein Zeichen: weißes Blatt in schwarzer Zarge mit schwarzem Drückerklotz, lehnend in einem schwarzen A mit schwarzen Riegelenden links und rechts."]],["True 885 by 2010 mm leaf in a frame 1023 by 2085 mm and 184 mm deep, leaning 8 degrees; the architrave stands 69 mm proud of the leaf on both sides and above, the lock rail is 160 mm, the bottom rail 200 mm; rack 1200 by 900 mm; at 1:500 leaf, lever blocks, posts, struts and rail are 75 mm.","Wahres Blatt 885 mal 2010 mm in einer Zarge 1023 mal 2085 mm, 184 mm tief, 8 Grad geneigt; die Bekleidung steht seitlich und oben 69 mm über das Blatt, der Schlossfries misst 160 mm, der untere Fries 200 mm; Bock 1200 mal 900 mm; in 1:500 sind Blatt, Drückerklötze, Pfosten, Streben und Riegel 75 mm stark."],["Leaf rebate and lip, stuck mouldings, architrave moulding and chamfer, lock case, strike plate, hinge flaps, screws; coarser than 1:50 the raised fields, side shadows, keyhole, forend, holes and the lever neck, from 1:200 hinges, plates, flakes, scuffs, plaster, the lining and the sawn-off foot, at 1:500 the panels, the stop batten and the low rail.","Blattfalz und Überschlag, Kehlstöße, Bekleidungsprofil und Fase, Schlosskasten, Schließblech, Bandlappen, Schrauben; gröber als 1:50 die Spiegel, seitlichen Schatten, Schlüsselloch, Stulp, Löcher und der Drückerhals, ab 1:200 Bänder, Schilder, Abplatzer, Schrammen, Putz, das Futter und der abgesägte Fuß, in 1:500 die Füllungen, die Anschlagleiste und der untere Riegel."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 bearer-hinge rack L z/12 4 135,40,-450,50,40 135,40,450,50,40
50/100 bearer-lock rack L z/12 4 1065,40,-450,50,40 1065,40,450,50,40
200 bearer-hinge rack W z/12 4 135,40,-450,50,40 135,40,450,50,40
200 bearer-lock rack W z/12 4 1065,40,-450,50,40 1065,40,450,50,40
500 bearer-hinge rack K z/12 4 135,40,-450,50,40 135,40,450,50,40
500 bearer-lock rack K z/12 4 1065,40,-450,50,40 1065,40,450,50,40
50/100/200 stop-batten rack K x/12 4 85,100,-430,20,20 1115,100,-430,20,20
50/100 post-hinge rack L y/12 4 135,80,-179.6,30,40.4 135,2050,97.3,30,40.4
50/100 post-lock rack L y/12 4 1065,80,-179.6,30,40.4 1065,2050,97.3,30,40.4
200 post-hinge rack W y/12 4 135,80,-179.6,30,40.4 135,2050,97.3,30,40.4
200 post-lock rack W y/12 4 1065,80,-179.6,30,40.4 1065,2050,97.3,30,40.4
500 post-hinge rack K y/12 4 135,80,-179.6,37.5,40.4 135,2050,97.3,37.5,40.4
500 post-lock rack K y/12 4 1065,80,-179.6,37.5,40.4 1065,2050,97.3,37.5,40.4
50/100/200 strut-hinge rack K y/12 4 135,80,400,30,45 135,1450,98,30,45
50/100/200 strut-lock rack K y/12 4 1065,80,400,30,45 1065,1450,98,30,45
500 strut-hinge rack K y/12 4 135,80,400,37.5,45 135,1450,98,37.5,45
500 strut-lock rack K y/12 4 1065,80,400,37.5,45 1065,1450,98,37.5,45
50/100 rack-rail-top rack W x/12 4 0,1900,133,50,12 1200,1900,133,50,12
50/100 rack-rail-low rack W x/12 4 0,650,-40,50,12 1200,650,-40,50,12
200 rack-rail-top rack W x/12 4 0,1900,136,50,15 1200,1900,136,50,15
200 rack-rail-low rack W x/12 4 0,650,-37,50,15 1200,650,-37,50,15
500 rack-rail-top rack K x/12 4 0,1900,160,50,37.5 1200,1900,160,50,37.5
"""
LEANS="""
50/100 lining-head frame L 0 0,2004,-88,12,70 885,2004,-88,12,70
50/100 architrave-pull-head frame W 0 -69,2045,-171,40,13 954,2045,-171,40,13
50/100 architrave-push-head frame W 0 -54,2035,-9,35,9 939,2035,-9,35,9
50 plaster-head frame W 3 300,2023,-85,7,30 620,2027,-85,11,45
200/500 frame-head frame K 0 -69,2038.5,-92,46.5,92 954,2038.5,-92,46.5,92
50/100 lining-hinge jamb-hinge L 0 0,0,0,12,70 1992,0,0,12,70
50/100 architrave-pull-hinge jamb-hinge W 0 0,41,-83,40,13 2005,41,-83,40,13
50/100 architrave-push-hinge jamb-hinge W 0 0,31,79,35,9 2000,31,79,35,9
50 hinge-low-frame jamb-hinge K/2 2 186,19.5,-103.5,7.5,7.5 256,19.5,-103.5,7.5,7.5
50 hinge-mid-frame jamb-hinge K/2 2 941,19.5,-103.5,7.5,7.5 1011,19.5,-103.5,7.5,7.5
50 hinge-top-frame jamb-hinge K/2 2 1696,19.5,-103.5,7.5,7.5 1766,19.5,-103.5,7.5,7.5
100 hinge-low jamb-hinge K 2 186,19.5,-104,10,10 326,19.5,-104,10,10
100 hinge-mid jamb-hinge K 2 941,19.5,-104,10,10 1081,19.5,-104,10,10
100 hinge-top jamb-hinge K 2 1696,19.5,-104,10,10 1836,19.5,-104,10,10
50 plaster-hinge-low jamb-hinge W 3 420,19,-10,7,35 760,23,5,11,50
50 plaster-hinge-high jamb-hinge W 3 1380,21,10,9,40 1600,18,0,6,28
100 plaster-hinge jamb-hinge W 3 420,22,-10,10,40 780,24,5,12,55
200/500 frame-side-hinge jamb-hinge K 0 0,34.5,-4,46.5,92 1992,34.5,-4,46.5,92
50/100 lining-lock jamb-lock L 0 0,0,0,12,70 1992,0,0,12,70
50/100 architrave-pull-lock jamb-lock W 0 90,-41,-83,40,13 2005,-41,-83,40,13
50 architrave-sawn-end jamb-lock L 0 90,-41,-83,41,14 102,-41,-83,41,14
50/100 architrave-push-lock jamb-lock W 0 0,-31,79,35,9 2000,-31,79,35,9
50 plaster-lock-low jamb-lock W 3 300,-19,0,7,40 640,-24,-8,12,52
50 plaster-lock-high jamb-lock W 3 1150,-18,12,6,30 1420,-21,5,9,42
100 plaster-lock jamb-lock W 3 300,-22,0,10,42 660,-25,-8,13,55
200/500 frame-side-lock jamb-lock K 0 0,-34.5,-4,46.5,92 1992,-34.5,-4,46.5,92
50/100 stile-hinge leaf W 0 0,-62.5,13.5,55,20 2010,-62.5,13.5,55,20
50/100 stile-lock leaf W 0 0,-837.5,13.5,55,20 2010,-837.5,13.5,55,20
50/100 rail-bottom leaf W 0 0,-450,13.5,332.5,20 200,-450,13.5,332.5,20
50/100 rail-lock leaf W 0 960,-450,13.5,332.5,20 1120,-450,13.5,332.5,20
50/100 rail-top leaf W 0 1900,-450,13.5,332.5,20 2010,-450,13.5,332.5,20
50/100 muntin-lower leaf W 0 200,-450,13.5,50,20 960,-450,13.5,50,20
50/100 muntin-upper leaf W 0 1120,-450,13.5,50,20 1900,-450,13.5,50,20
50/100 panel-lower-hinge leaf L 0 200,-258.75,13.5,141.25,6 960,-258.75,13.5,141.25,6
50/100 panel-lower-lock leaf L 0 200,-641.25,13.5,141.25,6 960,-641.25,13.5,141.25,6
50/100 panel-upper-hinge leaf L 0 1120,-258.75,13.5,141.25,6 1900,-258.75,13.5,141.25,6
50/100 panel-upper-lock leaf L 0 1120,-641.25,13.5,141.25,6 1900,-641.25,13.5,141.25,6
50 field-lower-hinge leaf W 0 245,-258.75,3.75,96.25,3.75 915,-258.75,3.75,96.25,3.75
50 field-lower-lock leaf W 0 245,-641.25,3.75,96.25,3.75 915,-641.25,3.75,96.25,3.75
50 field-upper-hinge leaf W 0 1165,-258.75,3.75,96.25,3.75 1855,-258.75,3.75,96.25,3.75
50 field-upper-lock leaf W 0 1165,-641.25,3.75,96.25,3.75 1855,-641.25,3.75,96.25,3.75
50 shadow-top-lower-hinge leaf K 0t 946,-258.75,6.5,141.25,1.5 960,-258.75,6.5,141.25,1.5
50 shadow-top-lower-lock leaf K 0t 946,-641.25,6.5,141.25,1.5 960,-641.25,6.5,141.25,1.5
50 shadow-top-upper-hinge leaf K 0t 1886,-258.75,6.5,141.25,1.5 1900,-258.75,6.5,141.25,1.5
50 shadow-top-upper-lock leaf K 0t 1886,-641.25,6.5,141.25,1.5 1900,-641.25,6.5,141.25,1.5
50 shadow-side-lower-hinge leaf K 0t 200,-124.5,6.5,7,1.5 946,-124.5,6.5,7,1.5
50 shadow-side-lower-lock leaf K 0t 200,-507,6.5,7,1.5 946,-507,6.5,7,1.5
50 shadow-side-upper-hinge leaf K 0t 1120,-124.5,6.5,7,1.5 1886,-124.5,6.5,7,1.5
50 shadow-side-upper-lock leaf K 0t 1120,-507,6.5,7,1.5 1886,-507,6.5,7,1.5
100 shadow-top-lower-hinge leaf K 0t 936,-258.75,5.5,141.25,2.5 960,-258.75,5.5,141.25,2.5
100 shadow-top-lower-lock leaf K 0t 936,-641.25,5.5,141.25,2.5 960,-641.25,5.5,141.25,2.5
100 shadow-top-upper-hinge leaf K 0t 1876,-258.75,5.5,141.25,2.5 1900,-258.75,5.5,141.25,2.5
100 shadow-top-upper-lock leaf K 0t 1876,-641.25,5.5,141.25,2.5 1900,-641.25,5.5,141.25,2.5
50 hinge-low-leaf leaf K/2 2 250,0,0,7.5,7.5 320,0,0,7.5,7.5
50 hinge-mid-leaf leaf K/2 2 1005,0,0,7.5,7.5 1075,0,0,7.5,7.5
50 hinge-top-leaf leaf K/2 2 1760,0,0,7.5,7.5 1830,0,0,7.5,7.5
50 plate-pull leaf D 1 899,-824.5,-10.5,21,4 1129,-824.5,-10.5,21,4
50 plate-push leaf D 1 899,-824.5,37.5,21,4 1129,-824.5,37.5,21,4
100 plate-pull leaf K 1 899,-824.5,-11.5,21,5 1129,-824.5,-11.5,21,5
100 plate-push leaf K 1 899,-824.5,38.5,21,5 1129,-824.5,38.5,21,5
50 lock-forend leaf K 2t 912,-893.5,13.5,1.5,10 1147,-893.5,13.5,1.5,10
50 flake-lock-stile-high leaf L 0t 1190,-852,-7.5,14,1.5 1262,-846,-7.5,26,1.5
50 flake-lock-stile-low leaf L 0t 800,-868,-7.5,18,1.5 872,-874,-7.5,10,1.5
50 flake-lock-rail leaf L 0t 1010,-560,-7.5,48,1.5 1052,-575,-7.5,22,1.5
50 flake-hinge-stile leaf L 0t 1420,-60,-7.5,12,1.5 1530,-52,-7.5,24,1.5
50 flake-top-rail leaf L 0t 1936,-300,-7.5,60,1.5 1978,-322,-7.5,28,1.5
100 flake-lock-stile-high leaf L 0t 1180,-848,-9,22,2.5 1290,-842,-9,38,2.5
100 flake-top-rail leaf L 0t 1925,-300,-9,75,2.5 1995,-325,-9,40,2.5
50 scuff-band leaf L 0t 30,-450,-7.5,420,1.5 120,-470,-7.5,330,1.5
100 scuff-band leaf L 0t 30,-450,-9,420,2.5 125,-470,-9,330,2.5
200 leaf leaf W 0 0,-450,13.5,442.5,20 2010,-450,13.5,442.5,20
200 panel-lower-hinge leaf L 0 200,-258.75,13.5,141.25,27 960,-258.75,13.5,141.25,27
200 panel-lower-lock leaf L 0 200,-641.25,13.5,141.25,27 960,-641.25,13.5,141.25,27
200 panel-upper-hinge leaf L 0 1120,-258.75,13.5,141.25,27 1900,-258.75,13.5,141.25,27
200 panel-upper-lock leaf L 0 1120,-641.25,13.5,141.25,27 1900,-641.25,13.5,141.25,27
200 lever-pull lever K 1 0,0,-36,15,15 115,0,-36,15,15
200 lever-push lever K 1 0,0,36,15,15 115,0,36,15,15
500 leaf leaf W 0 0,-450,13.5,442.5,37.5 2010,-450,13.5,442.5,37.5
500 lever-pull lever K 1 0,0,-65,37.5,27.5 115,0,-65,37.5,27.5
500 lever-push lever K 1 0,0,65,37.5,27.5 115,0,65,37.5,27.5
"""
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
    """🖌️ As the library stroke, with the true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def depth(k,bone,points):
    """📏️ The paint order of points on the leaning door set: in the elevation the pull face lies on top, above the posts (0.22) and under the stop batten (0.45); in the front view the lock side; in the plan the pull face above the rack (2.05) and the head pieces above the leaf."""
    world=[k.W(bone,p) for p in points]
    inner=[k.local("frame",p) for p in world]
    out=max(-p[2] for p in inner)
    return (0.23+out,max(p[0] for p in world),3+max(p[1] for p in inner) if bone=="frame" else 2.2+out)
def leans(k,s,materials,table):
    """🪜️ Parts of the leaning door set, typed in the frame of their bone in millimetres: sections `u,v,w,half v,half w` along the bone; `K/2` is a round part, a slot ending in `t` a mark on a face."""
    for row in table.strip().splitlines():
        limits,id,bone,ink,slot,sections=row.strip().split(maxsplit=5)
        if s not in limits.split("/"):
            continue
        rows=[tuple(float(v)/1000 for v in section.split(",")) for section in sections.split()]
        corners=[(u,v+a*hv,w+b*hw) for u,v,w,hv,hw in rows for a in (-1,1) for b in (-1,1)]
        k.limb(id,bone,SWATCH[ink[0]],rows,e=int(ink[2:] or 12),z=depth(k,bone,corners),material=materials[int(slot[0])],role="texture" if slot.endswith("t") else "body")
def mark(k,id,bone,ink,material,ends,role="texture"):
    """🖌️ A tapered stroke or a round bar on the leaning door set: two ends `u,v,w,radius` in the frame of the bone in millimetres."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in end.split(",")[:3]),float(end.split(",")[3])/1000) for end in ends.split()]
    near=depth(k,bone,[a,b])
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(v+max(r,t) for v in near),role=role,local=True,material=material)
def figure(k,s):
    plates(k,s,M,PLATES)
    leans(k,s,M,LEANS)
    if s=="50":
        mark(k,"lever-pull-neck","lever","K",M[1],"0,0,-28,8 0,0,-52,8",role="body")
        mark(k,"lever-pull","lever","K",M[1],"0,0,-52,9 115,0,-52,9",role="body")
        mark(k,"lever-push-neck","lever","K",M[1],"0,0,28,8 0,0,52,8",role="body")
        mark(k,"lever-push","lever","K",M[1],"0,0,52,9 115,0,52,9",role="body")
        mark(k,"keyhole","leaf","K",M[1],"980,-824.5,-15,6 956,-824.5,-15,0")
        mark(k,"scuff-1","leaf","K",M[0],"62,-190,-9,5 86,-520,-9,0")
        mark(k,"scuff-2","leaf","K",M[0],"98,-390,-9,4 110,-650,-9,0")
        mark(k,"scuff-3","leaf","K",M[0],"44,-570,-9,5 60,-840,-9,0")
        mark(k,"screw-hole-1","leaf","K",M[0],"1500,-450,-7,6 1514,-450,-7,0")
        mark(k,"screw-hole-2","leaf","K",M[0],"1560,-450,-7,6 1574,-450,-7,0")
        mark(k,"nail-hole-hinge-low","jamb-hinge","K",M[0],"600,45,-96.5,6 614,45,-96.5,0")
        mark(k,"nail-hole-hinge-high","jamb-hinge","K",M[0],"1500,38,-96.5,6 1514,38,-96.5,0")
        mark(k,"nail-hole-lock-low","jamb-lock","K",M[0],"520,-48,-96.5,6 534,-48,-96.5,0")
        mark(k,"nail-hole-lock-high","jamb-lock","K",M[0],"1640,-36,-96.5,6 1654,-36,-96.5,0")
        stroke(k,"bearer-grain-1","rack","K",M[4],"98,30,-447,4 172,40,-447,0")
        stroke(k,"bearer-grain-2","rack","K",M[4],"1030,46,-447,4 1102,36,-447,0")
    if s=="100":
        mark(k,"lever-pull","lever","K",M[1],"0,0,-43,10 115,0,-43,10",role="body")
        mark(k,"lever-push","lever","K",M[1],"0,0,43,10 115,0,43,10",role="body")
        mark(k,"scuff","leaf","K",M[0],"70,-180,-12,10 100,-760,-12,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
