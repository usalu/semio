"""🛸 Stacked box house: three lit boxes turned 15° against each other over a dark base on the slope, the middle one a bridge with cyan port lights, the top one propped by the magenta facet pipe that first is the balcony rail"""
import math
from house_studio import House
h=House("stacked-box-house",dict(D="concrete",H="concrete",L="concrete",V="triple-glazing",O="glass",C="glass",M="violet-steel",G="glass"))
FRAMES=dict(m=((-3.4238,-3.1748),15),t=((-6.2272,-5.8481),30))
def at(f,a,b,ka=0,kb=0,sym="P"):
    """📐 The world point `x,z` of the local point (a along, b across) of the turned box f, moved ka and kb times the per-scale constant sym."""
    (x,z),deg=FRAMES[f]; c,s=math.cos(math.radians(deg)),math.sin(math.radians(deg))
    grow=lambda u,v: f"{ka*u+kb*v:+.4f}*{sym}" if ka or kb else ""
    return f"{x+a*c-b*s:.4f}{grow(c,-s)},{z+a*s+b*c:.4f}{grow(s,c)}"
def quad(f,a0,a1,b0,b1,k0=0,k1=0,sym="P",along=False):
    """📐 The four corners of a local rectangle; k0 and k1 move its low and high side (across, or along with `along`) by the constant."""
    if along: return " ".join((at(f,a0,b0,k0,0,sym),at(f,a1,b0,k1,0,sym),at(f,a1,b1,k1,0,sym),at(f,a0,b1,k0,0,sym)))
    return " ".join((at(f,a0,b0,0,k0,sym),at(f,a1,b0,0,k0,sym),at(f,a1,b1,0,k1,sym),at(f,a0,b1,0,k1,sym)))
line=lambda f,*p: " ".join(at(f,a,b) for a,b in p)
SLOPE="-6,-20 -6,14 1.5-G,14 -3.6-G,-20"
STEP="1.5-G,14 .225-G,5.5 -G,5.5 -G,4"
UP=".225-G,5.5 1.5-G,14 1.5,14 .225,5.5"
RAIL=((11.1,.15),(16,.15),(16.35,.5),(16.35,6),(16,6.35),(10,6.35))
ports="".join(f"slab house port-s-{i+1} C@glass 50 4.75 5.25 {quad('m',a,a+.5,0,0,-1,0)}\nslab house port-n-{i+1} C@glass 50 4.75 5.25 {quad('m',a,a+.5,6.5,6.5,0,1)}\n" for i,a in enumerate((12.05,12.75,13.45,14.15,15.25)))
ports+="".join(f"slab house port-s-{i+1} C@glass 500 4.5 5.5 {quad('m',a,a+1,0,0,-1,0)}\nslab house port-n-{i+1} C@glass 500 4.5 5.5 {quad('m',a,a+1,6.5,6.5,0,1)}\n" for i,a in enumerate((12.2,14.6)))
ports+="".join(f"slab house port-s-{i+1} C@glass 100-200 4.65 5.35 {quad('m',a,a+.7,0,0,-1,0)}\nslab house port-n-{i+1} C@glass 100-200 4.65 5.35 {quad('m',a,a+.7,6.5,6.5,0,1)}\n" for i,a in enumerate((12.05,13.55,15.05)))
h.cut(f"""
bar site hill-w D@soil 50-200 -15 -10.25 {SLOPE} g
bar site hill-lawn-w V@lawn 50-200 -15 -10.25 -3.6-G,-20 1.5-G,14 1.5,14 -3.6,-20 g
bar site hill-e D@soil 50-200 10.25 17 -6,-20 -6,14 {STEP} -3.6-G,-20 g
bar site hill-lawn-e V@lawn 50-200 10.25 17 -3.6-G,-20 -G,4 0,4 -3.6,-20 g
bar site hill-lawn-up-e V@lawn 50 7 17 {UP} g
bar site hill-lawn-up V@lawn 100-500 -7 17 {UP} g
bar site front D@soil 50-200 -10.25 10.25 -6,-20 -6,-16.33 -3.05-G,-16.33 -3.6-G,-20 g
bar site front-lawn V@lawn 50-200 -10.25 10.25 -3.6-G,-20 -3.05-G,-16.33 -3.05,-16.33 -3.6,-20 g
box site terrace-soil D@soil 50 -10 10 -6 -3.05-G -16.33 -1 g
box site terrace-soil D@soil 100-500 -10.25 10.25 -6 -3.05-G -16.33 -.75 g
box site wall-soil-w D@soil 50 -10.25 -10 -6 -3.45 -16.33 -.75 g
box site wall-soil-e D@soil 50 10 10.25 -6 -3.45 -16.33 -.75 g
slab site lawn V@lawn 100-500 -3.05-G -3.05 -10,-16.33 10,-16.33 10,-1 7.6,-1 7.6,-12.7 -7.6,-12.7 -7.6,-1 -10,-1 g
slab site paving-se H@paving 100-500 -3.05-G -3.05 -7.6,-12.7 7.6,-12.7 7.6,-1 3.75,-1 3.75,-11.75 -7.6,-11.75 g
slab site paving-wn H@paving 100-500 -3.05-G -3.05 -7.6,-11.75 -6.75,-11.75 -6.75,-7.25 3.75,-7.25 3.75,-1 -7.6,-1 g
box site lawn-front V@lawn 50 -10 10 -3.05-G -3.05 -16.33 -12.7 g
box site lawn-side-w V@lawn 50 -10 -7.6 -3.05-G -3.05 -12.7 -1 g
box site lawn-side-e V@lawn 50 7.6 10 -3.05-G -3.05 -12.7 -1 g
box site paving-s H@paving 50 -7.6 7.6 -3.05-G -3.05 -12.7 -11.75 g
box site paving-e H@paving 50 3.75 7.6 -3.05-G -3.05 -11.75 -1 g
box site paving-w H@paving 50 -7.6 -6.75 -3.05-G -3.05 -11.75 -1 g
box site paving-n H@paving 50 -6.75 3.75 -3.05-G -3.05 -7.25 -1 g
box site cellar-soil D@soil 50 -7 7 -6 -3.15 -1 4 g
box site back-wall-soil-w D@soil 50 -10 -7 -6 -3.15 -1 -.75 g
box site back-wall-soil-e D@soil 50 7 10 -6 -3.15 -1 -.75 g
bar site back-w D@soil 50-200 -10.25 -7 -6,-.75 -6,14 1.5-G,14 -.7125-G,-.75 g
bar site back-lawn-w V@lawn 50-200 -10.25 -7 -.7125-G,-.75 1.5-G,14 1.5,14 -.7125,-.75 g
bar site back-e D@soil 50 7 10.25 -6,-.75 -6,14 {STEP} -.7125-G,-.75 g
bar site back-e D@soil 100-200 -7 10.25 -6,-.75 -6,14 {STEP} -.7125-G,-.75 g
bar site back-e V@lawn 500 -7 10.25 -6,-.75 -6,14 {STEP} 0,4 -.7125,-.75 g
bar site back-lawn-e V@lawn 50-200 7 10.25 -.7125-G,-.75 -G,4 0,4 -.7125,-.75 g
bar site back-house D@soil 50 -7 7 -6,4 -6,14 {STEP} g
bar site back-house-lawn V@lawn 50 -7 7 {UP} g
bar site hill-w V@lawn 500 -15 -10.25 -6,-20 -6,14 1.5,14 -3.6,-20 g
bar site hill-e V@lawn 500 10.25 17 -6,-20 -6,14 {STEP} 0,4 -3.6,-20 g
bar site front V@lawn 500 -10.25 10.25 -6,-20 -6,-16.33 -3.05,-16.33 -3.6,-20 g
bar site back-w V@lawn 500 -10.25 -7 -6,-.75 -6,14 1.5,14 -.7125,-.75 g
box site path L@paving 50-500 -7 17 -G 0 4 5.5 g
box site pool-box D@concrete 50-500 -6.75 3.75 -4.85 -4.6 -11.75 -7.25
box pool-water water O@water 50-500 -6.5 3.5 -4.6 -3.2/-3.2/-3.2/-3.15 -11.5 -7.5 g
box pool-water pool-light C@water 50-100 -6 3 -3.24 -3.2 -9.5 -9.5+E g
ribp site coping-1 L@pavers 50-200 -3.2 -3 .25 -6.625,-7.25 -6.625,-11.625 3.75,-11.625 g
ribp site coping-2 L@pavers 50-200 -3.2 -3 .25 3.625,-11.75 3.625,-7.375 -6.75,-7.375 g
box site retaining-w H@concrete 50-500 -10.25 -10 -3.45 -.71 -16.33 -.75
box site retaining-e H@concrete 50-500 10 10.25 -3.45 -.71 -16.33 -.75
box site retaining-bw H@concrete 50-200 -10 -7 -3.15 -.71 -1 -.75
box site retaining-be H@concrete 50-200 7 10 -3.15 -.71 -1 -.75
box site veranda L@larch 50-500 -7 7 -3.05 -2.75 -7 -1
box site veranda-light C@larch 50 -6.9 6.9 -2.95 -2.95+E -7-K -7
box site veranda-seam D@larch 50 -6.9 6.9 -2.75 -2.74 -4.02 -3.98
box site heat-pump D@steel-grey 50-100 9 10.2 0 1 4.9 5.4
box house cellar D@concrete 50-500 -7 7 -3.15 -.25 -1 4
box house cellar-glass-w V@triple-glazing 50-500 -6 -3.33 -2.75 -.45 -1-P -1 e .12
box slider cellar-slide V@triple-glazing 50-500 -3.33 -.67 -2.75 -.45 -1-P-P -1-P e .12
box house cellar-glass-e V@triple-glazing 50-500 -.67 2 -2.75 -.45 -1-P -1 e .12
box house ground-core D@concrete 50 -6.94 6.94 -.25 2.85 -3.94 3.94
box house ground H@concrete 100-500 -7 7 -.25 2.85 -4 4
box house p-g-s H@concrete 50 -6.64 6.64 -.2 2.85 -4 -3.94 e .15 .15 0 0
box house p-g-n H@concrete 50 -6.64 6.64 -.2 2.85 3.94 4 e .15 .15 0 0
box house p-g-e H@concrete 50 6.94 7 -.2 2.85 -3.64 3.64 f .15 .15 0 0
box house p-g-w H@concrete 50 -7 -6.94 -.2 2.85 -3.64 3.64 f .15 .15 0 0
box house ground-glass V@triple-glazing 100-500 -6.5 6.5 .15 2.65 -4-P-P -4-P e .12
box house ground-glass-1 V@triple-glazing 50 -6.5 -3.27 .15 2.65 -4-P-P -4-P e .12
box house ground-glass-2 V@triple-glazing 50 -3.23 -.02 .15 2.65 -4-P-P -4-P e .12
box house ground-glass-3 V@triple-glazing 50 .02 3.23 .15 2.65 -4-P-P -4-P e .12
box house ground-glass-4 V@triple-glazing 50 3.27 6.5 .15 2.65 -4-P-P -4-P e .12
box house ground-glass-n1 V@triple-glazing 50-100 5.2 6.2 1.55 2.35 4 4+P e .12
box house ground-glass-n2 V@triple-glazing 50-200 -5.5 -2.5 1.15 2.35 4 4+P e .12
box house door D@aluminium 50-100 2.8 3.9 .15 2.35 4 4+P e .12
box house door-light C@aluminium 50 2.8 3.9 2.41 2.41+E 4 4+P
box house glow-g C@concrete 50-200 -6.5 6.5 -.25-E -.25 -3.7 -1.3
slab house terrace-g-s H@pavers 50-100 2.85 3.25 -6.5033,-4 7,-4 7,-.3818
slab house terrace-g-n H@pavers 50-100 2.85 3.25 -1.761,4 -7,4 -7,2.5962
slab house terrace-g-w H@pavers 50-100 2.85 3.25 -7,-4 -6.5033,-4 -3.4238,-3.1748 -5.1061,3.1037 -7,2.5962
slab house terrace-g-s H@pavers 200-500 2.85 3.25 -6.5033,-4 7,-4 7,-.3818
slab house terrace-g-wn H@pavers 200-500 2.85 3.25 -7,-4 -6.5033,-4 -3.4238,-3.1748 -5.1061,3.1037 -1.761,4 -7,4
box house rail-glass-s O@glass 50-100 -6.25 6.25 3.25 4.1/4.1/4.12/4.12 -3.87 -3.87+t+t+t
box house rail-glass-e O@glass 50-100 6.87-t-t-t 6.87 3.25 4.1/4.1/4.12/4.12 -3.25 -.9
box house rail-glass-w O@glass 50-100 -6.87 -6.87+t+t+t 3.25 4.1/4.1/4.12/4.12 -3.25 2.3
box house rail-glass-n O@glass 50-100 -6.25 -2.4 3.25 4.1 3.87-t-t-t 3.87
ribp house rail-glass O@glass 200-500 3.25 4.12 t+t+t 6.85,-1.75 6.85,-3.25 6.25,-3.85 -6.25,-3.85 -6.85,-3.25 -6.85,-2.9
ribp house pipe-rail M@violet-steel 50-500 4.12 4.28/4.28/4.28/4.32 .17/.17/.17/.2 6.85,-1.75 6.85,-3.25 6.25,-3.85 -6.25,-3.85 -6.85,-3.25 -6.85,-2.9
ribf house pipe-riser M@violet-steel 50-500 6.765 6.935/6.935/6.935/6.965 .17/.17/.17/.2 3.25,-.9 4.2,-1.75
box house pipe-post M@violet-steel 50-100 -6.93 -6.77 3.25 4.12 -2.98 -2.82
pipe house pipe-column M@violet-steel 50-500 .085/.085/.085/.1 6 -6.85,4.28,-2.9 -7.25,4.75,-1.9 -7.7,5.95,-1.5
ribp house rail-west M@violet-steel 50-100 4.16 4.24 .09 -6.85,-2.6 -6.85,3.25 -6.25,3.85 -2.4,3.85
slab house middle-core D@concrete 50 2.85 5.95 {quad('m',.06,14.85,.2,6.3)}
slab house middle H@concrete 100 2.85 5.95 {quad('m',.06,14.85,.2,6.3)}
slab house middle H@concrete 200-500 2.85 5.95 {quad('m',0,14.85,.2,6.3)}
slab house wall-m-s L@concrete 50-500 2.85 5.95 {quad('m',0,16.5,0,.2)}
slab house wall-m-n L@concrete 50-500 2.85 5.95 {quad('m',0,16.5,6.3,6.5)}
slab house wall-m-w L@concrete 50-100 2.85 5.95 {quad('m',0,.06,.2,6.3)}
slab house glass-m-w V@triple-glazing 50-500 3.25 5.75 {quad('m',0,0,.5,6,-1,0,along=True)}
slab house glass-m-s1 V@triple-glazing 50-200 4.15 5.55 {quad('m',1.4,2.6,0,0,-1,0)}
slab house glass-m-s2 V@triple-glazing 50-200 4.15 5.55 {quad('m',8.4,9.6,0,0,-1,0)}
slab house glass-m-s3 V@triple-glazing 50-100 4.65 5.55 {quad('m',10.5,11.3,0,0,-1,0)}
slab house glass-m-n1 V@triple-glazing 50-200 4.15 5.55 {quad('m',9,10.2,6.5,6.5,0,1)}
slab house glass-m-n2 V@triple-glazing 50-200 4.15 5.55 {quad('m',1.4,2.6,6.5,6.5,0,1)}
{ports}slab house line-m-s C@concrete 50 3.2 3.25 {quad('m',11.6,16.2,0,0,-1,0,sym='K')}
slab house line-m-n C@concrete 50 3.2 3.25 {quad('m',11.6,16.2,6.5,6.5,0,1,sym='K')}
slab house glow-m C@concrete 50-200 2.85-E 2.85 {quad('m',12.4,16.1,.6,5.9)}
slab house loggia-floor H@concrete 50-500 2.85 3.25 {quad('m',14.85,16.5,.2,6.3)}
slab house loggia-roof H@concrete 50-500 5.6 5.95 {quad('m',14.85,16.5,.2,6.3)}
slab house loggia-glass O@triple-glazing 50-500 3.25 5.6 {quad('m',14.85,14.85,.2,6.3,0,3,sym='t',along=True)}
slab house loggia-rail O@glass 50-100 3.25 4.25 {quad('m',16.3,16.3,.2,6.3,0,3,sym='t',along=True)}
slab house loggia-rail-light C@glass 50 4.25 4.25+E {quad('m',16.3,16.3,.2,6.3,0,3,sym='t',along=True)}
slab house terrace-m-e H@pavers 50-500 5.95 6.35 -.0151,-2.2615 12.514,1.0957 10.8317,7.3742 4.4471,5.6634 6.7631,1.6519
slab house terrace-m-w H@pavers 50-100 5.95 6.35 -.658,4.2956 -5.1061,3.1037 -4.7867,1.9118
ribp house rail-glass-m O@glass 50-200 6.35 7.2 t+t+t {line('m',*RAIL)}
ribp house rail-east M@violet-steel 50-100 7.26 7.34 .09 {line('m',*RAIL)}
slab house top-core D@concrete 50 5.95 9.55 {quad('t',.2,14.8,.2,5.8)}
slab house top H@concrete 100-200 5.95 9.55 {quad('t',.2,14.8,.2,5.8)}
slab house top H@concrete 500 5.95 9.55 {quad('t',0,15,.2,5.8)}
slab house wall-t-s L@concrete 50-500 5.95 9.85 {quad('t',0,15,0,.2)}
slab house wall-t-n L@concrete 50-500 5.95 9.85 {quad('t',0,15,5.8,6)}
slab house wall-t-w L@concrete 50-200 5.95 9.85 {quad('t',0,.2,.2,5.8)}
slab house wall-t-e L@concrete 50-200 5.95 9.85 {quad('t',14.8,15,.2,5.8)}
slab house glass-t-w V@triple-glazing 50-500 6.35 8.85 {quad('t',0,0,.5,5.5,-1,0,along=True)}
slab house glass-t-e V@triple-glazing 50-500 6.35 8.85 {quad('t',15,15,.5,5.5,0,1,along=True)}
slab house glass-t-s1 V@triple-glazing 50-200 7.25 8.65 {quad('t',1.9,3.1,0,0,-1,0)}
slab house glass-t-s2 V@triple-glazing 50-100 7.75 8.65 {quad('t',5.8,6.6,0,0,-1,0)}
slab house glass-t-s3 V@triple-glazing 50-500 7.25 8.65 {quad('t',12.7,13.9,0,0,-1,0)}
slab house glass-t-n1 V@triple-glazing 50-500 7.25 8.65 {quad('t',8.5,9.7,6,6,0,1)}
slab house glass-t-n2 V@triple-glazing 50-200 7.25 8.65 {quad('t',1.9,3.1,6,6,0,1)}
slab house glow-t C@concrete 50-200 5.95-E 5.95 {quad('t',1.5,3.8,.5,5.5)}
slab house roof-t-1 H@gravel 50 9.55 9.59 {quad('t',.5,7.47,.5,5.5)}
slab house roof-t-2 H@gravel 50 9.55 9.59 {quad('t',7.53,14.5,.5,5.5)}
slab house line-t-s C@concrete 50 6.3 6.35 {quad('t',.4,4,0,0,-1,0,sym='K')}
slab house line-t-n C@concrete 50 6.3 6.35 {quad('t',.4,4,6,6,0,1,sym='K')}
""")
h.why=('three boxes turned against each other need a wall pair, their end glazing and their tiny windows (the row of five port lights of the middle box as three from 1:100 and two enlarged at 1:500), and the excavated terrace in the slope with pool, retaining walls and the sliding pane on its own bone stays in twelve terrain parts (soil and lawn of each hill one part at 1:500)','drei gegeneinander gedrehte Kisten brauchen je ein Wandpaar, ihre Stirnverglasung und ein kleines Fenster je Längsseite, und die in den Hang gegrabene Terrasse mit Pool, Stützmauern und der Schiebescheibe am eigenen Knochen bleibt in zwölf Geländeteilen (Erde und Rasen jedes Hügels bei 1:500 ein Teil)')
h.run(["Three lit boxes turned 15° against each other over a dark base on the slope: the ground box hovers over the veranda, the middle one reaches east as a bridge with cyan port lights and a holo loggia, the top one west, propped by the magenta facet pipe that first is the balcony rail; a holo pool lies before the veranda","Drei beleuchtete Boxen, je 15° gegeneinander gedreht, über einem dunklen Sockel am Hang: die Erdgeschossbox schwebt über der Veranda, die mittlere greift als Brücke mit cyanfarbenen Lichtluken und Holo-Loggia nach Osten, die obere nach Westen, gestützt vom magentafarbenen Facettenrohr, das zuerst Balkongeländer ist; ein Holo-Becken liegt vor der Veranda","Plan with both turns, levels, the overhangs of 3, 4.8 and 4.3 m and the terraces of the house; pipe bends as 45° facets, its prop as one facet loft","Grundriss mit beiden Drehungen, Höhen, die Überstände von 3, 4,8 und 4,3 m und die Terrassen des Hauses; Rohrbögen als 45°-Facetten, die Stütze als ein Facettenkörper"],
[["Ground facade panels over a dark core, ground glazing as four panes, roof plates with seam, rail and line lights","Fassadenplatten im Erdgeschoss über dunklem Kern, Erdgeschossverglasung in vier Scheiben, Dachplatten mit Fuge, Geländer- und Linienlichter","Rooms, stairs, wall layers, foundations, pool steps","Räume, Treppen, Wandschichten, Fundamente, Beckenstufen"],
["One pane for the ground glazing, one roof plate","Eine Scheibe für die Erdgeschossverglasung, eine Dachplatte","Roof seam, veranda seam, loggia rail light","Dachfuge, Verandafuge, Licht des Loggiageländers"],
["One block per box with wall plates","Ein Block je Box mit Wandplatten","Panels, door light, light lines, roof plate, west terrace corner","Platten, Türlicht, Lichtlinien, Dachplatte, westliche Terrassenecke"],
["Massing blocks, the five port lights of each side as two enlarged ones","Baumassen, die Lichtluken je Seite als ein cyanfarbenes Band","Glow, thin rails, door, small panes, heat pump, pool light","Schein, dünne Geländer, Tür, kleine Scheiben, Wärmepumpe, Beckenlicht"]])
