"""🪕️ A used trapezoid hammered dulcimer lies tilted on its black scissor stand: white frame with a dark-toned pin block on the shaded side, toned soundboard with two open sound holes over a black inside, two oblique black bridges under black string courses, two black hammers through their rack.

@see ../style-notes-manga.md
@see ../reports/used-hammered-dulcimer.md
"""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-hammered-dulcimer"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["birch-top-aged","birch-plywood","maple-lacquered","maple-bridge","bare-worn","string-steel","nickel-steel","leather-worn","maple-hammer","beech-oiled","cotton-webbing"]
NOTES=text("A used trapezoid hammered dulcimer lies tilted on its black scissor stand: white frame with a dark-toned pin block on the shaded side, toned soundboard with two open sound holes over a black inside, two oblique black bridges under black string courses, two black hammers through their rack.","Ein gebrauchtes trapezförmiges Hackbrett liegt geneigt auf seinem schwarzen Scherenständer: weißer Rahmen mit dunkel getöntem Stimmstock auf der Schattenseite, getönte Decke mit zwei offenen Schalllöchern über schwarzem Inneren, zwei schräge schwarze Stege unter schwarzen Saitenchören, zwei schwarze Hämmer in ihrem Halter.")
DECISIONS=bilingual_decisions([["White long rail and hitch block, dark-toned pin block (its near corner cut off) and short rail on the shaded sides, toned back set between them, black inside under a toned soundboard with two octagonal open sound holes; black side bridges, eight black pins on each block, two oblique black bridges with a white bare strip left of each, seven black string courses, black hammer rack with two three-part black hammers, black leather handle with a white shine, a toned scuff with two scratches on the long rail, two black cleats under the back; black scissor legs with white scuffed feet and white pivot bolts, white rest bars, black stretchers and four black strap halves.","Weiße lange Zarge und Anhängestock, dunkel getönter Stimmstock (vordere Ecke abgeschlagen) und kurze Zarge auf den Schattenseiten, getönter Boden dazwischen, schwarzes Inneres unter getönter Decke mit zwei achteckigen offenen Schalllöchern; schwarze Seitenstege, je acht schwarze Stifte, zwei schräge schwarze Stege mit je einem weißen blanken Streifen links davon, sieben schwarze Saitenchöre, schwarzer Hammerhalter mit zwei dreiteiligen schwarzen Hämmern, schwarzer Ledergriff mit weißem Glanz, getönte Scheuerstelle mit zwei Kratzern auf der langen Zarge, zwei schwarze Leisten unter dem Boden; schwarze Scherenbeine mit weißen abgewetzten Füßen und weißen Gelenkbolzen, weiße Auflagestäbe, schwarze Streben und vier schwarze Gurthälften."],["The same box with the cut corner, six-sided open sound holes, one broad bare strip, four string courses, the pins as one black band, one black stroke for the scuffed rail, hammers in two parts, handle as one block; black legs with white feet, black bars, stretchers and straps.","Derselbe Kasten mit abgeschlagener Ecke, sechseckige offene Schalllöcher, ein breiter blanker Streifen, vier Saitenchöre, die Stifte als ein schwarzes Band, ein schwarzer Strich für die gescheuerte Zarge, Hämmer in zwei Teilen, Griff als ein Block; schwarze Beine mit weißen Füßen, schwarze Stäbe, Streben und Gurte."],["White long rail and both blocks, black short rail on the shaded side, toned back and soundboard with two square open holes over the black inside, two black bridges, three string courses, black rack, one black stroke per hammer, black handle slab; black legs, bars and straps.","Weiße lange Zarge und beide Stöcke, schwarze kurze Zarge auf der Schattenseite, getönter Boden und getönte Decke mit zwei quadratischen offenen Löchern über dem schwarzen Inneren, zwei schwarze Stege, drei Saitenchöre, schwarzer Halter, ein schwarzer Strich je Hammer, schwarze Griffplatte; schwarze Beine, Stäbe und Gurte."],["A sign: white trapezoid plate with a black shaded far edge, one toned top with two black bridges, four broad black legs joined by two black rest bars.","Ein Zeichen: weiße Trapezplatte mit schwarzer Schattenkante hinten, eine getönte Decke mit zwei schwarzen Stegen, vier breite schwarze Beine, verbunden durch zwei schwarze Auflagestäbe."]],["True length, depth, tilt and height of the box and true section and rake of the legs; string courses, pins and worn strips are widened to the pen floor of each scale.","Wahre Länge, Tiefe, Neigung und Höhe des Kastens, wahrer Querschnitt und wahre Neigung der Beine; Saitenchöre, Stifte und blanke Streifen sind auf die Mindeststrichbreite des Maßstabs verbreitert."],["Inner bracing, the single strings of a course, the rosettes, the rack slots and the leather pads of the hammer heads (black on black).","Innere Verstrebung, die einzelnen Saiten eines Chors, die Rosetten, die Schlitze des Halters und die Lederpolster der Hammerköpfe (Schwarz auf Schwarz)."])
VOLUME_DECISIONS=DECISIONS
PARTS="""
50/100 foot-a-r frame-a W y/12 4 body - 270,0,300,11,22.5 270,45,276.7,11,22.5
50/100 foot-a-l frame-a W y/12 4 body - -270,0,300,11,22.5 -270,45,276.7,11,22.5
50/100 foot-b-r frame-b W y/12 4 body - 248,0,-300,11,22.2 248,45,-278.3,11,22.2
50/100 foot-b-l frame-b W y/12 4 body - -248,0,-300,11,22.2 -248,45,-278.3,11,22.2
50/100 leg-a-r frame-a K y/12 9 body - 270,45,276.7,11,22.5 270,875,-152.5,11,22.5
50/100 leg-a-l frame-a K y/12 9 body - -270,45,276.7,11,22.5 -270,875,-152.5,11,22.5
50/100 leg-b-r frame-b K y/12 9 body - 248,45,-278.3,11,22.2 248,955,161.2,11,22.2
50/100 leg-b-l frame-b K y/12 9 body - -248,45,-278.3,11,22.2 -248,955,161.2,11,22.2
200 leg-a-r frame-a K y/12 9 body - 270,0,300,11,22.5 270,875,-152.5,11,22.5
200 leg-a-l frame-a K y/12 9 body - -270,0,300,11,22.5 -270,875,-152.5,11,22.5
200 leg-b-r frame-b K y/12 9 body - 248,0,-300,11,22.2 248,955,161.2,11,22.2
200 leg-b-l frame-b K y/12 9 body - -248,0,-300,11,22.2 -248,955,161.2,11,22.2
500 leg-a-r frame-a K y/12 9 body - 262.5,0,274.5,37.5,48 262.5,875,-178,37.5,48
500 leg-a-l frame-a K y/12 9 body - -262.5,0,274.5,37.5,48 -262.5,875,-178,37.5,48
500 leg-b-r frame-b K y/12 9 body - 187.5,0,-300,37.5,22.5 187.5,103,-275.3,37.5,47 187.5,955,136,37.5,47
500 leg-b-l frame-b K y/12 9 body - -187.5,0,-300,37.5,22.5 -187.5,103,-275.3,37.5,47 -187.5,955,136,37.5,47
50 rest-a frame-a W x/2 9 body - -270,860.7,-145.1,16,16 270,860.7,-145.1,16,16
50 rest-b frame-b W x/2 9 body - -248,941,154.4,16,16 248,941,154.4,16,16
100/200 rest-a frame-a K x/2 9 body - -270,860.7,-145.1,16,16 270,860.7,-145.1,16,16
100/200 rest-b frame-b K x/2 9 body - -248,941,154.4,16,16 248,941,154.4,16,16
500 rest-a frame-a K x/12 9 body - -300,835.6,-163.5,37.5,37.5 300,835.6,-163.5,37.5,37.5
500 rest-b frame-b K x/12 9 body - -225,908.3,107.7,37.5,37.5 225,908.3,107.7,37.5,37.5
50/100 stretcher-a frame-a K x/2 9 body - -270,227,182.6,12,12 270,227,182.6,12,12
50/100 stretcher-b frame-b K x/2 9 body - -248,221.8,-192.9,12,12 248,221.8,-192.9,12,12
50 pivot-bolt-r frame-a W x/2 6 body - 232,600,-10.3,9,9 286,600,-10.3,9,9
50 pivot-bolt-l frame-a W x/2 6 body - -286,600,-10.3,9,9 -232,600,-10.3,9,9
50/100/200 strap-a-r strap-a K w/12 10 body 0.5 120,17,0,22.5,1 120,17,155,22.5,1
50/100/200 strap-a-l strap-a K w/12 10 body 0.5 -120,17,0,22.5,1 -120,17,155,22.5,1
50/100/200 strap-b-r strap-b K w/12 10 body 0.5 120,17,-155,22.5,1 120,17,0,22.5,1
50/100/200 strap-b-l strap-b K w/12 10 body 0.5 -120,17,-155,22.5,1 -120,17,0,22.5,1
50 cleat-1 dulcimer K u/12 2 body 0.9 295,-9,-125,9,11 355,-9,-125,9,11
50 cleat-2 dulcimer K u/12 2 body 0.9 695,-9,-125,9,11 755,-9,-125,9,11
50/100/200 back dulcimer L w/12 1 body 1 525,3,-203,441.3,3 525,3,203,188.7,3
50/100/200 inside dulcimer K w/12 1 texture 1.2 525,7.5,-203,441.3,1.5 525,7.5,203,188.7,1.5
50/100/200 block-left dulcimer W w/12 2 body 2 35,40,-225,35,40 315,40,225,35,40
50/100 rail-far dulcimer D w/12 2 body 2.05 525,40,203,188.7,40 525,40,225,175,40
200 rail-far dulcimer K w/12 2 body 2.05 525,40,203,188.7,40 525,40,225,175,40
50/100/200 rail-near dulcimer W w/30 2 body 2.1 525,40,-225,455,40 525,40,-203,441.3,40
50/100 block-right-chip dulcimer D w/12 2 body 2.2 1000,40,-225,20,40 1002.6,40,-205,35,40
50/100 block-right dulcimer D w/12 2 body 2.2 1002.6,40,-205,35,40 735,40,225,35,40
200 block-right dulcimer W w/12 2 body 2.2 1015,40,-225,35,40 735,40,225,35,40
50/100/200 top-near dulcimer L w/12 0 texture 3/1.5 525,75,-203,441.3,3 525,75,-55,349.2,3
50/100/200 top-far dulcimer L w/12 0 texture 3/1.5 525,75,15,305.7,3 525,75,203,188.7,3
50 top-a-left dulcimer L w/12 0 texture 3/1.5 248.15,75,-55,72.35,3 244.25,75,-34.5,55.75,3
50 top-a-mid dulcimer L w/12 0 texture 3/1.5 467.5,75,-55,118,3 467.5,75,-34.5,97.5,3
50 top-a-right dulcimer L w/12 0 texture 3/1.5 744.35,75,-55,129.85,3 748.25,75,-34.5,113.25,3
50 top-b-left dulcimer L w/12 0 texture 3/1.5 244.25,75,-34.5,55.75,3 253.3,75,-5.5,46.7,3
50 top-b-mid dulcimer L w/12 0 texture 3/1.5 467.5,75,-34.5,97.5,3 467.5,75,-5.5,97.5,3
50 top-b-right dulcimer L w/12 0 texture 3/1.5 748.25,75,-34.5,113.25,3 739.2,75,-5.5,104.2,3
50 top-c-left dulcimer L w/12 0 texture 3/1.5 253.3,75,-5.5,46.7,3 269.9,75,15,50.6,3
50 top-c-mid dulcimer L w/12 0 texture 3/1.5 467.5,75,-5.5,97.5,3 467.5,75,15,118,3
50 top-c-right dulcimer L w/12 0 texture 3/1.5 739.2,75,-5.5,104.2,3 722.6,75,15,108.1,3
100 top-a-left dulcimer L w/12 0 texture 3/1.5 249.4,75,-55,73.6,3 248.8,75,-20,51.2,3
100 top-a-mid dulcimer L w/12 0 texture 3/1.5 467.5,75,-55,120.5,3 467.5,75,-20,97.5,3
100 top-a-right dulcimer L w/12 0 texture 3/1.5 743.1,75,-55,131.1,3 743.7,75,-20,108.7,3
100 top-b-left dulcimer L w/12 0 texture 3/1.5 248.8,75,-20,51.2,3 271.15,75,15,51.85,3
100 top-b-mid dulcimer L w/12 0 texture 3/1.5 467.5,75,-20,97.5,3 467.5,75,15,120.5,3
100 top-b-right dulcimer L w/12 0 texture 3/1.5 743.7,75,-20,108.7,3 721.35,75,15,109.35,3
200 top-left dulcimer L w/12 0 texture 3/1.5 237.9,75,-55,62.1,3 259.65,75,15,40.35,3
200 top-mid dulcimer L w/12 0 texture 3/1.5 467.5,75,-55,97.5,3 467.5,75,15,97.5,3
200 top-right dulcimer L w/12 0 texture 3/1.5 754.6,75,-55,119.6,3 732.85,75,15,97.85,3
50 worn-treble dulcimer W w/12 4 texture 3.3/1.5 385.2,78.75,-170,15,0.75 460.7,78.75,150,15,0.75
50 worn-bass dulcimer W w/12 4 texture 3.3/1.5 742.8,78.75,-180,15,0.75 692.4,78.75,50,15,0.75
100 worn-treble dulcimer W w/12 4 texture 3.3/1.5 400.6,79,-160,28,1 456.6,79,140,28,1
50 side-bridge-left dulcimer K w/12 2 body 4 77.7,86,-203,6,6 330.3,86,203,6,6
50 side-bridge-right dulcimer K w/12 2 body 4 972.3,86,-203,6,6 719.7,86,203,6,6
50 pin-1 dulcimer K v/2 6 body 4.2 984.9,80,-175,5,5 984.9,94,-175,5,5
50 pin-2 dulcimer K v/2 6 body 4.2 953.8,80,-125,5,5 953.8,94,-125,5,5
50 pin-3 dulcimer K v/2 6 body 4.2 922.7,80,-75,5,5 922.7,94,-75,5,5
50 pin-4 dulcimer K v/2 6 body 4.2 891.6,80,-25,5,5 891.6,94,-25,5,5
50 pin-5 dulcimer K v/2 6 body 4.2 860.4,80,25,5,5 860.4,94,25,5,5
50 pin-6 dulcimer K v/2 6 body 4.2 829.3,80,75,5,5 829.3,94,75,5,5
50 pin-7 dulcimer K v/2 6 body 4.2 798.2,80,125,5,5 798.2,94,125,5,5
50 pin-8 dulcimer K v/2 6 body 4.2 767.1,80,175,5,5 767.1,94,175,5,5
50 hitch-1 dulcimer K v/2 6 body 4.2 65.1,80,-175,5,5 65.1,85,-175,5,5
50 hitch-2 dulcimer K v/2 6 body 4.2 96.2,80,-125,5,5 96.2,85,-125,5,5
50 hitch-3 dulcimer K v/2 6 body 4.2 127.3,80,-75,5,5 127.3,85,-75,5,5
50 hitch-4 dulcimer K v/2 6 body 4.2 158.4,80,-25,5,5 158.4,85,-25,5,5
50 hitch-5 dulcimer K v/2 6 body 4.2 189.6,80,25,5,5 189.6,85,25,5,5
50 hitch-6 dulcimer K v/2 6 body 4.2 220.7,80,75,5,5 220.7,85,75,5,5
50 hitch-7 dulcimer K v/2 6 body 4.2 251.8,80,125,5,5 251.8,85,125,5,5
50 hitch-8 dulcimer K v/2 6 body 4.2 282.9,80,175,5,5 282.9,85,175,5,5
100 pin-band dulcimer K w/12 6 body 4.2 989.5,83,-190,12,3 753.1,83,190,12,3
50 bridge-treble dulcimer K w/12 3 body 5 439.1,92,-184,7,12 485.9,92,192,7,12
50 bridge-bass dulcimer K w/12 3 body 5 785.7,92,-192,7,12 646.8,92,180,7,12
100 bridge-treble dulcimer K w/12 3 body 5 439.1,92,-184,7.5,12 485.9,92,192,7.5,12
100 bridge-bass dulcimer K w/12 3 body 5 785.7,92,-192,7.5,12 646.8,92,180,7.5,12
200 bridge-treble dulcimer K w/12 3 body 5 439.1,92,-184,15,12 485.9,92,192,15,12
200 bridge-bass dulcimer K w/12 3 body 5 785.7,92,-192,15,12 646.8,92,180,15,12
50 course-1 dulcimer K u/12 5 texture 6 98,106,-180,1.5,3 952,106,-180,1.5,3
50 course-2 dulcimer K u/12 5 texture 6 135.3,106,-120,1.5,3 914.7,106,-120,1.5,3
50 course-3 dulcimer K u/12 5 texture 6 172.7,106,-60,1.5,3 877.3,106,-60,1.5,3
50 course-4 dulcimer K u/12 5 texture 6 210,106,0,1.5,3 840,106,0,1.5,3
50 course-5 dulcimer K u/12 5 texture 6 247.3,106,60,1.5,3 802.7,106,60,1.5,3
50 course-6 dulcimer K u/12 5 texture 6 284.7,106,120,1.5,3 765.3,106,120,1.5,3
50 course-7 dulcimer K u/12 5 texture 6 322,106,180,1.5,3 728,106,180,1.5,3
100 course-1 dulcimer K u/12 5 texture 6 116.7,107,-150,3,5 933.3,107,-150,3,5
100 course-2 dulcimer K u/12 5 texture 6 178.9,107,-50,3,5 871.1,107,-50,3,5
100 course-3 dulcimer K u/12 5 texture 6 241.1,107,50,3,5 808.9,107,50,3,5
100 course-4 dulcimer K u/12 5 texture 6 303.3,107,150,3,5 746.7,107,150,3,5
200 course-1 dulcimer K u/12 5 texture 6 129.1,108,-130,4,10 920.9,108,-130,4,10
200 course-2 dulcimer K u/12 5 texture 6 210,108,0,4,10 840,108,0,4,10
200 course-3 dulcimer K u/12 5 texture 6 290.9,108,130,4,10 759.1,108,130,4,10
50/100 rack dulcimer K u/12 2 body 6.8 435.5,103.75,-191,23.75,6 511.5,103.75,-191,23.75,6
200 rack dulcimer K u/12 2 body 6.8 435.5,103.75,-190,23.75,10 511.5,103.75,-190,23.75,10
50 grip hammer-* K w/12 8 body 7 0,5,60,5,5 0,5,130,5,5
50 shank hammer-* K w/12 8 body 7 0,5.5,130,5,2.5 0,5.5,250,5,2.5
50 head hammer-* K w/12 8 body 7 0,8,250,5,8 0,8,280,5,8
100 shaft hammer-* K w/12 8 body 7 0,5,60,5,5 0,5,250,5,5
100 head hammer-* K w/12 8 body 7 0,8,250,5,8 0,8,280,5,8
200 shaft hammer-* K w/12 8 body 7 0,5.25,60,5.25,5.25 0,5.25,280,5.25,5.25
50 rail-scuff dulcimer L u/12 4 texture 8/1.5 300,40,-225.8,18,0.8 780,36,-225.8,30,0.8
50 scratch-a dulcimer K pen 4 texture 8.5/1.5 505,64,-227,4 535,22,-227,0
50 scratch-b dulcimer K pen 4 texture 8.5/1.5 560,58,-227,4 584,24,-227,0
100 rail-scuff dulcimer K pen 4 texture 8/1.5 330,42,-226.5,10 760,38,-226.5,0
50 handle-grip dulcimer K u/12 7 body 9 455,42.5,-252,12.5,5 595,42.5,-252,12.5,5
50 handle-post-a dulcimer K w/12 7 body 9 462.5,42.5,-257,7.5,12.5 462.5,42.5,-225,7.5,12.5
50 handle-post-b dulcimer K w/12 7 body 9 587.5,42.5,-257,7.5,12.5 587.5,42.5,-225,7.5,12.5
50 handle-shine dulcimer W pen 7 texture 9.5 480,47,-257.5,4 565,47,-257.5,0
100 handle dulcimer K w/12 7 body 9 525,42.5,-257,75,12.5 525,42.5,-225,75,12.5
200 handle dulcimer K w/12 7 body 9 525,40,-255,75,20 525,40,-225,75,20
500 plate dulcimer W w/12 2 body 2 525,52.5,-225,525,52.5 525,52.5,150,291.7,52.5
500 plate-shade dulcimer K w/12 2 body 2.05 525,52.5,150,291.7,52.5 525,52.5,225,245,52.5
500 top dulcimer L w/12 0 texture 3 525,106,-170,380,1 525,106,120,200,1
500 bridge-treble dulcimer K w/12 3 texture 5 444.6,109.5,-140,37.5,2.5 474.4,109.5,100,37.5,2.5
500 bridge-bass dulcimer K w/12 3 texture 5 734,109.5,-140,37.5,2.5 656.5,109.5,100,37.5,2.5
"""
def profile(k,id,bone,ink,axis,material,sections,exp=3,role="body"):
    """👁️ A part of the stand typed in rest-pose millimetres; the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def layer(rank):
    """🎚️ The paint order of a part of the tilted box: above the whole stand, by its rank; a second rank after a slash is the one of the front view, where the inside hides behind the pin block."""
    side,_,front=rank.partition("/")
    return (1+float(side)/10,1+float(front or side)/10,1+float(side)/10)
def limb(k,id,bone,ink,along,material,sections,rank,exp=12,role="body"):
    """🦴️ A loft typed in the frame of its bone in millimetres, along `u` (half v, half w), `v` (half u, half w) or `w` (half u, half v); its sections stand in the planes of that frame, so a slanted block keeps flat ends."""
    cols={"u":_LIMB,"v":_ALONG["y"],"w":_ALONG["z"]}[along]
    f=k.frames[bone]
    rows=[tuple(float(n)/1000 for n in section.split(",")) for section in sections.split()]
    if k.m:
        world=_quat([[sum(f["uvw"[n]][i]*cols[j][n] for n in range(3)) for j in range(3)] for i in range(3)])
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":[{"at":list(k.W(bone,r[:3])),"rx":r[3],"ry":r[4],"exponent":exp,"rotation":world} for r in rows],"capStart":True,"capEnd":True},role=role,material=material)
    if k.a:
        local=_quat([[cols[j][i] for j in range(3)] for i in range(3)])
        k._shape(layer(rank),id,bone,SWATCH[ink],role,None,[{"at":list(r[:3]),"rx":r[3],"ry":r[4],"exponent":exp,"rotation":local} for r in rows])
def pen(k,id,bone,ink,material,ends,rank,role="texture"):
    """🖌️ A tapered pen stroke typed in the frame of its bone in millimetres: centre and radius at both ends."""
    a,b=[tuple(float(n)/1000 for n in end.split(",")) for end in ends.split()]
    k.cone(id,bone,SWATCH[ink],a[:3],b[:3],a[3],b[3],z=layer(rank),role=role,local=True,material=material)
def figure(k,s):
    """🗂️ One row per part: scales, id, bone, ink, kind (`x|y|z` a loft in rest-pose millimetres, `u|v|w` a loft in the frame of the bone, `pen` a stroke in that frame, each loft with its exponent), material, role, rank, sections. A bone written `name-*` draws the part once on the left and once on the right bone."""
    for row in PARTS.strip().splitlines():
        limits,id,bone,ink,kind,slot,role,rank,sections=row.split(maxsplit=8)
        if s not in limits.split("/"):
            continue
        axis,_,exponent=kind.partition("/")
        for side in (("l","r") if "*" in bone else ("",)):
            name,on=(id+"-"+side if side else id),bone.replace("*",side)
            if kind=="pen":
                pen(k,name,on,ink,M[int(slot)],sections,rank,role)
            elif axis in "uvw":
                limb(k,name,on,ink,axis,M[int(slot)],sections,rank,float(exponent),role)
            else:
                profile(k,name,on,ink,axis,M[int(slot)],sections,float(exponent),role)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
