"""🪈️ Four recorders stand as an organ-pipe row on a white peg board: soprano and alto white with black rings, tenor and bass black with white rings, every beak worn to a tone, the bass under its cap with the black crook bending back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-recorder-set"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["pear-lacquer","pear-worn","maple-stained","maple-worn","brass-tarnished","beech-oiled","paper-label"]
NOTES=text("Four recorders stand as an organ-pipe row on a white peg board: soprano and alto white with black rings, tenor and bass black with white rings, every beak worn to a tone, the bass under its cap with the black crook bending back.","Vier Blockflöten stehen als Orgelpfeifenreihe auf einem weißen Zapfenbrett: Sopran und Alt weiß mit schwarzen Ringen, Tenor und Bass schwarz mit weißen Ringen, jeder Schnabel zum Ton abgegriffen, der Bass unter seiner Kappe mit dem schwarzen, zurückgebogenen S-Rohr.")
DECISIONS=bilingual_decisions([["Yellowed pear white, stained maple black: flared foot, socket ring and head bulge as crisp frustums, the rings in the other ink; worn beaks toned and cut away on the lip side; windows, six finger holes and inventory stickers as negatives of their pipe; white keys, black crook, black collars as the shadow on the board, scuff strokes and a black sticker on the board, one pen stroke on the alto and one glint each on tenor and bass.","Vergilbte Birne weiß, gebeizter Ahorn schwarz: ausgestellter Fuß, Muffenring und Kopfwulst als scharfe Kegelstümpfe, die Ringe in der anderen Tusche; abgegriffene Schnäbel getönt und zur Lippe hin abgeschnitten; Aufschnitte, sechs Grifflöcher und Inventaraufkleber als Negativ ihrer Pfeife; weiße Klappen, schwarzes S-Rohr, schwarze Kragen als Schatten auf dem Brett, Schrammen und ein schwarzer Aufkleber auf dem Brett, ein Federstrich am Alt und je ein Glanzlicht an Tenor und Bass."],["Every pipe is a black stroke of its true width with a white worn beak; white ring bands on alto, tenor and bass, white window, sticker and key on tenor and bass, cap with a white band, black crook.","Jede Pfeife ist ein schwarzer Strich wahrer Breite mit weißem, abgegriffenem Schnabel; weiße Ringbänder an Alt, Tenor und Bass, weißer Aufschnitt, Aufkleber und Klappe an Tenor und Bass, Kappe mit weißem Band, schwarzes S-Rohr."],["Four black pipes with flared foot and slanted beak, the bass with its cap and crook, on the white board with a black edge face.","Vier schwarze Pfeifen mit ausgestelltem Fuß und schrägem Schnabel, der Bass mit Kappe und S-Rohr, auf dem weißen Brett mit schwarzer Kantenfläche."],["A sign: one black stair of four steps with the crook as a hook, on the white board.","Ein Zeichen: eine schwarze Treppe aus vier Stufen mit dem S-Rohr als Haken, auf dem weißen Brett."]],["True lengths of 0.325, 0.475, 0.645 and 0.93 m at 150 mm pitch on the 620 by 200 mm board, true diameters down to 1:200; at 1:500 the four pipes are merged to touching blocks 150 mm wide and 80 mm deep.","Wahre Längen von 0,325, 0,475, 0,645 und 0,93 m im Abstand von 150 mm auf dem Brett von 620 mal 200 mm, wahre Durchmesser bis 1:200; bei 1:500 sind die vier Pfeifen zu sich berührenden Blöcken von 150 mm Breite und 80 mm Tiefe verschmolzen."],["Thumb holes, double holes and the seventh hole, labium ramp as its own plane, pegs inside the feet, strap eye, key saddles and touches, board chamfer; the bell rims are plain cones.","Daumenlöcher, Doppellöcher und das siebte Loch, Labiumschräge als eigene Fläche, Zapfen in den Füßen, Gurtöse, Klappenböckchen und Drücker, Brettfase; die Becherränder sind schlichte Kegel."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all board rack W x/12 5 -310,13.5,0,13.5,100 310,13.5,0,13.5,100
50 board-back rack K z/12 5 0,13.5,100,310,13.5 0,13.5,103,310,13.5
100 board-back rack K z/12 5 0,13.5,100,310,13.5 0,13.5,105,310,13.5
200 board-back rack K z/12 5 0,13.5,100,310,13.5 0,13.5,106,310,13.5
50 collar-soprano peg-soprano K y/2 5 -225,27,0,20,20 -225,32,0,20,20
50 collar-alto peg-alto K y/2 5 -75,27,0,27,27 -75,32,0,27,27
50 collar-tenor peg-tenor K y/2 5 75,27,0,33,33 75,32,0,33,33
50 collar-bass peg-bass K y/2 5 225,27,0,43,43 225,32,0,43,43
50 soprano-bell soprano W y/2 0 -225,32,0,16.5,16.5 -225,66,0,12,12
50 soprano-ring soprano K y/2 0 -225,66,0,15,15 -225,87,0,15,15
50 soprano-middle soprano W y/2 0 -225,87,0,12,12 -225,237,0,13,13
50 soprano-bulge soprano K y/2 0 -225,237,0,16,16 -225,251,0,16,16
50 soprano-head soprano W y/2 0 -225,251,0,14,14 -225,322,0,14,14
50 soprano-beak soprano L y/2 1 -225,322,0,14,14 -225,357,-8.7,11,5.3
50 alto-bell alto W y/2 0 -75,32,0,23,23 -75,82,0,16,16
50 alto-ring alto K y/2 0 -75,82,0,20.5,20.5 -75,112,0,20.5,20.5
50 alto-middle alto W y/2 0 -75,112,0,15.5,15.5 -75,332,0,17,17
50 alto-bulge alto K y/2 0 -75,332,0,22.5,22.5 -75,352,0,22.5,22.5
50 alto-head alto W y/2 0 -75,352,0,19,19 -75,460,0,19,19
50 alto-beak alto L y/2 1 -75,460,0,19,19 -75,507,-11.8,14.8,7.2
50 tenor-bell tenor K y/2 2 75,32,0,28.5,28.5 75,103,0,20,20
50 tenor-ring tenor W y/2 2 75,103,0,26,26 75,147,0,26,26
50 tenor-middle tenor K y/2 2 75,147,0,19.5,19.5 75,447,0,21.5,21.5
50 tenor-bulge tenor W y/2 2 75,447,0,28,28 75,474,0,28,28
50 tenor-head tenor K y/2 2 75,474,0,23.5,23.5 75,617,0,23.5,23.5
50 tenor-beak tenor L y/2 3 75,617,0,23.5,23.5 75,677,-14.6,18.3,8.9
50 tenor-key-cup tenor-key W z/2 4 75,90,-32,10,10 75,90,-27,10,10
50 tenor-key-lever tenor-key W y/12 4 75,98,-30.5,3.5,1.5 75,133,-30.5,6,1.5
50 bass-bell bass K y/2 2 225,32,0,39,39 225,150,0,27,27
50 bass-ring bass W y/2 2 225,150,0,34,34 225,222,0,34,34
50 bass-middle bass K y/2 2 225,222,0,26,26 225,632,0,28.5,28.5
50 bass-bulge bass W y/2 2 225,632,0,36,36 225,672,0,36,36
50 bass-head bass K y/2 2 225,672,0,31,31 225,882,0,31,31
50 bass-cap-band bass W y/2 2 225,882,0,36,36 225,896,0,36,36
50 bass-cap bass K y/2 2 225,896,0,35,35 225,948,0,35,35
50 bass-cap-dome bass K y/2 2 225,948,0,35,35 225,962,0,18,18
50 bass-key-cup bass-key W z/2 4 225,127,-41,14,14 225,127,-35,14,14
50 bass-key-lever bass-key W y/12 4 225,139,-39.5,4.5,1.5 225,200,-39.5,8,1.5
100 soprano-foot soprano K y/2 0 -225,27,0,16.5,16.5 -225,66,0,12,12
100 soprano-pipe soprano K y/2 0 -225,66,0,12.5,12.5 -225,237,0,13,13
100 soprano-head soprano K y/2 0 -225,237,0,15,15 -225,322,0,15,15
100 soprano-beak soprano W y/2 1 -225,322,0,15,15 -225,357,-9.3,11.7,5.7
100 alto-foot alto K y/2 0 -75,27,0,23,23 -75,82,0,16,16
100 alto-ring alto W y/2 0 -75,82,0,20.5,20.5 -75,112,0,20.5,20.5
100 alto-middle alto K y/2 0 -75,112,0,15.5,15.5 -75,332,0,17,17
100 alto-bulge alto W y/2 0 -75,332,0,22.5,22.5 -75,354,0,22.5,22.5
100 alto-head alto K y/2 0 -75,354,0,19,19 -75,460,0,19,19
100 alto-beak alto W y/2 1 -75,460,0,19,19 -75,507,-11.8,14.8,7.2
100 tenor-foot tenor K y/2 2 75,27,0,28.5,28.5 75,103,0,20,20
100 tenor-ring tenor W y/2 2 75,103,0,26,26 75,147,0,26,26
100 tenor-middle tenor K y/2 2 75,147,0,19.5,19.5 75,447,0,21.5,21.5
100 tenor-bulge tenor W y/2 2 75,447,0,28,28 75,474,0,28,28
100 tenor-head tenor K y/2 2 75,474,0,23.5,23.5 75,617,0,23.5,23.5
100 tenor-beak tenor W y/2 3 75,617,0,23.5,23.5 75,677,-14.6,18.3,8.9
100 tenor-key tenor-key W z/12 4 75,108,-33,10,28 75,108,-27,10,28
100 bass-foot bass K y/2 2 225,27,0,39,39 225,150,0,27,27
100 bass-ring bass W y/2 2 225,150,0,34,34 225,222,0,34,34
100 bass-middle bass K y/2 2 225,222,0,26,26 225,632,0,28.5,28.5
100 bass-bulge bass W y/2 2 225,632,0,36,36 225,672,0,36,36
100 bass-head bass K y/2 2 225,672,0,31,31 225,882,0,31,31
100 bass-cap-band bass W y/2 2 225,882,0,36,36 225,902,0,36,36
100 bass-cap bass K y/2 2 225,902,0,35,35 225,962,0,35,35
100 bass-key bass-key W z/12 4 225,160,-44,14,45 225,160,-36,14,45
200 soprano-foot soprano K y/2 0 -225,27,0,16.5,16.5 -225,66,0,12,12
200 soprano-pipe soprano K y/2 0 -225,66,0,12,12 -225,322,0,14,14
200 soprano-beak soprano K y/2 1 -225,322,0,14,14 -225,357,-8.7,11,5.3
200 alto-foot alto K y/2 0 -75,27,0,23,23 -75,82,0,16,16
200 alto-pipe alto K y/2 0 -75,82,0,16,16 -75,460,0,19,19
200 alto-beak alto K y/2 1 -75,460,0,19,19 -75,507,-11.8,14.8,7.2
200 tenor-foot tenor K y/2 2 75,27,0,28.5,28.5 75,103,0,20,20
200 tenor-pipe tenor K y/2 2 75,103,0,20,20 75,617,0,23.5,23.5
200 tenor-beak tenor K y/2 3 75,617,0,23.5,23.5 75,677,-14.6,18.3,8.9
200 bass-foot bass K y/2 2 225,27,0,39,39 225,150,0,27,27
200 bass-pipe bass K y/2 2 225,150,0,27,27 225,882,0,31,31
200 bass-cap bass K y/2 2 225,882,0,35,35 225,962,0,35,35
500 soprano-step soprano K y/12 0 -225,27,0,75,40 -225,357,0,75,40
500 alto-step alto K y/12 0 -75,27,0,75,40 -75,507,0,75,40
500 tenor-step tenor K y/12 2 75,27,0,75,40 75,677,0,75,40
500 bass-step bass K y/12 2 225,27,0,75,40 225,962,0,75,40
"""
MARKS="""
50 soprano-window soprano K y/12 0 -225,292,-14,3,2 -225,309,-14,5.5,2
50 alto-window alto K y/12 0 -75,420,-19,4,2 -75,443,-19,7,2
50 tenor-window tenor W y/12 2 75,565,-23.5,5,2 75,594,-23.5,8.5,2
50 bass-window bass W y/12 2 225,804,-31,6,2 225,841,-31,10.5,2
50 soprano-sticker soprano K z/12 6 -225,279.5,-15.5,6,6.5 -225,279.5,-10,6,6.5
50 alto-sticker alto K z/12 6 -75,392,-20.5,9,15 -75,392,-14,9,15
50 tenor-sticker tenor W z/12 6 75,524.5,-25,12,22.5 75,524.5,-18.5,12,22.5
50 bass-sticker bass W z/12 6 225,749.5,-32.5,16,27.5 225,749.5,-26,16,27.5
50 rack-sticker rack K y/12 6 0,27,-72.5,40,17.5 0,28.5,-72.5,40,17.5
100 rack-sticker rack K y/12 6 0,27,-72.5,40,17.5 0,30,-72.5,40,17.5
100 tenor-window tenor W y/12 2 75,565,-23.5,10,3 75,594,-23.5,10,3
100 bass-window bass W y/12 2 225,804,-31,10.5,3 225,841,-31,10.5,3
100 tenor-sticker tenor W z/12 6 75,524.5,-27,12,22.5 75,524.5,-18.5,12,22.5
100 bass-sticker bass W z/12 6 225,749.5,-35,16,27.5 225,749.5,-26,16,27.5
"""
STROKES="""
50 rack-scuff-a rack K texture 5 -300,17,-99,4 -170,12,-99,0
50 rack-scuff-b rack K texture 5 -292,7,-99,3 -215,6,-99,0
50 alto-pen alto K texture 0 -65,325,-14.5,4 -65,150,-14.5,0
50 tenor-glint tenor W texture 2 66,432,-20.5,3 66,300,-20.5,0
50 bass-glint bass W texture 2 212,610,-25.5,4 212,380,-25.5,0
50 bocal-a bass-bocal K body 4 225,950,0,3 225,982,0,3
50 bocal-b bass-bocal K body 4 225,982,0,3 225,1005,12,3
50 bocal-c bass-bocal K body 4 225,1005,12,3 225,1013,38,3
50 bocal-d bass-bocal K body 4 225,1013,38,3 225,1005,66,3
50 bocal-e bass-bocal K body 4 225,1005,66,3 225,986,88,3
100/200/500 bocal-a bass-bocal K body 4 225,950,0,3 225,990,0,3
100/200/500 bocal-b bass-bocal K body 4 225,990,0,3 225,1012,45,3
100/200/500 bocal-c bass-bocal K body 4 225,1012,45,3 225,986,88,3
"""
HOLES=(("soprano","K",0,-225,5,-14.5,-9,(220,198,175,148,126,105)),("alto","K",0,-75,5,-18.5,-12.5,(307,275,241,202,170,139)),("tenor","W",2,75,5,-23,-16.5,(405,362,316,263,219,177)),("bass","W",2,225,5.5,-30,-23,(577,512,447,367,302,242)))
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
def listed(table,s,count):
    for row in table.strip().splitlines():
        cells=row.split(maxsplit=count)
        if s in cells[0].split("/"):
            yield cells[1:]
def figure(k,s):
    plates(k,s,M,PLATES)
    for id,bone,ink,axis,slot,sections in listed(MARKS,s,6):
        axis,_,exponent=axis.partition("/")
        profile(k,id,bone,ink,axis,M[int(slot)],sections,exp=float(exponent),role="texture")
    for id,bone,ink,role,slot,ends in listed(STROKES,s,6):
        stroke(k,id,bone,ink,M[int(slot)],ends,role=role)
    if s=="50":
        for name,ink,slot,x,r,near,far,heights in HOLES:
            for n,y in enumerate(heights):
                profile(k,f"{name}-hole-{n+1}",name,ink,"z",M[slot],f"{x},{y},{near},{r},{r} {x},{y},{far},{r},{r}",exp=2,role="texture")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
