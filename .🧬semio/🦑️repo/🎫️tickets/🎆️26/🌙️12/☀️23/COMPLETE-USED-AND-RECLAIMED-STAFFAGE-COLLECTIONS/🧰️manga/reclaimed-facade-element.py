"""🪟️ A tall unitised facade element stands on two timber pads in a black steel stillage: white caps, a black pane with one glint over a toned, scratched spandrel sheet, two hooks at the head."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-facade-element"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["anodised-aluminium","inner-aluminium","float-glass","coated-aluminium-sheet","galvanised-steel","bracket-aluminium","epdm","polyamide","stillage-steel","rubber-strip","pad-softwood"]
NOTES=text("A tall unitised facade element stands on two timber pads in a black steel stillage: white caps, a black pane with one glint over a toned, scratched spandrel sheet, two hooks at the head.","Ein hohes Elementfassaden-Element steht auf zwei Kanthölzern in einem schwarzen Stahlgestell: weiße Deckschalen, eine schwarze Scheibe mit einem Glanzlicht über dem getönten, zerkratzten Brüstungsblech, zwei Haken am Kopf.")
DECISIONS=bilingual_decisions([["White 40 mm caps and 60 mm transom before toned inner profiles, black pane with two glint bands, toned spandrel sheet with scratches, dent and run-off strokes, dark tray on the room side, black break edge, hooks with lip and jacking bolt, gasket cords, tape, foil, sealant, blind holes and lifting holes; black stillage with dark rubber strips, toned pads.","Weiße 40-mm-Deckschalen und 60-mm-Riegel vor getönten Innenprofilen, schwarze Scheibe mit zwei Glanzbändern, getöntes Brüstungsblech mit Kratzern, Delle und Ablaufstrichen, dunkle Wanne auf der Raumseite, schwarze Trennkante, Haken mit Nase und Justierschraube, Dichtungsschnüre, Klebeband, Folie, Dichtstoff, Befestigungs- und Hebebohrungen; schwarzes Gestell mit dunklen Gummistreifen, getönte Unterlagen."],["The 40 mm caps are black strokes around the black pane before toned inner profiles, the 60 mm transom stays white over the toned spandrel sheet, the tray is dark on the room side; one glint, tape, two scratch strokes and the dent; hooks as arm and lip.","Die 40-mm-Deckschalen sind schwarze Striche um die schwarze Scheibe vor getönten Innenprofilen, der 60-mm-Riegel bleibt weiß über dem getönten Brüstungsblech, die Wanne ist raumseitig dunkel; ein Glanzlicht, Klebeband, zwei Kratzer und die Delle; Haken als Arm und Nase."],["One black slab with the spandrel as the one tone on both faces, one glint and a white light plane on head and mullion side that parts it from the stillage of black strokes.","Eine schwarze Platte mit der Brüstung als einzigem Ton auf beiden Seiten, einem Glanzlicht und einer weißen Lichtfläche an Kopf und Pfostenseite, die sie vom Gestell aus schwarzen Strichen trennt."],["A sign: black pane over a white spandrel between black runners, posts and braces.","Ein Zeichen: schwarze Scheibe über weißer Brüstung zwischen schwarzen Kufen, Pfosten und Streben."]],["True 1.35 by 3.50 m element of 150 mm depth with the transom at a third of the height, on 80 mm pads in the 1.2 m deep stillage; drawn upright, the stored pose leans it 4 degrees.","Wahres Element 1,35 mal 3,50 m mit 150 mm Tiefe und dem Riegel auf einem Drittel der Höhe, auf 80-mm-Unterlagen im 1,2 m tiefen Gestell; aufrecht gezeichnet, die Lagerpose neigt es um 4 Grad."],["Glazing gaskets, cap joints, bracket screws, screw channels, mineral wool; the stillage does not show through the black pane; the hanging gasket cord lies before the left mullion.","Glasdichtungen, Deckschalenstöße, Konsolenschrauben, Schraubkanäle, Mineralwolle; das Gestell scheint nicht durch die schwarze Scheibe; die hängende Dichtungsschnur liegt vor dem linken Pfosten."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50 runner-a stillage K z/12 8 30,40,-250,40,40 30,40,950,40,40
50 runner-b stillage K z/12 8 1320,40,-250,40,40 1320,40,950,40,40
50 sole-beam stillage K x/12 8 70,40,-35,40,40 1280,40,-35,40,40
50 rear-beam stillage K x/12 8 70,40,910,40,40 1280,40,910,40,40
50 post-a stillage K y/12 8 30,80,109,30,30 30,2600,286,30,30
50 post-b stillage K y/12 8 1320,80,109,30,30 1320,2600,286,30,30
50 strip-a stillage D y/12 9 30,450,100,25,5 30,2550,247,25,5
50 strip-b stillage D y/12 9 1320,450,100,25,5 1320,2550,247,25,5
50 brace-a stillage K y/12 8 30,80,895,30,35 30,1950,279,30,12
50 brace-b stillage K y/12 8 1320,80,895,30,35 1320,1950,279,30,12
50 top-rail stillage K x/12 8 0,2630,286,30,30 1350,2630,286,30,30
50 pad-a pad-a L z/12 10 30,120,-172,40,40 30,120,78,40,40
50 pad-b pad-b L z/12 10 1320,120,-172,40,40 1320,120,78,40,40
50 mullion-l element W y/12 0 20,160,-54,20,21 20,3660,-54,20,21
50 mullion-r element W y/12 0 1330,160,-54,20,21 1330,3660,-54,20,21
50 sill element W y/12 0 675,160,-54,635,21 675,200,-54,635,21
50 transom element W y/12 0 675,1220,-54,635,21 675,1280,-54,635,21
50 head element W y/12 0 675,3620,-54,635,21 675,3660,-54,635,21
50 mullion-l-room element L y/12 1 20,160,21,20,54 20,3660,21,20,54
50 mullion-r-room element L y/12 1 1330,160,21,20,54 1330,3660,21,20,54
50 sill-room element L y/12 1 675,160,21,635,54 675,200,21,635,54
50 transom-room element L y/12 1 675,1220,21,635,54 675,1280,21,635,54
50 head-room element L y/12 1 675,3620,21,635,54 675,3660,21,635,54
50 glass element K y/12 2 675,1280,-47,635,14 675,3620,-47,635,14
50 sheet element L y/12 3 675,200,-52.5,635,8.5 675,1220,-52.5,635,8.5
50 tray element D y/12 4 675,200,0,635,44 675,1220,0,635,44
50 break-edge element K y/12 7 1353,160,-54,3,21 1353,3660,-54,3,21
50 interlock-leg element K y/12 1 1354,160,4,4,4 1354,3660,4,4,4
50 hook-plate-a element K y/12 5 20,3360,95,8,20 20,3540,95,8,20
50 hook-arm-a element K z/12 5 20,3510,75,8,30 20,3510,195,8,30
50 hook-lip-a element K y/12 5 20,3430,185,8,10 20,3480,185,8,10
50 jacking-bolt-a element K y/2 5 20,3460,145,6,6 20,3564,145,6,6
50 hook-plate-b element K y/12 5 1330,3360,95,8,20 1330,3540,95,8,20
50 hook-arm-b element K z/12 5 1330,3510,75,8,30 1330,3510,195,8,30
50 hook-lip-b element K y/12 5 1330,3430,185,8,10 1330,3480,185,8,10
50 jacking-bolt-b element K y/2 5 1330,3460,145,6,6 1330,3564,145,6,6
50 gasket-head element K x/2 6 200,3666,10,6,6 950,3666,10,6,6
50 gasket-loose element K y/2 6 22,3130,-80,5,5 26,3330,-80,5,5 40,3480,-80,5,5
100 runner-a stillage K z/12 8 30,40,-250,40,40 30,40,950,40,40
100 runner-b stillage K z/12 8 1320,40,-250,40,40 1320,40,950,40,40
100 sole-beam stillage K x/12 8 70,40,-35,40,40 1280,40,-35,40,40
100 rear-beam stillage K x/12 8 70,40,910,40,40 1280,40,910,40,40
100 post-a stillage K y/12 8 30,80,109,30,35 30,2600,286,30,35
100 post-b stillage K y/12 8 1320,80,109,30,35 1320,2600,286,30,35
100 brace-a stillage K y/12 8 30,80,895,30,35 30,1950,280,30,14
100 brace-b stillage K y/12 8 1320,80,895,30,35 1320,1950,280,30,14
100 top-rail stillage K x/12 8 0,2630,286,30,30 1350,2630,286,30,30
100 pad-a pad-a L z/12 10 30,120,-172,40,40 30,120,78,40,40
100 pad-b pad-b L z/12 10 1320,120,-172,40,40 1320,120,78,40,40
100 mullion-l element K y/12 0 20,160,-54,20,21 20,3660,-54,20,21
100 mullion-r element K y/12 0 1330,160,-54,20,21 1330,3660,-54,20,21
100 sill element K y/12 0 675,160,-54,635,21 675,200,-54,635,21
100 head element K y/12 0 675,3620,-54,635,21 675,3660,-54,635,21
100 transom element W y/12 0 675,1220,-54,635,21 675,1280,-54,635,21
100 mullion-l-room element L y/12 1 20,160,21,20,54 20,3660,21,20,54
100 mullion-r-room element L y/12 1 1330,160,21,20,54 1330,3660,21,20,54
100 sill-room element L y/12 1 675,160,21,635,54 675,200,21,635,54
100 transom-room element L y/12 1 675,1220,21,635,54 675,1280,21,635,54
100 head-room element L y/12 1 675,3620,21,635,54 675,3660,21,635,54
100 glass element K y/12 2 675,1280,-47,635,14 675,3620,-47,635,14
100 sheet element L y/12 3 675,200,-52,635,9 675,1220,-52,635,9
100 tray element D y/12 4 675,200,0,635,43 675,1220,0,635,43
100 hook-arm-a element K z/12 5 20,3510,75,8,30 20,3510,195,8,30
100 hook-lip-a element K y/12 5 20,3420,185,8,10 20,3480,185,8,10
100 hook-arm-b element K z/12 5 1330,3510,75,8,30 1330,3510,195,8,30
100 hook-lip-b element K y/12 5 1330,3420,185,8,10 1330,3480,185,8,10
200 runner-a stillage K z/12 8 30,40,-250,40,40 30,40,950,40,40
200 runner-b stillage K z/12 8 1320,40,-250,40,40 1320,40,950,40,40
200 sole-beam stillage K x/12 8 70,40,-35,40,40 1280,40,-35,40,40
200 rear-beam stillage K x/12 8 70,40,910,40,40 1280,40,910,40,40
200 post-a stillage K y/12 8 30,80,105,30,35 30,2600,281,30,35
200 post-b stillage K y/12 8 1320,80,105,30,35 1320,2600,281,30,35
200 brace-a stillage K y/12 8 30,80,895,30,35 30,1950,285,30,20
200 brace-b stillage K y/12 8 1320,80,895,30,35 1320,1950,285,30,20
200 top-rail stillage K x/12 8 0,2630,286,30,30 1350,2630,286,30,30
200 pad-a pad-a K z/12 10 30,120,-172,40,40 30,120,78,40,40
200 pad-b pad-b K z/12 10 1320,120,-172,40,40 1320,120,78,40,40
200 slab element K y/12 0 675,160,0,675,75 675,3660,0,675,75
200 spandrel element L y/12 3 675,200,-80,635,5 675,1220,-80,635,5
200 spandrel-room element L y/12 4 675,200,80,635,5 675,1220,80,635,5
200 side-light element W y/12 1 1354,160,0,4,75 1354,3660,0,4,75
200 head-light element W y/12 1 675,3660,0,675,75 675,3668,0,675,75
500 runner-a stillage K z/12 8 30,40,-250,40,40 30,40,950,40,40
500 runner-b stillage K z/12 8 1320,40,-250,40,40 1320,40,950,40,40
500 sole-beam stillage K x/12 8 70,40,-35,40,40 1280,40,-35,40,40
500 post-a stillage K y/12 8 30,80,105,30,35 30,2640,281,30,35
500 post-b stillage K y/12 8 1320,80,105,30,35 1320,2640,281,30,35
500 brace-a stillage K y/12 8 30,80,895,30,35 30,1950,290,30,25
500 brace-b stillage K y/12 8 1320,80,895,30,35 1320,1950,290,30,25
500 pad-a pad-a K z/12 10 30,120,-172,40,40 30,120,78,40,40
500 pad-b pad-b K z/12 10 1320,120,-172,40,40 1320,120,78,40,40
500 pane element K y/12 2 675,1220,0,675,75 675,3660,0,675,75
500 spandrel element W y/12 3 675,160,0,675,75 675,1220,0,675,75
"""
MARKS="""
50 glint-a element W y/12 2 360,1900,-62.5,55,1.5 760,2780,-62.5,55,1.5
50 glint-b element W y/12 2 570,1840,-62.5,16,1.5 810,2380,-62.5,16,1.5
50 tape element W x/12 2 140,3396,-62.5,42,1.5 360,3414,-62.5,42,1.5
50 foil element K y/12 0 20,3490,-76,12,1 17,3600,-76,7,1
50 dent element K y/12 3 588,432,-62.5,58,1.5 562,538,-62.5,16,1.5
50 hole-a element K z/2 0 300,1250,-77,8,8 300,1250,-74,8,8
50 hole-b element K z/2 0 1050,1250,-77,8,8 1050,1250,-74,8,8
50 lift-hole-r element K x/2 1 1349,3600,21,11,11 1352,3600,21,11,11
50 lift-hole-l element K x/2 1 -2,3600,21,11,11 1,3600,21,11,11
100 glint element W y/12 2 400,1900,-64,60,3 800,2780,-64,60,3
100 tape element W x/12 2 140,3396,-64,45,3 360,3414,-64,45,3
100 dent element K y/12 3 590,430,-64,62,3 560,540,-64,20,3
200 glint element W y/12 2 420,1900,-80,60,5 820,2780,-80,60,5
"""
STROKES="""
50 sealant-l element K 0 6,560,-76,5 6,2060,-76,0
50 sealant-r element K 0 1344,3460,-76,5 1344,1660,-76,0
50 streak-1 element K 3 362,1214,-62,5 362,1125,-62,0
50 streak-2 element K 3 712,1214,-62,5 712,1075,-62,0
50 streak-3 element K 3 992,1214,-62,5 992,1025,-62,0
50 scratch-a1 element K 3 300,1010,-62,5 420,840,-62,0
50 scratch-a2 element K 3 350,1030,-62,5 490,830,-62,0
50 scratch-a3 element K 3 410,1000,-62,5 510,860,-62,0
50 scratch-b1 element K 3 960,500,-62,5 1060,360,-62,0
50 scratch-b2 element K 3 1020,510,-62,5 1130,350,-62,0
50 shackle-wear element K 1 1351,3624,2,4 1351,3628,38,0
50 grain-a pad-a K 10 18,104,-173,4 46,138,-173,0
50 grain-b pad-b K 10 1308,104,-173,4 1336,138,-173,0
100 scratch-1 element K 3 330,1020,-62,10 470,820,-62,0
100 scratch-2 element K 3 430,1030,-62,10 560,845,-62,0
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
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def figure(k,s):
    plates(k,s,M,PLATES)
    for row in MARKS.strip().splitlines():
        scale,id,bone,ink,axis,slot,sections=row.split(maxsplit=6)
        if scale==s:
            axis,_,exponent=axis.partition("/")
            profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=float(exponent),role="texture")
    for row in STROKES.strip().splitlines():
        scale,id,bone,ink,slot,ends=row.split(maxsplit=5)
        if scale==s:
            stroke(k,id,bone,ink,M[int(slot)],ends)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
