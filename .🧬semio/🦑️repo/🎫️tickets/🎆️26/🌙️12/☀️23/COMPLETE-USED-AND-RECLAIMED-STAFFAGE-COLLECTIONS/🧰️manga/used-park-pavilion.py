"""🏯️ An eight-sided larch pavilion on a concrete plinth: black shadow sides and white light sides of the shingle roof under hip bands, a dark zinc cone and a white onion finial; black knee braces arch every bay, a black baluster band runs over the bench line."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-park-pavilion"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["larch-weathered","larch-sheltered","larch-worn","shingle-weathered","shingle-fresh","moss","zinc-weathered","steel-galvanised","concrete-weathered"]
NOTES=text("An eight-sided larch pavilion on a concrete plinth: black shadow sides and white light sides of the shingle roof under hip bands, a dark zinc cone and a white onion finial; black knee braces arch every bay, a black baluster band runs over the bench line.","Ein achteckiger Lärchenpavillon auf einem Betonsockel: schwarze Schatten- und weiße Lichtseiten des Schindeldachs unter Gratbändern, ein dunkler Zinkkegel und eine weiße Zwiebelspitze; schwarze Kopfbänder wölben jedes Feld, ein schwarzes Stabband läuft über der Banklinie.")
DECISIONS=bilingual_decisions([["Roof sides ahead and left black, the two half-turned sides toned, the rest white, with course strokes, hip bands in the opposite ink, dark moss on the back sides and the white fresh patch on the toned side; toned wall plates on white posts (the two in shadow toned) with black shoes, braces, rafter tails and hip tails; white seats with black joints on black legs, white top rail over eleven black balusters per bay; initials, heart, tag and drying checks as tapered strokes; toned worn patch at the entrance.","Dachseiten vorn und links schwarz, die zwei halb abgewandten getönt, die übrigen weiß, mit Schindelstrichen, Gratbändern in der Gegenfarbe, dunklem Moos auf den Rückseiten und dem weißen frischen Flicken auf der getönten Seite; getönte Rähme auf weißen Pfosten (die zwei im Schatten getönt) mit schwarzen Schuhen, Kopfbändern, Sparren- und Gratsparrenköpfen; weiße Sitze mit schwarzen Fugen auf schwarzen Beinen, weißer Handlauf über elf schwarzen Stäben je Feld; Initialen, Herz, Tag und Trockenrisse als spitze Striche; getönte Trittmulde am Eingang."],["Roof sides in three inks with one course stroke each, hip bands, moss and fresh patch; toned plates on white posts, black braces and rafter tails; white seats on black legs, white top rail over six black balusters per bay.","Dachseiten in drei Tönen mit je einem Schindelstrich, Gratbänder, Moos und frischer Flicken; getönte Rähme auf weißen Pfosten, schwarze Kopfbänder und Sparrenköpfe; weiße Sitze auf schwarzen Beinen, weißer Handlauf über sechs schwarzen Stäben je Feld."],["Black and white roof sides with the two toned ones, hip bands, moss as the local dark, white patch; posts, plates and braces as black strokes, the balusters as one black band per bay under a black rail, black seat slabs.","Schwarze und weiße Dachseiten mit den zwei getönten, Gratbänder, Moos als lokales Dunkel, weißer Flicken; Pfosten, Rähme und Kopfbänder als schwarze Striche, die Stäbe als ein schwarzes Band je Feld unter schwarzem Handlauf, schwarze Sitzplatten."],["A sign: three black and five white roof sides with the patch as the one tone and black moss, a black cone with a spike, black posts and plates, one black band per bay, on the white plinth.","Ein Zeichen: drei schwarze und fünf weiße Dachseiten mit dem Flicken als einzigem Ton und schwarzem Moos, ein schwarzer Kegel mit Spitze, schwarze Pfosten und Rähme, ein schwarzes Band je Feld, auf dem weißen Sockel."]],["True 4.9 m eave width over a 4.4 m plinth, 35 degree roof from 2.34 m eave to the 4.5 m finial tip, 140 mm posts on a 4.18 m circle; the roof is as high as the open storey below it.","Wahre 4,9 m Traufbreite über 4,4 m Sockel, 35-Grad-Dach von 2,34 m Traufe bis zur 4,5 m hohen Spitze, 140-mm-Pfosten auf einem 4,18-m-Kreis; das Dach ist so hoch wie das offene Geschoss darunter."],["Single shingles, boarding as a layer of its own, bench bearers and ledgers, tenons and birdsmouths, the profile of the pendant from 1:100 on; the plan is a roof plan.","Einzelne Schindeln, die Schalung als eigene Lage, Bankträger und Streichbalken, Zapfen und Kerven, das Profil des Hängezapfens ab 1:100; die Draufsicht ist eine Dachaufsicht."])
VOLUME_DECISIONS=DECISIONS
AXES={"up":((1,0,0),(0,0,1),(0,-1,0)),"along":((1,0,0),(0,1,0),(0,0,1)),"radial":((0,1,0),(0,0,1),(1,0,0))}
ORDER={}
PANEL={"50":"KKKLWWWL","100":"KKKLWWWL","200":"KKKLWWWL","500":"KKKWWWWW"}
BAND="WWWKKKKW"
PLINTH=((0.9113,2.2),(2.2,0.9113),(2.2,-0.9113),(0.9113,-2.2),(-0.9113,-2.2),(-2.2,-0.9113),(-2.2,0.9113),(-0.9113,2.2))
def world(angle,p):
    """🧭️ A point typed in the frame of one side (out from the centre, up, along the side to the left) in rest-pose metres; side k looks out at 45 k degrees from ahead towards the left."""
    c,s=math.cos(math.radians(angle)),math.sin(math.radians(angle))
    return (p[0]*c-p[2]*s,p[1],p[0]*s+p[2]*c)
def piece(k,id,bone,ink,slot,angle,kind,sections,exp=12,role="body",on=None,order=None,d3=True):
    """🪚️ A member of one side: `up` stands (half out, half along), `along` runs the side (half out, half up), `radial` runs out from the centre (half up, half along); sections `(out, up, along, half, half)` in metres keep their typed planes, so a rising centre line makes a raked or sheared member."""
    axes=[world(angle,a) for a in AXES[kind]]
    f=k.frames[bone]
    points=[world(angle,s[:3]) for s in sections]
    points=[(p[0],p[1]+k.lift[1],p[2]) for p in points]
    corners=[tuple(p[i]+a*s[3]*axes[0][i]+b*s[4]*axes[1][i] for i in range(3)) for p,s in zip(points,sections) for a in (-1,1) for b in (-1,1)]
    z=order or (tuple(v+0.002 for v in ORDER[on]) if on else (max(-c[2] for c in corners),max(c[0] for c in corners),max(c[1] for c in corners)))
    ORDER[id]=z
    if k.m and d3:
        turn=_quat([[axes[j][i] for j in range(3)] for i in range(3)])
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":[{"at":list(p),"rx":s[3],"ry":s[4],"exponent":exp,"rotation":turn} for p,s in zip(points,sections)],"capStart":True,"capEnd":True},role=role,material=M[slot])
    if k.a:
        turn=_quat([[_dot(f[axis],axes[j]) for j in range(3)] for axis in "uvw"])
        k._shape(z,id,bone,SWATCH[ink],role,None,[{"at":k.local(bone,p),"rx":s[3],"ry":s[4],"exponent":exp,"rotation":turn} for p,s in zip(points,sections)])
def mark(k,id,bone,ink,slot,angle,a,b,r,on,views="efp"):
    """🖌️ A tapered stroke on a face of a member, typed in the frame of its side; it is drawn in the views that see that face."""
    a,b=[world(angle,p) for p in (a,b)]
    a,b=[(p[0],p[1]+k.lift[1],p[2]) for p in (a,b)]
    z=tuple(v+0.004 if view in views else None for v,view in zip(ORDER[on],"efp"))
    k.cone(id,bone,SWATCH[ink],a,b,r,0.0,z=z,material=M[slot],role="texture")
def top(out):
    """⛰️ The height of the shingle face over a side at a distance out from the centre: 35 degrees from the 2.377 m eave at 2.45 m."""
    return 4.093-0.7004*out
def roof(k,s):
    inks=PANEL[s]
    for i in range(8):
        piece(k,f"shingles-{i}",f"roof-{i}",inks[i],3,45*i,"radial",[(0.0,4.0745,0,0.0185,0.001),(2.45,2.3585,0,0.0185,1.015)])
    for i in range(8):
        hip=22.5+45*i
        if s!="500":
            piece(k,f"hip-band-{i}",f"roof-{i}",BAND[i],3,hip,"radial",[(0.25,3.963,0,0.02,0.075),(2.62,2.4296,0,0.02,0.075)],order=tuple(max(a,b)+0.002 for a,b in zip(ORDER[f"shingles-{i}"],ORDER[f"shingles-{(i+1)%8}"])))
        if s in ("50","100"):
            piece(k,f"rafter-{i}",f"roof-{i}","K",1,45*i,"radial",[(0.1,3.859,0,0.0975,0.04),(2.42,2.2345,0,0.0975,0.04)])
        if s=="50":
            piece(k,f"hip-rafter-{i}",f"roof-{i}","K",1,hip,"radial",[(0.12,3.855,0,0.1,0.04),(2.6,2.25,0,0.1,0.04)])
    strokes={"50":((2.0,-0.72,0.5,0.012),(1.45,0.5,-0.3,0.012),(0.9,-0.3,0.24,0.012)),"100":((1.7,-0.6,0.5,0.02),)}.get(s,())
    for i in range(8):
        for j,(out,start,end,r) in enumerate(strokes):
            mark(k,f"course-{i}-{j}",f"roof-{i}","W" if inks[i]=="K" else "K",3,45*i,(out,top(out)+0.003,start),(out,top(out)+0.003,end),r,f"shingles-{i}")
    moss="K" if s=="500" else "D"
    piece(k,"moss-4","roof-4",moss,5,180,"radial",[(1.78,top(1.78)+0.006,0.05,0.008,0.16),(2.1,top(2.1)+0.006,-0.08,0.008,0.62),(2.42,top(2.42)+0.006,0,0.008,0.95)],on="shingles-4")
    piece(k,"moss-3","roof-3",moss,5,135,"radial",[(1.5,top(1.5)+0.006,0.1,0.008,0.1),(2.0,top(2.0)+0.006,0.22,0.008,0.5),(2.42,top(2.42)+0.006,0.1,0.008,0.82)],on="shingles-3")
    piece(k,"moss-5","roof-5",moss,5,225,"radial",[(1.9,top(1.9)+0.006,-0.3,0.008,0.2),(2.42,top(2.42)+0.006,-0.2,0.008,0.7)],on="shingles-5")
    if s in ("50","100"):
        piece(k,"moss-2","roof-2","D",5,90,"radial",[(2.02,top(2.02)+0.006,0.72,0.008,0.05),(2.4,top(2.4)+0.006,0.72,0.008,0.24)],on="shingles-2")
    piece(k,"fresh-patch","roof-7","L" if s=="500" else "W",4,315,"radial",[(1.3,top(1.3)+0.006,-0.08,0.008,0.38),(2.05,top(2.05)+0.006,-0.08,0.008,0.38)],on="shingles-7")
def crown(k,s):
    cap="D" if s in ("50","100") else "K"
    piece(k,"apex-cap","finial",cap,6,0,"up",[(0,3.898,0,0.274,0.274),(0,4.2185,0,0.004,0.004)],exp=2,order=(2.47,2.47,4.22))
    if s=="500":
        piece(k,"finial","finial","K",0,0,"up",[(0,4.2,0,0.06,0.06),(0,4.5025,0,0.004,0.004)],exp=2,order=(2.48,2.48,4.51))
    else:
        piece(k,"finial","finial","W" if s in ("50","100") else "K",0,0,"up",[(0,4.1225,0,0.06,0.06),(0,4.2525,0,0.05,0.05),(0,4.3325,0,0.09,0.09),(0,4.4125,0,0.05,0.05),(0,4.5025,0,0.004,0.004)],exp=2,order=(2.48,2.48,4.51))
        piece(k,"king","king","L" if s in ("50","100") else "K",1,22.5,"up",[(0,3.3 if s=="50" else 3.2,0,0.11,0.11),(0,3.95,0,0.11,0.11)],exp=4)
    if s=="50":
        piece(k,"king-pendant","king","K",1,0,"up",[(0,3.14,0,0.004,0.004),(0,3.17,0,0.045,0.045),(0,3.21,0,0.06,0.06),(0,3.25,0,0.045,0.045),(0,3.27,0,0.03,0.03),(0,3.3,0,0.08,0.08)],exp=2)
def frame(k,s):
    fine=s in ("50","100")
    for i in range(4):
        piece(k,f"slab-{i}","slab","W",8,45*i,"up",[(0,0,0,2.2,0.9113),(0,0.1,0,2.2,0.9113)],d3=False)
    if k.m:
        k.m.ext("slab","slab","white","top",PLINTH,0.0,0.1,material=M[8])
    if fine:
        piece(k,"worn-hollow","slab","L",8,0,"up",[(1.72,0.099,-0.06,0.4,0.42),(1.72,0.103,-0.06,0.4,0.42)],exp=3)
    for i in range(8):
        at=22.5+45*i
        piece(k,f"post-{i}",f"post-{i}",("L" if i<2 else "W") if fine else "K",0,at,"up",[(2.089,0.15 if fine else 0.1,0,0.07,0.07),(2.089,2.3,0,0.07,0.07)])
        if fine:
            piece(k,f"shoe-stem-{i}",f"post-{i}","K",7,at,"up",[(2.089,0.1,0,0.03,0.03),(2.089,0.15,0,0.03,0.03)])
        if s=="50":
            piece(k,f"shoe-plate-{i}",f"post-{i}","K",7,at,"up",[(2.089,0.1,0,0.08,0.08),(2.089,0.11,0,0.08,0.08)])
        piece(k,f"beam-{i}",f"beam-{i}","L" if fine else "K",0,45*i,"radial",[(1.86,2.39,0,0.09,0.77),(2.0,2.39,0,0.09,0.828)])
        if s!="500":
            piece(k,f"brace-{i}-a",f"beam-{i}","K",0,45*i,"along",[(1.93,1.7,-0.74,0.04,0.071),(1.93,2.28,-0.16,0.04,0.071)])
            piece(k,f"brace-{i}-b",f"beam-{i}","K",0,45*i,"along",[(1.93,2.28,0.16,0.04,0.071),(1.93,1.7,0.74,0.04,0.071)])
def bays(k,s):
    for i in range(1,8):
        at=45*i
        if s=="500":
            piece(k,f"band-{i}",f"balusters-{i}","K",0,at,"radial",[(1.87,0.83,0,0.21,0.71),(1.99,0.83,0,0.21,0.76)])
            continue
        piece(k,f"seat-{i}",f"bench-{i}","W" if s!="200" else "K",2,at,"radial",[(1.39,0.5275,0,0.0225,0.567),(1.81,0.5275,0,0.0225,0.741)])
        piece(k,f"rail-top-{i}",f"rail-{i}","W" if s!="200" else "K",0,at,"radial",[(1.87,1.01,0,0.03,0.709),(1.99,1.01,0,0.03,0.759)])
        if s=="200":
            piece(k,f"band-{i}",f"balusters-{i}","K",0,at,"radial",[(1.905,0.8,0,0.18,0.725),(1.955,0.8,0,0.18,0.745)])
            continue
        piece(k,f"rail-low-{i}",f"rail-{i}","K",0,at,"radial",[(1.905,0.655,0,0.035,0.725),(1.955,0.655,0,0.035,0.745)])
        for side,along in (("a",-0.42),("b",0.42)):
            piece(k,f"leg-{i}-{side}",f"bench-{i}","K",0,at,"up",[(1.46,0.1,along,0.056,0.056),(1.46,0.505,along,0.056,0.056)])
        places=(-0.6,-0.48,-0.36,-0.24,-0.12,0.0,0.12,0.24,0.36,0.48,0.6) if s=="50" else (-0.6,-0.36,-0.12,0.12,0.36,0.6)
        for j,along in enumerate(places):
            piece(k,f"baluster-{i}-{j}",f"balusters-{i}","K",0,at,"up",[(1.93,0.69,along,0.0175,0.0175),(1.93,0.98,along,0.0175,0.0175)])
        if s=="50":
            for j,out in enumerate((1.53,1.67)):
                piece(k,f"seat-joint-{i}-{j}",f"bench-{i}","K",2,at,"along",[(out,0.5505,-out*0.4142+0.012,0.006,0.0015),(out,0.5505,out*0.4142-0.012,0.006,0.0015)],role="texture",on=f"seat-{i}")
def traces(k):
    face=2.16
    for id,post,views,strokes in (
        ("initial-a",6,"e",(((0.995,-0.045),(1.075,-0.025),0.005),((0.995,-0.005),(1.075,-0.025),0.005),((1.025,-0.04),(1.025,-0.012),0.004))),
        ("initial-l",6,"e",(((1.075,0.015),(0.995,0.015),0.005),((0.997,0.012),(0.997,0.05),0.005))),
        ("initial-m",0,"f",(((1.2,-0.052),(1.28,-0.052),0.005),((1.28,-0.052),(1.23,-0.035),0.004),((1.28,-0.018),(1.23,-0.035),0.004),((1.2,-0.018),(1.28,-0.018),0.005))),
        ("initial-k",0,"f",(((1.28,0.0),(1.2,0.0),0.005),((1.24,0.002),(1.28,0.03),0.004),((1.24,0.002),(1.2,0.032),0.004))),
        ("heart",0,"f",(((1.105,0.0),(1.16,-0.03),0.006),((1.105,0.0),(1.16,0.03),0.006))),
        ("tag",5,"e",(((1.42,-0.05),(1.5,0.02),0.007),((1.4,-0.01),(1.47,0.05),0.006))),
        ("check-6",6,"e",(((1.9,0.03),(1.45,0.04),0.005),)),
        ("check-7",7,"ef",(((0.5,-0.02),(0.95,-0.03),0.005),)),
        ("check-0",0,"f",(((2.1,0.035),(1.6,0.025),0.005),)),
        ("check-4",4,"e",(((1.2,-0.03),(1.75,-0.02),0.005),)),
        ("check-2",2,"",(((0.7,0.02),(1.3,0.03),0.005),))):
        for j,(a,b,r) in enumerate(strokes):
            mark(k,f"{id}-{j}",f"post-{post}","K",0,22.5+45*post,(face,a[0],a[1]),(face,b[0],b[1]),r,f"post-{post}",views)
def figure(k,s):
    ORDER.clear()
    frame(k,s)
    bays(k,s)
    roof(k,s)
    crown(k,s)
    if s=="50":
        traces(k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
