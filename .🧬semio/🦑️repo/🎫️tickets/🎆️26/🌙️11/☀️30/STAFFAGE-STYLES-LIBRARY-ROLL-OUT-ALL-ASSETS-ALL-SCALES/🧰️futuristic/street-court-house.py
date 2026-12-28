"""🛸 Street court house: a bright hull with dark upright timbers cast into it in an irregular beat over all three storeys, a bridge storey reaching over the street, and a ball court on its roof under seven equal cyan pipe arches and a net of thin lines"""
import math
from house_studio import House, bend, beat
h=House("street-court-house",dict(D="concrete",H="concrete",L="concrete",V="glass",O="skin",C="glass",M="steel",G="glass"))
h.consts["R"]=(9.54,9.54,9.84,9.9)
h.outline={100:.12,200:.1,500:.05}
ARCH=[-.75+2.41667*i for i in range(7)]
arc=lambda x,n=12:" ".join(f"{x:.3f},{9.8+3.64*math.sin(math.pi*k/(2*n)):.3f},{-4.3*math.cos(math.pi*k/(2*n)):.3f}" for k in range(2*n+1))
arches="\n".join(f"pipe court-fence arch-{i+1} C@pipe-steel 50-500 .06/.07/.1/.16 2 {arc(x)}" for i,x in enumerate(ARCH))
def strand(deg,lo,hi,t,finish="D@net",name="net"):
    """🕸️ One line of the net along the tunnel at the angle `deg` of the arch."""
    y,z=9.8+3.6*math.sin(math.radians(deg)),-4.26*math.cos(math.radians(deg))
    return f"box court-fence {name}-{deg} {finish} {lo}-{hi} -.75 13.75 {y-t/2:.3f} {y+t/2:.3f} {z-t/2:.3f} {z+t/2:.3f} r=body"
net="\n".join([strand(a,50,50,.03) for a in (15,30,60,75,105,120,150,165)]+[strand(a,100,100,.045) for a in (22,67,113,158)]+[strand(a,50,50,.07,"C@pipe-steel","purlin") for a in (45,90,135)]+[strand(a,100,100,.09,"C@pipe-steel","purlin") for a in (45,90,135)]+[strand(a,200,200,.13,"C@pipe-steel","purlin") for a in (45,90,135)])
top=lambda z:9.8+3.6*math.sqrt(1-(z/4.27)**2)
ends="\n".join(f"box court-fence net-{n}-{k} D@net {s} {x} {x+.03} {9.5 if n=='s' else 9.8} {top(z):.3f} {z-w/2:.3f} {z+w/2:.3f} r=body" for n,x in (("s",-.76),("n",13.73)) for s,w,zs in ((50,.03,(-3.3,-2.4,-1.5,1.5,2.4,3.3)+((0,) if n=="n" else ())),(100,.045,(-2.9,-1.45,1.45,2.9))) for k,z in enumerate(zs))
ends+="\n"+"\n".join(f"box court-fence net-{n}-row-{k} D@net 50 {x} {x+.03} {y-.015} {y+.015} {-4.27*math.sqrt(1-((y-9.8)/3.6)**2):.3f} {4.27*math.sqrt(1-((y-9.8)/3.6)**2):.3f} r=body" for n,x in (("s",-.76),("n",13.73)) for k,y in enumerate((10.7,11.7,12.6)))
threepoint=" ".join(f"{11.7-4.05*math.cos(math.radians(a)):.3f},{4.05*math.sin(math.radians(a)):.3f}" for a in range(0,76,15))
mirror=" ".join(f"{11.7-4.05*math.cos(math.radians(a)):.3f},{-4.05*math.sin(math.radians(a)):.3f}" for a in range(0,76,15))
rail=bend([(-8.22,6.4,-.3),(-8.22,7.46,-.3),(-8.22,8.99,-2.76),(-8.22,8.99,-4.08),(-6.08,8.99,-4.08),(-6.08,8.99,-3),(-6.08,10.48,-.6),(-6.08,9.5,-.5)],.12,4)
def light(name,face,a0,a1,y0,y1,first,last=200,tone="C"):
    """🪟 One opening of the two long walls (face e or w) at its true place, a little larger at 1:200 and 1:500 when it is small."""
    e=face=="e"
    rows=[f"box {first} frame-{name} D@frame 50 {a0-.08} {a1+.08} {y0-.08} {y1+.08} {'-4.52 -4.5' if e else '4.5 4.52'} e .1"]
    grow=(0,.1,.2) if a1-a0<1 else (0,0,0)
    for span,g in zip(("50-100","200","500"),grow):
        if int(span.split("-")[0])<=last: rows.append(f"box {first} win-{name} {tone}@glass {span} {a0-g} {a1+g} {y0-g} {y1+g} {'-4.5-P -4.5' if e else '4.5 4.5+P'} e .08")
    return "\n".join(rows)
EAST=[("e-kitchen",-3.5,-1.1,1.25,2.45,200,"V"),("e-garage",6.45,8.85,1.55,2.45,200,"V"),("e-bed-1",-8.3,-5.9,4.15,5.55,500,"V"),("e-bath",-3.5,-1.1,4.65,5.55,200,"V"),("e-laundry",.85,1.65,4.65,5.55,100,"C"),("e-shower",3.9,4.7,4.65,5.55,200,"C"),("e-family",6.45,8.85,4.15,5.55,500,"V"),("e-study",-3.3,-1.3,7.25,8.6,500,"V"),("e-shower-2",.85,1.65,7.7,8.6,200,"C"),("e-bath-2",3.45,5.15,7.45,8.6,500,"V"),("e-main",8.25,8.85,7.25,7.85,200,"C"),("e-loggia",12.4,13,7.1,7.7,500,"C")]
WEST=[("w-living-1",-8.3,-5.9,.15,2.45,500,"V"),("w-living-2",-3.5,-1.1,.15,2.45,500,"V"),("w-wc",5,5.8,1.55,2.45,100,"C"),("w-entrance",6.7,9.1,1.05,2.45,200,"V"),("w-stair",.85,1.65,2.6,4.4,200,"C"),("w-bed-2",-8.3,-5.9,4.15,5.55,500,"V"),("w-bed-3",-3.5,-1.1,4.15,5.55,200,"V"),("w-bed-4a",5,5.8,4.65,5.55,200,"C"),("w-bed-4b",6.7,9.1,4.15,5.55,500,"V"),("w-stair-2",.85,1.65,5.7,7.5,500,"C"),("w-guest",-3.3,-1.3,7.25,8.6,500,"V"),("w-dressing",5,5.8,7.7,8.6,200,"C"),("w-main",7.6,8.2,7.45,8.05,200,"C"),("w-loggia",12.4,13,7.1,7.7,500,"C")]
lights="\n".join(light(n,n[0],a,b,c,d,"cantilever" if a>10 else "house",last,tone) for n,a,b,c,d,last,tone in EAST+WEST)
h.ends="^loggia-(glass|slide)"
h.cut(f"""
plate site soil D@soil 50-500 -8.5 8.5 -22,-1.15 18,-1.15 18,-.3 16.15,-.3 16,-.2 -22,-.2 g
box site garden V@lawn 50-500 -22 -13 -.2 0 -8.5 8.5 g
box site lawn-w V@lawn 50-500 -13 14 -.2 0 4.9 8.5 g
box site lawn-e V@lawn 50-500 -13 14 -.2 0 -8.5 -6.3 g
box site paving L@paving 50-500 -13 14 -.2 0 -6.3 4.9 g
box site street-edge H@asphalt 50-500 14 16.1 -.2 0 -8.5 8.5 g
box site street D@asphalt 50-500 16.1 18 -.3 -.12 -8.5 8.5 g
box site street-line C@asphalt 50 17.05 17.05+E -.12 -.12+K -8.5 8.5 g
box house heart G@concrete 50-500 -9.1 9.1 .1/.1/-.25/-.25 5.7/5.7/6.2/6.2 -3.6 3.88 v=
box house heart-upper G@concrete 50-500 -5.1 11.45 6.35/6.35/6.55/6.55 9.1 -3.88 3.88 v=
box house block-g D@concrete 50-100 -9.94 9.94 -.25 6.3 -4.44 4.44
box house block-u D@concrete 50-100 -5.94 10 6.3 9.5 -4.44 4.44
box house base O@skin 200-500 -10 10 -.25 6.55 -4.5 4.5
box house top O@skin 200-500 -6 10 6.55 9.8 -4.5 4.5
box house wall-e-low O@skin 50-100 -10 -6 -.25 6.55 -4.5 -4.44
box house wall-e O@skin 50-100 -6 9.98 -.25 9.8 -4.5 -4.44
box house wall-w-low O@skin 50-100 -10 -6 -.25 6.55 4.44 4.5
box house wall-w O@skin 50-100 -6 9.98 -.25 9.8 4.44 4.5
box house wall-s O@skin 50-100 -10 -9.94 -.25 6.55 -4.44 4.44
box house wall-n O@skin 50-100 9.94 10 -.25 5.75 -4.44 4.44
box house wall-top-s O@skin 50-100 -6 -5.94 6.4 9.8 -4.44 4.44
plate cantilever beam-e O@skin 50-500 -4.5 -4.3 10,5.75 13.7,5.75 14,6.05 14,9.8 10,9.8
plate cantilever beam-w O@skin 50-500 4.3 4.5 10,5.75 13.7,5.75 14,6.05 14,9.8 10,9.8
box cantilever block-c D@concrete 50-500 10 11.95 5.75 9.45 -4.3 4.3
box cantilever loggia-floor O@skin 50-500 11.95 14 5.75 6.35 -4.3 4.3 e 0 .3 0 0
box cantilever loggia-roof O@skin 50-500 11.95 14 9.05 9.45 -4.3 4.3
box cantilever tip-upstand O@skin 50-500 13.8/13.8/13.7/13.7 14 9.45 9.8 -4.3 4.3
box cantilever loggia-glass-1 V@glass 50-500 11.97-t 11.97+t 6.35 9.05 -4.3 -2.05
box cantilever loggia-slide C@glass 50-500 11.97-t 11.97+t 6.35 9.05 -2.05 0
box cantilever loggia-glass-3 V@glass 50-500 11.97-t 11.97+t 6.35 9.05 0 4.3
box cantilever loggia-rail V@rail-glass 50-500 13.7-t 13.7+t 6.35 7.4 -4.3 4.3
box cantilever loggia-rail-light C@rail-glass 50 13.7-t 13.7+t 7.4 7.4+E -4.3 4.3
box cantilever under-glow C@skin 50-200 10.5 13.3 5.75-E 5.75 -3.8 3.8
box house terrace L@paving 50-500 -9.7 -6 6.3/6.3/6.55/6.55 6.4/6.4/6.6/6.65 -4.3 4.3
box house terrace-rail-s V@rail-glass 50-500 -9.8-t -9.8+t 6.55 7.45 -4.3 4.3
box house terrace-rail-e V@rail-glass 50-500 -9.8 -6 6.55 7.45 -4.3-t -4.3+t
box house terrace-rail-w V@rail-glass 50-500 -9.8 -6 6.55 7.45 4.3-t 4.3+t
box house roof-deck L@paving 50-500 -5.8 -1 9.45 R -4.25 4.25
box house court H@court-surface 50-500 -1 10 9.45 R -4.25 4.25
box cantilever court-c H@court-surface 50-500 10 13.8/13.8/13.7/13.7 9.45 R -4.25 4.25
box house line-e G@line-paint 50-200 -.43 13.43 R R+K -3.98 -3.98+E
box house line-w G@line-paint 50-200 -.43 13.43 R R+K 3.98-E 3.98
box house line-s G@line-paint 50-200 -.43 -.43+E R R+K -3.98 3.98
box house line-n G@line-paint 50-200 13.43-E 13.43 R R+K -3.98 3.98
box house key-s G@line-paint 50-200 7.58 7.58+E R R+K -2.48 2.48
box house key-e G@line-paint 50-100 7.58 13.4 R R+K -2.48 -2.48+E
box house key-w G@line-paint 50-100 7.58 13.4 R R+K 2.48-E 2.48
ribp house arc-w G@line-paint 50-100 R R+K E {threepoint} 13.4,3.92
ribp house arc-e G@line-paint 50-100 R R+K E {mirror} 13.4,-3.92
{arches}
{net}
{ends}
bar court-fence gate-1 C@pipe-steel 50-100 -.8 -.72 9.5,-.63 11.63,-.63 11.63,-.55 9.5,-.55
bar court-fence gate-2 C@pipe-steel 50-100 -.8 -.72 9.5,.55 11.63,.55 11.63,.63 9.5,.63
bar court-fence gate-3 C@pipe-steel 50-100 -.8 -.72 11.55,-.63 11.63,-.63 11.63,.63 11.55,.63
box house hoop-post D@steel 50-200 13.45 13.57 9.5 12.55 -.06 .06
box house hoop-arm D@steel 50-200 12.24 13.45 12.43 12.55 -.05 .05
box house hoop-board V@rail-glass 50-200 12.22-t 12.22+t 12.25 13.15 -.6 .6
box house hoop-ring M@steel 50-200 11.6 12.2 12.5 12.56/12.58/12.62 -.23 .23 p .12
box house roof-rail-e V@rail-glass 50-200 -5.8 -.81 9.8 10.55 -4.3-t -4.3+t
box house roof-rail-w V@rail-glass 50-200 -5.8 -.81 9.8 10.55 4.3-t 4.3+t
box house roof-rail-se V@rail-glass 50-200 -5.8-t -5.8+t 9.8 10.55 -4.3 -.5
box house roof-rail-sw V@rail-glass 50-200 -5.8-t -5.8+t 9.8 10.55 .5 4.3
{lights}
box house frame-e-dining D@frame 50-100 -8.4 -5.8 .05 2.55 -4.52 -4.5 e .12
box house glass-e-dining V@glass 50-500 -8.3 -7.05 .15 2.45 -4.5-P -4.5 e .1
box sliding-door glass-slide C@glass 50-500 -7.15 -5.9 .15 2.45 -4.5-P-P -4.5-P e .1
box house frame-s-1 D@frame 50-100 -10.02 -10 .05 2.55 -3.8 -.6 f .12
box house frame-s-2 D@frame 50-100 -10.02 -10 .05 2.55 .6 3.8 f .12
box house glass-s-dining V@glass 50-500 -10-P -10 .15 2.45 -3.7 -2.2 f .1
box house glass-s-dining-2 C@glass 50-200 -10-P -10 .15 2.45 -2.2 -.7 f .1
box house glass-s-living V@glass 50-500 -10-P -10 .15 2.45 .7 2.2 f .1
box house glass-s-living-2 C@glass 50-200 -10-P -10 .15 2.45 2.2 3.7 f .1
box house frame-s-bed-1 D@frame 50 -10.02 -10 4.05 5.65 -3.8 -.6 f .12
box house frame-s-bed-2 D@frame 50 -10.02 -10 4.05 5.65 .6 3.8 f .12
box house glass-s-bed-1 V@glass 50-500 -10-P -10 4.15 5.55 -3.7 -.7 f .1
box house glass-s-bed-2 V@glass 50-500 -10-P -10 4.15 5.55 .7 3.7 f .1
box house door-terrace C@glass 50-200 -6-P -6 6.4/6.4/6.65 8.45 -.45 .45 f .1
box house door-guest C@glass 50-200 -6-P -6 6.4/6.4/6.65 8.45 1.75 2.65 f .1
box house gate D@frame 50-500 10 10+P .15 2.45 -3.9 -1.3 f .1
box house door L@door 50-200 10 10+P .15 2.45 1.3 2.4 f .1
box house door-side V@glass 50-200 10 10+P .15 2.45 2.5 3.9 f .1
box house door-light G@door 50 10 10+P 2.55 2.55+E 1.3 3.9
box house frame-n-family D@frame 50 10 10.02 4.05 5.65 -4 -1.2 f .12
box house frame-n-bed D@frame 50 10 10.02 4.05 5.65 1.2 4 f .12
box house glass-n-family V@glass 50-500 10 10+P 4.15 5.55 -3.9 -1.3 f .1
box house glass-n-bed V@glass 50-500 10 10+P 4.15 5.55 1.3 3.9 f .1
bar house stair-low D@steel 50-200 -8.2 -7.2 6.4,-.5 7.8,-2.74 7.8,-4.1 7.95,-4.1 7.95,-2.74 6.55,-.5
bar house stair-up D@steel 50-200 -7.1 -6.1 7.8,-2.74 9.33,-.5 9.33,.5 9.5,.5 9.5,-.5 7.95,-2.74
box house stair-landing D@steel 50-200 -7.2 -6.02 7.8 7.95 -4.1 -2.74
box house stair-post-s D@steel 50-100 -8.18 -8.1 6.4 7.8 -4.06 -3.98
box house stair-post-n D@steel 50-100 -6.2 -6.12 6.4 7.8 -4.06 -3.98
bar house stair-guard V@rail-glass 50-200 -8.25 -8.25+t+t 6.45,-.5 7.4,-.5 8.95,-2.74 8.95,-4.1 7.85,-4.1 7.85,-2.74
bar house stair-guard-up V@rail-glass 50-200 -7.13-t -7.13+t 7.95,-2.74 9.02,-2.95 10.5,-.5 10.5,.5 9.4,.5 9.4,-.5
pipe house stair-rail C@pipe-steel 50 .03 2 {rail}
box house heat-pump D@casing 50-500 -4.6 -3.5 9.5 10.45 2.9 3.4 e .1/.1/.1/0
box house heat-pump-fan C@casing 50 -4.3 -3.8 9.75 10.2 2.9-K 2.9 e .15
box house deck-arm L@larch 50-500 -10 -5.2 0 .15/.15/.17/.25 -6.3 -4.5
box house deck L@larch 50-500 -13 -10 0 .15/.15/.17/.25 -6.3 4.5
box house deck-line D@larch 50-100 -12.98 -10.1 .15 .16/.17 -5.4 -5.36/-5.3 n=9/5,z,1.1/2 r=body
""")
holes=lambda side:[(a,b,c,d) for _,a,b,c,d,_,_ in side]
hE,hW=holes(EAST)+[(-8.4,-5.8,.05,2.55)],holes(WEST)
gaps,widths=(.62,.94,.5,1.12,.7,.56,.98,.8,.46),(.18,.26,.16,.22,.3,.18,.24)
wide,broad=(1.25,1.7,1,1.95,1.45),(.34,.42,.3,.38)
foot=lambda x:5.8 if x>10 else .25
head=lambda x:6.5 if x<-6 else 9.76
for span,d,g,w in (("50",.04,gaps,widths),("100",.06,wide,broad)):
    h.ribs("e","house","timber-e","D@larch",span,-4.5-d,-4.5,[m for m in beat(-9.75,9.85,g,w) if abs(m[0]+6)>.2],(foot,head),hE,least=.4)
    h.ribs("e","cantilever","timber-ce","D@larch",span,-4.5-d,-4.5,beat(10.3,13.5,g,w),(5.8,9.76),hE,least=.4)
    h.ribs("e","house","timber-w","D@larch",span,4.5,4.5+d,[m for m in beat(-9.7,9.8,g[2:]+g[:2],w) if abs(m[0]+6)>.2],(foot,head),hW,least=.4)
    h.ribs("e","cantilever","timber-cw","D@larch",span,4.5,4.5+d,beat(10.4,13.5,g[2:]+g[:2],w),(5.8,9.76),hW,least=.4)
    h.ribs("f","house","timber-s","D@larch",span,-10-d,-10,beat(-4.15,4.2,g,w),(.25,6.5),[(-3.8,-.6,0,2.55),(.6,3.8,0,2.55),(-3.8,-.6,4.05,5.65),(.6,3.8,4.05,5.65)],least=.4)
    h.ribs("f","house","timber-n","D@larch",span,10,10+d,beat(-4.2,4.2,g,w),(.25,5.7),[(-3.95,-1.25,0,2.5),(1.25,3.95,0,2.6),(-4,-1.2,4.05,5.65),(1.2,4,4.05,5.65)],least=.4)
    h.ribs("f","house","timber-top-s","D@larch",span,-6-d,-6,beat(-4.1,4.2,g,w),(6.6,9.76),[(-.45,.45,6.4,8.45),(1.75,2.65,6.4,8.45)],least=.4)
    h.ribs("f","cantilever","timber-tip","D@larch",span,14,14+d*.5,beat(-4.1,4.1,g,w),(9.12,9.76))
h.why=('the roof court keeps its arches on the fence bone and the hoop, the cantilever its wall pair and loggia, every chosen opening is one pane, and the timbers that make the facade are single parts','der Dachplatz behält seine Bögen am Zaunknochen und den Korb, die Auskragung ihr Wandpaar und die Loggia, jede gewählte Öffnung ist eine Scheibe, und die Hölzer, die die Fassade ausmachen, sind Einzelteile')
h.run(["A bright hull with thick dark timbers cast upright into it in an irregular beat over all three storeys; the top storey reaches 4 m over the street and ends in a glass loggia, its few lights set for desk, tub, stair, bed and chair; on the roof a ball court with lines of light under seven equal cyan pipe arches and a thin net","Ein heller Rumpf, in den über alle drei Geschosse dicke dunkle Hölzer in unregelmäßigem Takt stehend eingegossen sind; das oberste Geschoss greift 4 m über die Straße und endet in einer gläsernen Loggia, seine wenigen Lichter sind für Schreibtisch, Wanne, Treppe, Bett und Sessel gesetzt; auf dem Dach ein Ballfeld mit Lichtlinien unter sieben gleichen cyanfarbenen Rohrbögen und einem dünnen Netz","Plan, storey levels, the 4 m cantilever, the arch span and every opening of the house at its true place; the lower edge of the bridge tip chamfered, each arch one smooth half ellipse","Grundriss, Geschosshöhen, die 4 m Auskragung, die Bogenspannweite und jede Öffnung des Hauses am wahren Ort; die Unterkante der Brückenspitze gefast, jeder Bogen eine glatte Halbellipse"],
[["The cast timbers as strips interrupted at the openings, skin walls before a dark core, panes set back in dark frames, court lines, hoop, net as few thin lines","Die eingegossenen Hölzer als Streifen, an den Öffnungen unterbrochen, Hautwände vor dunklem Kern, zurückgesetzte Scheiben in dunklen Rahmen, Feldlinien, Korb, Netz als wenige dünne Linien","Rooms, stairs, wall layers, sills, most net lines, bolts, free throw circle","Räume, Treppen, Wandschichten, Fensterbänke, die meisten Netzlinien, Schrauben, Freiwurfkreis"],
["About half as many timbers, almost twice as broad, net as four lines and four uprights per end","Etwa halb so viele Hölzer, fast doppelt so breit, Netz als vier Linien und vier Stäbe je Stirn","Frames of the small windows, handrail of the court stair, door light","Rahmen der kleinen Fenster, Handlauf der Platztreppe, Türlicht"],
["One smooth block per storey group, small windows enlarged at their place, arches and three purlins without the net, the court with its boundary and key line","Ein glatter Block je Geschossgruppe, kleine Fenster an ihrem Ort vergrößert, Bögen und drei Pfetten ohne Netz, das Feld mit Umriss und Zonenlinie","Timbers, frames, net, gate, laundry and toilet window","Hölzer, Rahmen, Netz, Tor, Waschraum- und WC-Fenster"],
["Massing blocks with the large panes, one enlarged light per bridge wall, the seven arches","Baumassen mit den großen Scheiben, ein vergrößertes Licht je Brückenwand, die sieben Bögen","Purlins, court lines, hoop, small windows, court stair, roof guards, under-glow","Pfetten, Feldlinien, Korb, kleine Fenster, Platztreppe, Dachgeländer, Unterlicht"]])
