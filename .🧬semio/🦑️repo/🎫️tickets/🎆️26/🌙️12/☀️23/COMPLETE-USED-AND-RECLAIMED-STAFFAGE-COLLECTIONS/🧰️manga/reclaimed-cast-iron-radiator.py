"""♨️ A fifteen-section cast-iron radiator stands strapped on a Euro pallet: white ribs with open slits, the far columns toned, two black hub strings, black waisted feet, the darker replacement rib, a patinated valve and the toned sill board behind it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-cast-iron-radiator"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["cast-iron","brass","pipe-steel","softwood","polyester","ratchet-steel"]
NOTES=text("A fifteen-section cast-iron radiator stands strapped on a Euro pallet: white ribs with open slits, the far columns toned, two black hub strings, black waisted feet, the darker replacement rib, a patinated valve and the toned sill board behind it.","Ein gusseiserner Heizkörper mit fünfzehn Gliedern steht verzurrt auf einer Europalette: weiße Glieder mit offenen Schlitzen, die abgewandten Säulen getönt, zwei schwarze Nabenstränge, schwarze taillierte Füße, das dunklere Ersatzglied, ein patiniertes Ventil und dahinter das getönte Fensterbrett.")
DECISIONS=bilingual_decisions([["Fifteen white ribs, each two rounded headers and three round columns with open slits, the column away from the light toned and black on the end rib; the tenth rib toned with square headers and a dark far column; black hub strings, plugs and waisted feet; valve with a patina body, black handwheel and white nuts over the cut black stubs; black strap of six hinged bands with a white ratchet, black lever and hanging tail; six paint chips as tapered strokes; white sill board with a toned top; pallet of white boards, blocks and skids over a black hollow.","Fünfzehn weiße Glieder aus je zwei gerundeten Köpfen und drei runden Säulen mit offenen Schlitzen, die lichtabgewandte Säule getönt und am Endglied schwarz; das zehnte Glied getönt mit kantigen Köpfen und dunkler abgewandter Säule; schwarze Nabenstränge, Stopfen und taillierte Füße; Ventil mit patiniertem Gehäuse, schwarzem Handrad und weißen Muttern über den schwarzen abgeschnittenen Rohrstutzen; schwarzer Gurt aus sechs gelenkigen Bändern mit weißer Ratsche, schwarzem Hebel und hängendem Ende; sechs Lackabplatzer als spitze Striche; weißes Fensterbrett mit getönter Oberseite; Palette aus weißen Brettern, Klötzen und Kufen über schwarzem Hohlraum."],["Eleven typified white ribs of 56 mm, each a slab between two rounded headers, with open slits of 27 mm, a black plate on the far side of the end rib and two black grooves on both end ribs; the replacement rib toned; square black hub bars, black feet, valve with handwheel and union with their tails; black strap of six bands with a white ratchet; white sill board with a toned top; three white deck planks on white blocks and black skids.","Elf typisierte weiße Glieder von 56 mm, je eine Platte zwischen zwei gerundeten Köpfen, mit offenen Schlitzen von 27 mm, eine schwarze Platte auf der abgewandten Seite des Endglieds und zwei schwarze Rillen auf beiden Endgliedern; das Ersatzglied getönt; kantige schwarze Nabenstäbe, schwarze Füße, Ventil mit Handrad und Verschraubung mit ihren Anschlüssen; schwarzer Gurt aus sechs Bändern mit weißer Ratsche; weißes Fensterbrett mit getönter Oberseite; drei weiße Deckbohlen auf weißen Klötzen und schwarzen Kufen."],["Seven white ribs with open slits and one black far plate on the end rib, on two black hub bars and two black leg blocks, valve and union as black lumps, the black strap of six bands, the top of the sill board as the one tone, three white planks on three black cross boards and nine black feet.","Sieben weiße Glieder mit offenen Schlitzen und einer schwarzen Rückplatte am Endglied, auf zwei schwarzen Nabenstäben und zwei schwarzen Fußblöcken, Ventil und Verschraubung als schwarze Klumpen, der schwarze Gurt aus sechs Bändern, die Oberseite des Fensterbretts als einziger Ton, drei weiße Bohlen auf drei schwarzen Querbrettern und neun schwarzen Füßen."],["A sign: a white block on two black leg blocks with the notch between them, the top of the sill board as the one tone, a white deck on three black runners.","Ein Zeichen: ein weißer Block auf zwei schwarzen Fußblöcken mit der Kerbe dazwischen, die Oberseite des Fensterbretts als einziger Ton, ein weißes Deck auf drei schwarzen Kufen."]],["True 900 mm length, 180 mm depth and 790 mm body floating 110 mm over the deck of the 1200 by 800 by 144 mm pallet, hubs at 155 and 855 mm, strap 50 mm wide in the fourth slit (the third at 1:100, the second at 1:200), sill board 1200 by 250 mm.","Wahre Länge 900 mm, Tiefe 180 mm und Körper von 790 mm, der 110 mm über dem Deck der Palette von 1200 auf 800 auf 144 mm schwebt, Naben auf 155 und 855 mm, Gurt 50 mm breit im vierten Schlitz (im dritten bei 1:100, im zweiten bei 1:200), Fensterbrett 1200 auf 250 mm."],["Rust runs on the black feet, air vent, valve seat line, nails and chamfers of the pallet, the rounded nose of the sill board; from 1:100 the round columns, plugs, lever, tail and chips; from 1:200 the feet waist and the ratchet; at 1:500 strap, fittings and slits.","Rostläufer auf den schwarzen Füßen, Entlüfter, Ventilsitzlinie, Nägel und Fasen der Palette, die gerundete Nase des Fensterbretts; ab 1:100 die runden Säulen, Stopfen, Hebel, Gurtende und Abplatzer; ab 1:200 die Taille der Füße und die Ratsche; bei 1:500 Gurt, Armaturen und Schlitze."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50 skid-r pallet W x/12 3 0,11,-350,11,50 1200,11,-350,11,50
50 skid-m pallet W x/12 3 0,11,0,11,72.5 1200,11,0,11,72.5
50 skid-l pallet W x/12 3 0,11,350,11,50 1200,11,350,11,50
100 skid-r pallet K x/12 3 0,11,-350,11,50 1200,11,-350,11,50
100 skid-m pallet K x/12 3 0,11,0,11,72.5 1200,11,0,11,72.5
100 skid-l pallet K x/12 3 0,11,350,11,50 1200,11,350,11,50
50/100 block-0r pallet W y/12 3 72.5,22,-350,72.5,50 72.5,100,-350,72.5,50
50/100 block-0m pallet W y/12 3 72.5,22,0,72.5,72.5 72.5,100,0,72.5,72.5
50/100 block-0l pallet W y/12 3 72.5,22,350,72.5,50 72.5,100,350,72.5,50
50/100 block-1r pallet W y/12 3 600,22,-350,72.5,50 600,100,-350,72.5,50
50/100 block-1m pallet W y/12 3 600,22,0,72.5,72.5 600,100,0,72.5,72.5
50/100 block-1l pallet W y/12 3 600,22,350,72.5,50 600,100,350,72.5,50
50/100 block-2r pallet W y/12 3 1127.5,22,-350,72.5,50 1127.5,100,-350,72.5,50
50/100 block-2m pallet W y/12 3 1127.5,22,0,72.5,72.5 1127.5,100,0,72.5,72.5
50/100 block-2l pallet W y/12 3 1127.5,22,350,72.5,50 1127.5,100,350,72.5,50
50 void pallet K y/12 3 600,23,0,530,330 600,120,0,530,330
100 void pallet K y/12 3 600,23,0,590,390 600,122,0,590,390
50 cross-0 pallet W z/12 3 72.5,111,-400,72.5,11 72.5,111,400,72.5,11
50 cross-1 pallet W z/12 3 600,111,-400,72.5,11 600,111,400,72.5,11
50 cross-2 pallet W z/12 3 1127.5,111,-400,72.5,11 1127.5,111,400,72.5,11
50 deck-0 pallet W x/12 3 0,133,-327.5,11,72.5 1200,133,-327.5,11,72.5
50 deck-1 pallet W x/12 3 0,133,-163.75,11,50 1200,133,-163.75,11,50
50 deck-2 pallet W x/12 3 0,133,0,11,72.5 1200,133,0,11,72.5
50 deck-3 pallet W x/12 3 0,133,163.75,11,50 1200,133,163.75,11,50
50 deck-4 pallet W x/12 3 0,133,327.5,11,72.5 1200,133,327.5,11,72.5
100 plank-r pallet W x/12 3 0,133,-300,11,100 1200,133,-300,11,100
100 plank-m pallet W x/12 3 0,133,0,11,100 1200,133,0,11,100
100 plank-l pallet W x/12 3 0,133,300,11,100 1200,133,300,11,100
200 foot-0r pallet K y/12 3 72.5,0,-350,72.5,50 72.5,70,-350,72.5,50
200 foot-0m pallet K y/12 3 72.5,0,0,72.5,72.5 72.5,70,0,72.5,72.5
200 foot-0l pallet K y/12 3 72.5,0,350,72.5,50 72.5,70,350,72.5,50
200 foot-1r pallet K y/12 3 600,0,-350,72.5,50 600,70,-350,72.5,50
200 foot-1m pallet K y/12 3 600,0,0,72.5,72.5 600,70,0,72.5,72.5
200 foot-1l pallet K y/12 3 600,0,350,72.5,50 600,70,350,72.5,50
200 foot-2r pallet K y/12 3 1127.5,0,-350,72.5,50 1127.5,70,-350,72.5,50
200 foot-2m pallet K y/12 3 1127.5,0,0,72.5,72.5 1127.5,70,0,72.5,72.5
200 foot-2l pallet K y/12 3 1127.5,0,350,72.5,50 1127.5,70,350,72.5,50
200 cross-0 pallet K z/12 3 72.5,85,-400,72.5,15 72.5,85,400,72.5,15
200 cross-1 pallet K z/12 3 600,85,-400,72.5,15 600,85,400,72.5,15
200 cross-2 pallet K z/12 3 1127.5,85,-400,72.5,15 1127.5,85,400,72.5,15
200 plank-r pallet W x/12 3 0,122,-310,22,90 1200,122,-310,22,90
200 plank-m pallet W x/12 3 0,122,0,22,88 1200,122,0,22,88
200 plank-l pallet W x/12 3 0,122,310,22,90 1200,122,310,22,90
500 runner-r pallet K x/12 3 0,50,-350,50,50 1200,50,-350,50,50
500 runner-m pallet K x/12 3 0,50,0,50,72.5 1200,50,0,50,72.5
500 runner-l pallet K x/12 3 0,50,350,50,50 1200,50,350,50,50
500 deck pallet W x/12 3 0,122,0,22,400 1200,122,0,22,400
50 sill-board sill W x/12 3 0,157.5,255,13.5,125 1200,157.5,255,13.5,125
100 sill-board sill W x/12 3 0,156,255,12,125 1200,156,255,12,125
200 sill-board sill W x/12 3 0,164,275,20,125 1200,164,275,20,125
50 hub-low radiator K x/2 0 150,299,0,33,33 1050,299,0,33,33
50 hub-high radiator K x/2 0 150,999,0,33,33 1050,999,0,33,33
100/200 hub-low radiator K x/12 0 152,299,0,33,33 1048,299,0,33,33
100/200 hub-high radiator K x/12 0 152,999,0,33,33 1048,999,0,33,33
50 foot-rear-r radiator K y/12 0 180,144,-66,23,26 180,194,-67,23,15 180,256,-66,23,23
50 foot-rear-l radiator K y/12 0 180,144,66,23,26 180,194,67,23,15 180,256,66,23,23
50 foot-front-r radiator K y/12 0 1020,144,-66,23,26 1020,194,-67,23,15 1020,256,-66,23,23
50 foot-front-l radiator K y/12 0 1020,144,66,23,26 1020,194,67,23,15 1020,256,66,23,23
100 foot-rear-r radiator K y/12 0 185,144,-66,23,24 185,256,-66,23,24
100 foot-rear-l radiator K y/12 0 185,144,66,23,24 185,256,66,23,24
100 foot-front-r radiator K y/12 0 1015,144,-66,23,24 1015,256,-66,23,24
100 foot-front-l radiator K y/12 0 1015,144,66,23,24 1015,256,66,23,24
200 leg-rear radiator K y/12 0 205,144,0,55,90 205,254,0,55,90
200 leg-front radiator K y/12 0 995,144,0,55,90 995,254,0,55,90
500 leg-rear radiator K y/12 0 250,144,0,100,100 250,254,0,100,100
500 leg-front radiator K y/12 0 950,144,0,100,100 950,254,0,100,100
500 block radiator W z/12 0 600,649,-100,450,395 600,649,100,450,395
50 plug-top radiator K x/2 0 126,999,0,9,9 137,999,0,9,9 139,999,0,28,28 150,999,0,28,28
50 plug-bottom radiator K x/2 0 1050,299,0,28,28 1061,299,0,28,28 1063,299,0,9,9 1074,299,0,9,9
50 valve-bushing radiator K x/2 0 1050,999,0,30,30 1062,999,0,30,30
50 valve-body radiator D x/2 1 1062,999,0,21,21 1135,999,0,21,21
50 valve-wheel radiator K x/2 1 1135,999,0,32,32 1147,999,0,32,32
50 valve-tail radiator K y/2 1 1087,944,0,13,13 1087,984,0,13,13
50 valve-nut radiator W y/2 1 1087,926,0,18,18 1087,944,0,18,18
50 valve-stub radiator K y/2 2 1087,864,0,13.5,13.5 1087,926,0,13.5,13.5
50 return-union radiator K x/2 1 100,299,0,18,18 150,299,0,18,18
50 return-tail radiator K y/2 1 114,249,0,13,13 114,299,0,13,13
50 return-nut radiator W y/2 1 114,231,0,18,18 114,249,0,18,18
50 return-stub radiator K y/2 2 114,174,0,13.5,13.5 114,231,0,13.5,13.5
100 valve-body radiator K x/2 1 1050,999,0,20,20 1123,999,0,20,20 1125,999,0,32,32 1140,999,0,32,32
100 valve-tail radiator K y/2 1 1087,864,0,15,15 1087,984,0,15,15
100 return-union radiator K x/2 1 100,299,0,20,20 150,299,0,20,20
100 return-tail radiator K y/2 1 115,174,0,15,15 115,299,0,15,15
200 valve-lump radiator K x/2 1 1050,999,0,35,35 1147,999,0,35,35
200 return-lump radiator K x/2 1 100,299,0,35,35 150,299,0,35,35
50 strap-near strap K y/12 4 390,120,-91.5,25,1.5 390,1047,-91.5,25,1.5
50 strap-top-a strap-top-a K z/12 4 390,1045.5,-93,25,1.5 390,1045.5,0,25,1.5
50 strap-top-b strap-top-b K z/12 4 390,1045.5,0,25,1.5 390,1045.5,93,25,1.5
50 strap-far strap-far K y/12 4 390,120,91.5,25,1.5 390,1047,91.5,25,1.5
50 strap-bottom-b strap-bottom-b K z/12 4 390,120.5,0,25,1.5 390,120.5,93,25,1.5
50 strap-bottom-a strap-bottom-a K z/12 4 390,120.5,-93,25,1.5 390,120.5,0,25,1.5
50 ratchet strap W y/12 5 390,565,-107,29,14 390,675,-107,29,14
50 ratchet-lever strap K y/12 5 390,600,-125,20,4 390,670,-125,20,4
50 strap-tail strap K y/12 4 382,400,-94.5,12.5,1.5 382,565,-94.5,12.5,1.5
100 strap-near strap K y/12 4 390,119,-93,25,3 390,1050,-93,25,3
100 strap-top-a strap-top-a K z/12 4 390,1047,-96,25,3 390,1047,0,25,3
100 strap-top-b strap-top-b K z/12 4 390,1047,0,25,3 390,1047,96,25,3
100 strap-far strap-far K y/12 4 390,119,93,25,3 390,1050,93,25,3
100 strap-bottom-b strap-bottom-b K z/12 4 390,119,0,25,3 390,119,96,25,3
100 strap-bottom-a strap-bottom-a K z/12 4 390,119,-96,25,3 390,119,0,25,3
100 ratchet strap W y/12 5 390,565,-110,29,14 390,675,-110,29,14
200 strap-near strap K y/12 4 390,92,-94,35,4 390,1052,-94,35,4
200 strap-top-a strap-top-a K z/12 4 390,1048,-98,35,4 390,1048,0,35,4
200 strap-top-b strap-top-b K z/12 4 390,1048,0,35,4 390,1048,98,35,4
200 strap-far strap-far K y/12 4 390,92,94,35,4 390,1052,94,35,4
200 strap-bottom-b strap-bottom-b K z/12 4 390,96,0,35,4 390,96,98,35,4
200 strap-bottom-a strap-bottom-a K z/12 4 390,96,-98,35,4 390,96,0,35,4
"""
SECTIONS_50=(180,240,300,360,420,480,540,600,660,720,780,840,900,960,1020)
RIBS_100=(185,268,351,434,517,600,683,766,849,932,1015)
RIBS_200=(196,331,465,600,735,869,1004)
CHIPS=("232,1012,-91,5 250,986,-91,0","294,470,-90,5 306,444,-90,0","534,700,-90,5 548,672,-90,0","596,560,-90,5 606,536,-90,0","832,322,-91,5 850,296,-91,0","954,820,-90,5 966,794,-90,0")
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top; at 1:500 the pallet is sunk below the sill board, so that its pen leaves the notch open."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    sunk=k.s=="500" and bone=="pallet"
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1)-.6 if sunk else reach(2,-1),reach(0,1)-(.01 if sunk else 0),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def sections(k):
    """🎹️ The fifteen cast sections at 1:50: two headers lofted through the depth and three round columns each, the far column toned and black on the end rib, the tenth rib toned and square."""
    for i,x in enumerate(SECTIONS_50):
        ink,e=("L",12) if i==9 else ("W",4)
        profile(k,f"header-low-{i}","radiator",ink,"z",M[0],f"{x},299,-90,23,45 {x},299,90,23,45",exp=e)
        profile(k,f"header-high-{i}","radiator",ink,"z",M[0],f"{x},999,-90,23,45 {x},999,90,23,45",exp=e)
        profile(k,f"column-near-{i}","radiator",ink,"y",M[0],f"{x},334,-66,23,23 {x},964,-66,23,23",exp=2)
        profile(k,f"column-mid-{i}","radiator",ink,"y",M[0],f"{x},334,0,23,23 {x},964,0,23,23",exp=2)
        profile(k,f"column-far-{i}","radiator","K" if i==14 else "D" if i==9 else "L","y",M[0],f"{x},334,66,23,23 {x},964,66,23,23",exp=2)
def ribs_100(k):
    """🧱️ Eleven typified ribs at 1:100: a straight slab between two rounded headers, the eighth one toned, the end rib with its black far plate."""
    for i,x in enumerate(RIBS_100):
        ink="L" if i==7 else "W"
        profile(k,f"header-low-{i}","radiator",ink,"z",M[0],f"{x},299,-90,28,45 {x},299,90,28,45",exp=4)
        profile(k,f"header-high-{i}","radiator",ink,"z",M[0],f"{x},999,-90,28,45 {x},999,90,28,45",exp=4)
        profile(k,f"slab-{i}","radiator",ink,"y",M[0],f"{x},344,0,28,90 {x},954,0,28,90",exp=12)
    profile(k,"end-shade","radiator","K","y",M[0],"1015,344,93,28,3 1015,954,93,28,3",exp=12)
def ribs_200(k):
    """🧱️ Seven straight ribs at 1:200, the end rib with its black far plate."""
    for i,x in enumerate(RIBS_200):
        profile(k,f"rib-{i}","radiator","W","y",M[0],f"{x},254,0,46,90 {x},1044,0,46,90",exp=12)
    profile(k,"end-shade","radiator","K","y",M[0],"1004,254,95,46,5 1004,1044,95,46,5",exp=12)
def sill_top(k,x0,x1,y,z,half,t):
    """🪟️ The toned top of the white sill board, inset from its key line; its edges stay white, because a halftone dissolves on a face this thin."""
    k.loft("sill-top","sill","tone-light","x",[(x0,y,z,half,t),(x1,y,z,half,t)],e=12,z=(None,None,y+half),role="texture",material=M[3])
def figure(k,s):
    k.s=s
    plates(k,s,M,PLATES)
    if s=="50":
        sections(k)
        sill_top(k,.005,1.195,.1725,.255,.0015,.12)
        for i,ends in enumerate(CHIPS):
            stroke(k,f"chip-{i}","radiator","K",M[0],ends)
    if s=="100":
        ribs_100(k)
        sill_top(k,.009,1.191,.171,.255,.003,.116)
        for id,x,z in (("groove-front-r",1043,-33),("groove-front-l",1043,33),("groove-rear-r",157,-33),("groove-rear-l",157,33)):
            profile(k,id,"radiator","K","y",M[0],f"{x},354,{z},1,10 {x},944,{z},1,10",exp=12,role="texture")
    if s=="200":
        ribs_200(k)
        sill_top(k,.015,1.185,.189,.275,.005,.11)
    if s=="500":
        edge=[(0,.174,.255,.03,.125),(1.2,.174,.255,.03,.125)]
        k.loft("sill-board","sill","white","x",edge,e=12,z=(None,1.2,.204),material=M[3])
        k.loft("sill-edge","sill","white","x",edge,e=12,z=(-.13,None,None),role="texture",d3=False,material=M[3])
        k.loft("sill-underside","sill","black","x",[(0,.164,.255,.02,.125),(1.2,.164,.255,.02,.125)],e=12,z=(-.129,None,None),role="texture",d3=False,material=M[3])
        sill_top(k,.03,1.17,.2115,.255,.0075,.095)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
