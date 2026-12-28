"""🛸 Corner football house: a navy hull pressed with one field of lit roundels, its upper storey cut along the 75° plot corner and hovering 8 m west and 5 m east as a bridge with few chosen cyan lights, both ends glass; its whole roof a pitch of light under seven equal cyan pipe arches and a thin net"""
import math
from house_studio import House, bend
h=House("corner-football-house",dict(D="concrete",H="skin",L="skin",V="glass",O="glass",C="glass",M="steel-white",G="glass"))
h.outline={100:.12,200:.1,500:.05}
h.consts["B"]=(.08,.1,.14,.2)
h.consts["Q"]=(.031,.031,.052,.104)
h.consts["T"]=(6.68,6.68,6.67,6.6)
BOW=((7.85,7.4),(8.22,7.34),(8.62,7.13),(8.93,6.85),(9.26,6.43),(9.6,5.84),(9.92,5.08),(10.19,4.2),(10.41,3.22),(10.57,2.18),(10.66,1.1),(10.69,0))
RIB=[(y,-z) for y,z in BOW]+[(y,z) for y,z in BOW[-2::-1]]
ARCH=[.2+3.7*i for i in range(7)]
def bow(x,dy=0,dz=0):
    """🌈 One arch of the cage: plumb at both parapets, flat at the crown, one line."""
    return " ".join(f"{x:.3f},{y-dy*(y-7.85)/2.84:.3f},{z*(1-dz):.3f}" for y,z in RIB)
def rise(z):
    """📐 Height of the net above the parapet line at the distance z from the axis."""
    z=abs(z)
    for (y0,z0),(y1,z1) in zip(BOW,BOW[1:]):
        if z1<=z<=z0: return y1+(y0-y1)*(z-z1)/(z0-z1)-.08
def side(y):
    """📐 Half width of the net at the height y."""
    for (y0,z0),(y1,z1) in zip(BOW,BOW[1:]):
        if y0<=y<=y1: return z0+(z1-z0)*(y-y0)/(y1-y0)-.05
arches="\n".join(f"pipe house arch-{i+1} C@steel-turquoise 50-500 .06/.075/.11/.17 2 {bow(x)}" for i,x in enumerate(ARCH))
cord=lambda n,f,s,z,t,v="v=ef": f"box house {n} {f} {s} .2 22.4 {rise(z)-t/2:.3f} {rise(z)+t/2:.3f} {z-t/2:.3f} {z+t/2:.3f} r=body {v}"
net="\n".join([cord(f"purlin-{i}","C@steel-turquoise",s,z,t,"") for s,t in (("50",.07),("100",.1),("200",.14)) for i,z in enumerate((-4.18,0,4.18))]+[cord(f"net-{i}","D@net","50",z,.03) for i,z in enumerate((-7.15,-6.5,-5.5,-2.8,-1.4,1.4,2.8,5.5,6.5,7.15))]+[cord(f"net-{i}","D@net","100",z,.045) for i,z in enumerate((-6.4,-2.1,2.1,6.4))]+[f"pipe house net-hoop-{i+1} D@net 50 .015 2 {bow(x+1.85,.08,.008)} v=ef" for i,x in enumerate(ARCH[:-1])])
ends="\n".join(f"box house net-{n}-{k} D@net {s} {x} {x+.03} {y0} {rise(z):.3f} {z-t/2:.3f} {z+t/2:.3f} r=body" for n,x,y0 in (("e",.18,7.85),("w",22.39,6.75)) for s,t,zs in (("50",.03,(-6.2,-3.1,-1.55,0,1.55,3.1,4.65,6.2)),("100",.045,(-3,0,3,6))) for k,z in enumerate(zs))
ends+="\n"+"\n".join(f"box house net-{n}-row-{k} D@net 50 {x} {x+.03} {y-.015} {y+.015} {-side(y):.3f} {side(y):.3f} r=body" for n,x in (("e",.18),("w",22.39)) for k,y in enumerate((8.84,9.46,10.1)))
gate=bend([(22.4,6.75,-5.6),(22.4,8.85,-5.6),(22.4,8.85,-4.4),(22.4,6.75,-4.4)],.3,4)
guard=bend([(22.77,7.75,-7.2),(22.77,7.75,-6.14),(26.61,7.75,-6.14),(26.61,6.75,-6.14)],.3,5)
west=lambda z:20.4-.26797*(z+7.6)
def skew(name,tone,span,z0,z1,y0,y1,d="Q"):
    """📐 One pane on the skewed west front of the ground floor, between z0 and z1."""
    return f"slab house {name} {tone} {span} {y0} {y1} {west(z0):.3f},{z0} {west(z0):.3f}+{d},{z0} {west(z1):.3f}+{d},{z1} {west(z1):.3f},{z1}"
def light(name,wall,a0,a1,y0,y1,last=200,tone="C",to=None):
    """🪟 One chosen window of a long wall (n or s) at its true place, a little larger at 1:200 and 1:500 when it is small; the frame reaches `to` when a leaf stands beside the pane."""
    n=wall=="n"
    rows=[f"box house frame-{name} D@frame 50 {a0-.08} {(to or a1)+.08} {y0-.08} {y1+.08} {'-7.62 -7.6' if n else '7.6 7.62'} e .1"]
    for span,g in zip(("50-100","200","500"),(0,.1,.2) if a1-a0<1 else (0,0,0)):
        if int(span.split("-")[0])<=last: rows.append(f"box house win-{name} {tone}@glass {span} {a0-g} {a1+g} {y0-g} {y1+g} {'-7.6-P -7.6' if n else '7.6 7.6+P'} e .08")
    return "\n".join(rows)
NORTH=[("n-shower",9.5,10.9,1.7,2.3,200,"C"),("n-wc",13.9,14.5,1.7,2.3,200,"C"),("n-office",17.1,18.5,1.1,2.3,500,"V"),("n-child",3.1,3.7,4.34,4.94,500,"C"),("n-bath",8.3,9.7,4.34,5.6,500,"V"),("n-laundry",12.7,13.3,4.34,4.94,200,"C"),("n-wc-up",13.9,14.5,5,5.6,200,"C"),("n-play",17.1,18.5,4.34,5.6,500,"V"),("n-stair",22.7,23.3,5,5.6,500,"C")]
SOUTH=[("s-loggia",.6,1.2,4.34,4.94,200,"C"),("s-child",3,3.6,4.34,4.94,500,"C"),("s-corridor",7,7.6,4.34,4.94,200,"C"),("s-hall",9.8,12,3.68,5.6,500,"V"),("s-bath",14.5,15.3,4.34,5.6,200,"C"),("s-bed",19,19.6,4.34,4.94,200,"C"),("s-lounge",22.2,22.8,4.34,4.94,500,"C")]
lights="\n".join(light(n,n[0],*r) for n,*r in NORTH+SOUTH)
h.free="^pitch-stair|^spine"
h.flush="^glass-(ue|play|gallery|master)"
h.cut(f"""
slab site soil D@soil 50-500 -2.15 -G -6,-15.6 40.167,-15.6 31,18.6 -6,18.6 g
slab site street D@asphalt 50-500 -G -.03 -6,-15.6 40.167,-15.6 31,18.6 27.38,18.6 35.606,-12.1 -6,-12.1 g
slab site kerb L@stone 50-500 -G 0 -6,-12.1 35.606,-12.1 27.38,18.6 27.225,18.6 35.41,-11.95 -6,-11.95 g
slab site lawn-n V@lawn 50-500 -G 0 -6,-11.95 35.41,-11.95 34.245,-7.6 -6,-7.6 g
box site lawn-e V@lawn 50-500 -6 0 -G 0 -7.6 18.6 g
slab site lawn-s V@lawn 50-500 -G 0 0,13.6 28.565,13.6 27.225,18.6 0,18.6 g
slab site lawn-w V@lawn 50-500 -G 0 26.2,.1 32.18,.1 28.565,13.6 16.327,13.6 16.327,7.6 26.2,7.6 g
slab site forecourt H@paving 50-500 -G 0 20.4,-7.6 34.245,-7.6 32.18,.1 18.337,.1 g
slab site play-gravel L@gravel 50-500 -G 0 18.337,.1 26.2,.1 26.2,7.6 16.327,7.6 g
box site play-pad M@epdm 50-200 20.4 25.6 0 .02/.03/.05 2.4 2.4+B g
box site play-pad-2 M@epdm 50-200 20.4 25.6 0 .02/.03/.05 6-B 6 g
box site play-pad-3 M@epdm 50-200 20.4 20.4+B 0 .02/.03/.05 2.4+B 6-B g
box site play-pad-4 M@epdm 50-200 25.6-B 25.6 0 .02/.03/.05 2.4+B 6-B g
slab site terrace-ne L@paving 200-500 -G .13 0,-7.6 5,-7.6 5,7.6 13,7.6 13,9.9 8.6,9.9 8.6,13.6 0,13.6 g
slab site terrace-sw L@paving 200-500 -G .13 13,7.6 16.327,7.6 16.327,13.6 8.6,13.6 8.6,12.7 13,12.7 g
box site terrace-cover L@paving 50-100 0 5 -G .13 -7.6 13.6 g
box site terrace-e L@paving 50-100 5 8.6 -G .13 7.6 13.6 g
box site terrace-w L@paving 50-100 13 16.327 -G .13 7.6 13.6 g
box site terrace-n L@paving 50-100 8.6 13 -G .13 7.6 9.9 g
box site terrace-s L@paving 50-100 8.6 13 -G .13 12.7 13.6 g
slab site entrance-step L@stone 50-200 0 .13 20.41,-2.4 19.74,.1 18.34,.1 19.01,-2.4
box site pool-box D@concrete 50-500 8.6 13 -1.65 -1.45 9.9 12.7
box pool-water water O@water 50-500 8.8 12.8 -1.45 .03/.03/.03/.08 10.1 12.5 g
box pool-water pool-light C@water 50-100 9.2 12.4 -.01 .03 11.3 11.3+E g
box site lounger L@timber 50-200 5.8 7.8 .13 .48 10.3 11.1 p .1 n=2,z,1.1 r=body
slab house heart-g G@concrete 50-500 .05/.05/-.3/-.3 2.65/2.65/2.75/2.75 5.9,-6.7 19.15,-6.7 15.55,6.7 5.9,6.7 v=
slab house heart-u G@concrete 50-500 3.4 6.2/6.2/T/T 2.95,-6.8 18.7,-6.8 18.7,.4 22.07,.4 20.35,6.8 2.95,6.8 v=
slab house core-g D@concrete 50-100 -.3 2.75 5.06,-7.54 20.32,-7.54 16.28,7.54 5.06,7.54
slab house ground H@skin 200-500 -.3 2.75 5,-7.6 20.4,-7.6 16.327,7.6 5,7.6
box house wall-g-n H@skin 50-100 5 20.35 -.3 2.75 -7.6 -7.54
box house wall-g-e H@skin 50-100 5 5.06 -.3 2.75 -7.54 7.54
box house wall-g-s H@skin 50-100 5 16.3 -.3 2.75 7.54 7.6
slab house wall-g-w H@skin 50-100 -.3 2.75 20.32,-7.54 20.384,-7.54 16.343,7.54 16.28,7.54
plate house wall-u-n H@skin 50-500 -7.6 -7.2 0,2.75 28.05,2.75 28.4,3.1 28.4,7.85 0,7.85
plate house wall-u-s H@skin 50-500 7.2 7.6 0,2.75 23.99,2.75 24.34,3.1 24.34,7.85 0,7.85
slab house core-u D@concrete 50-500 2.75 T 2.02/2.02/2.1/2.2,-7.2 19.6,-7.2 19.6,.12 23.1,.12 21.18,7.2 2.02/2.02/2.1/2.2,7.2
box house east-floor H@skin 50-500 0 2.02/2.02/2.1/2.2 2.75 3.4 -7.2 7.2
box house east-roof H@skin 50-500 0 2.02/2.02/2.1/2.2 6.2 T -7.2 7.2
box house east-parapet H@skin 50-500 0 .3 T 7.85 -7.2 7.2
slab house west-floor H@skin 50-500 2.75 3.4 19.6,-7.2 28.293,-7.2 24.434,7.2 21.18,7.2 23.1,.12 19.6,.12
slab house west-roof H@skin 50-500 6.2 T 19.6,-7.2 27.879,-7.2 24.02,7.2 21.18,7.2 23.1,.12 19.6,.12
slab house nose H@skin 50-500 6.2 6.75 27.879,-7.2 28.293,-7.2 24.434,7.2 24.02,7.2
slab house under-glow C@skin 50-200 2.75-E 2.75 21,-6.6 27.4,-6.6 23.85,6.6 17.45,6.6
box house under-glow-e C@skin 50-200 .4 4.6 2.75-E 2.75 -6.8 6.8
box house glass-ue V@glass 50 2.02-P 2.02 3.4 6.2 -4.85 -2.5 f .08 n=2,z,2.5
box house glass-ue-3 V@glass 50 2.02-P 2.02 3.4 6.2 2.5 4.85 f .08
box house glass-ue-slide C@glass 50 2.02-P 2.02 3.4 6.2 -7.2 -4.91 f .08
box house glass-ue-slide-2 C@glass 50 2.02-P 2.02 3.4 6.2 .06 2.35 f .08
box house glass-ue-slide-3 C@glass 50 2.02-P 2.02 3.4 6.2 4.91 7.2 f .08
box house glass-ue-a V@glass 100-500 2.02-P 2.02 3.4 6.2 -7.2 -2.5
box house glass-ue-b C@glass 100-500 2.02-P 2.02 3.4 6.2 -2.35 2.35
box house glass-ue-c V@glass 100-500 2.02-P 2.02 3.4 6.2 2.5 7.2
box house east-rail O@safety-glass 50-500 .05 .05+t+t 3.4 4.5 -7.2 7.2
box house glass-play-slide C@glass 50-500 19.6 19.6+t+t 3.4 6.2 -7.2 -4.5
box house glass-play V@glass 50-500 19.6 19.6+t+t 3.4 6.2 -4.44 -1.75
box house glass-gallery C@glass 50-200 19.6 19.6+t+t 3.4 6.2 -1.55 -.55
slab house glass-master V@glass 50-500 3.4 6.2 23.1,.12 23.1+t+t,.12 22.157+t+t,3.6 22.157,3.6
slab house glass-master-slide C@glass 50-500 3.4 6.2 22.14,3.66 22.14+t+t,3.66 21.18+t+t,7.2 21.18,7.2
box house spine-fin L@concrete 50-500 19.6 26.2 3.4 6.2 -.12 .12
slab house terrace-rail O@safety-glass 50-500 3.4 4.5 28.23-t-t,-7.2 28.23,-7.2 26.334,-.12 26.334-t-t,-.12
slab house loggia-rail O@safety-glass 50-500 3.4 4.5 26.267-t-t,.12 26.267,.12 24.371,7.2 24.371-t-t,7.2
slab house roof-rail O@safety-glass 50-500 6.75 7.85 28.23-t-t,-7.2 28.23,-7.2 24.371,7.2 24.371-t-t,7.2
slab house roof-rail-light C@safety-glass 50 7.85 7.85+E 28.23-t-t,-7.2 28.23,-7.2 24.371,7.2 24.371-t-t,7.2
slab house turf V@roof-turf 50-500 T 6.75 .3,-7.2 27.879,-7.2 24.02,7.2 .3,7.2 r=body
box house pitch-n G@line-paint 50-500 1.3 21.3 6.75 6.75+K -6 -6+E
box house pitch-s G@line-paint 50-500 1.3 21.3 6.75 6.75+K 6-E 6
box house pitch-e G@line-paint 50-500 1.3 1.3+E 6.75 6.75+K -6+E 6-E
box house pitch-w G@line-paint 50-500 21.3-E 21.3 6.75 6.75+K -6+E 6-E
box house pitch-m G@line-paint 50-500 11.3-E*.5 11.3+E*.5 6.75 6.75+K -6+E 6-E
box house pitch-box-e G@line-paint 50-200 4.3-E 4.3 6.75 6.75+K -3 3
box house pitch-box-e-n G@line-paint 50-100 1.35 4.25 6.75 6.75+K -3 -3+E n=2,z,5.95
box house pitch-box-w G@line-paint 50-200 18.3 18.3+E 6.75 6.75+K -3 3
box house pitch-box-w-n G@line-paint 50-100 18.35 21.25 6.75 6.75+K -3 -3+E n=2,z,5.95
box house goal-post-e M@steel-white 50-500 1.26/1.24/1.2/1.15 1.34/1.36/1.4/1.45 6.75 8.67/8.65/8.55/8.45 -1.54/-1.56/-1.6/-1.7 -1.46/-1.44/-1.4/-1.4 n=2,z,3/3/3/3.1
box house goal-bar-e M@steel-white 50-500 1.26/1.24/1.2/1.15 1.34/1.36/1.4/1.45 8.67/8.65/8.55/8.45 8.75 -1.54/-1.56/-1.6/-1.7 1.54/1.56/1.6/1.7
box house goal-post-w M@steel-white 50-500 21.26/21.24/21.2/21.15 21.34/21.36/21.4/21.45 6.75 8.67/8.65/8.55/8.45 -1.54/-1.56/-1.6/-1.7 -1.46/-1.44/-1.4/-1.4 n=2,z,3/3/3/3.1
box house goal-bar-w M@steel-white 50-500 21.26/21.24/21.2/21.15 21.34/21.36/21.4/21.45 8.67/8.65/8.55/8.45 8.75 -1.54/-1.56/-1.6/-1.7 1.54/1.56/1.6/1.7
plate house goal-stay-e D@steel-white 50 -1.53 -1.47 .47,6.75 .55,6.75 1.33,8.67 1.25,8.67 n=2,z,3 r=body
plate house goal-stay-w D@steel-white 50 -1.53 -1.47 22.05,6.75 22.13,6.75 21.35,8.67 21.27,8.67 n=2,z,3 r=body
{lights}
{arches}
{net}
{ends}
pipe house cage-gate C@steel-turquoise 50-100 .03/.045 2 {gate}
pipe house stair-guard C@steel-turquoise 50-200 .03/.045/.07 2 {guard}
box house stair-glass-s O@safety-glass 50-200 23.03 26.31 6.75 7.72 -6.14-t -6.14+t
box house stair-glass-e O@safety-glass 50-200 22.77-t 22.77+t 6.75 7.72 -7.2 -6.4
box house stair-well D@concrete 50-200 22.85 26.5 6.75 6.75+K -7.18 -6.2
plate house pitch-stair L@concrete 50-200 -7.2 -6.2 21.75,3.4 22.3,3.4 26.61,6.35 26.61,6.6 26.2,6.6 21.75,3.6
box house pitch-stair-glass O@safety-glass 50-200 21.75 26.6 3.4 6.2 -6.2 -6.2+t+t
{light('g-kitchen','s',6.6,7.33,.15,2.55,500,'V',8)}
box house slide-kitchen C@glass 50-200 7.27 8 .15 2.55 7.6+P 7.6+P+P e .1
box house frame-dining D@frame 50-100 8.9 12.9 .05 2.65 7.6 7.62 e .12
box house glass-dining-1 V@glass 50 9 9.92 .15 2.55 7.6 7.6+P e .1
box house glass-dining-2 V@glass 50 9.98 10.9 .15 2.55 7.6 7.6+P e .1
box house glass-dining V@glass 100-500 9 10.9 .15 2.55 7.6 7.6+P e .1
box sliding-door glass-slide C@glass 50-500 10.87 11.88 .15 2.55 7.6+P 7.6+P+P e .1
box house glass-dining-4 V@glass 50-500 11.85 12.8 .15 2.55 7.6 7.6+P e .1
{light('g-living','s',13.8,14.53,.15,2.55,500,'V',15.2)}
box house slide-living C@glass 50-200 14.47 15.2 .15 2.55 7.6+P 7.6+P+P e .1
box house glass-ge-guest V@glass 50-200 5-P 5 1.1 2.55 -5.5 -4.1 f .1
box house door-ge C@glass 50-200 5-P 5 .15 2.55 -2.45 -1.55 f .1
box house glass-ge-kitchen V@glass 50-500 5-P 5 1.1 2.55 1.3 3.5 f .1
box house glass-ge-slide C@glass 50-200 5-P 5 .15 2.55 4.9 6.3 f .1
{skew('glass-gw-office','V@glass','50-500',-6.52,-5.17,.15,2.55)}
{skew('glass-gw-hall','V@glass','50-200',-3.82,-2.47,.15,2.55)}
{skew('door','L@oak','50-200',-1.74,-.68,.15,2.55)}
{skew('door-light','G@oak','50',-1.74,-.68,2.62,2.67)}
{skew('glass-gw-living','V@glass','50-500',1.98,4.87,.15,2.55)}
box swing-seat seat L@timber 50-500 22.8 23.2 .44/.44/.4/.38 .5 3.93 4.47
box swing-seat rope-a C@rope 50-500 23-r 23+r .5 2.75 3.98-r 3.98+r
box swing-seat rope-b C@rope 50-500 23-r 23+r .5 2.75 4.42-r 4.42+r
"""+"\n".join(f"pipe house rd-w-{k} L@skin {s} {r} 2 {west(z):.3f},{y},{z} {west(z)+d*.9659:.3f},{y},{z+d*.2588:.3f}" for s,r,d,spots in (("50",.5,.03,((-4.5,.55),(-4.5,1.75),(.6,.55),(.6,1.75),(6.1,.55),(6.1,1.75))),("100",.6,.04,((-4.5,1.4),(.65,1.4),(6.2,1.4)))) for k,(z,y) in enumerate(spots,1)))
holes=lambda wall:[(a-.08,b+.08,c-.08,d+.08) for _,a,b,c,d,_,_ in wall]
cutn=holes(NORTH)+[(-1,5,-1,2.75),(20.35,40,-1,2.75)]
cuts=holes(SOUTH)+[(-1,5,-1,2.75),(16.3,40,-1,2.75),(6.5,8.1,0,2.65),(8.9,12.9,0,2.65),(13.7,15.3,0,2.65)]
axes=lambda a,step,n:[a+step*i for i in range(n)]
rows,disc=(.95,2.17,3.39,4.61,5.83,7.05),(.54,.54)
h.field("e","house","rd-n","L@skin","50",-7.63,-7.6,axes(.75,1.37,20),rows,disc,cutn,"roundel")
h.field("e","house","rd-s","L@skin","50",7.6,7.63,axes(.75,1.37,18),rows,disc,cuts+[(24.3,40,0,9)],"roundel",margin=.03)
h.field("f","house","rd-e","L@skin","50",-.03,0,axes(-6.35,1.41,10),(7.05,),disc,[],"roundel")
h.field("f","house","rd-ge","L@skin","50",4.97,5,axes(-6.6,1.3,11),(.95,2.13),disc,[(-5.6,-4,1,2.65),(-2.55,-1.45,0,2.65),(1.2,3.6,1,2.65),(4.8,6.4,0,2.65)],"roundel",stagger=False)
big,few=(.74,.74),(1.95,3.65,5.35,7.02)
h.field("e","house","rd-n","L@skin","100",-7.64,-7.6,axes(1,1.89,15),few,big,cutn,"roundel")
h.field("e","house","rd-s","L@skin","100",7.6,7.64,axes(1,1.89,13),few,big,cuts+[(24.3,40,0,9)],"roundel")
h.field("f","house","rd-e","L@skin","100",-.04,0,axes(-6.3,1.8,8),(7.02,),(.7,.7),[],"roundel")
h.why=('the roof pitch with its lines, goals and seven arches, the open glazed ends with their glass rails, one pane per chosen window, the swing on its own bone, the pool and the terrain of the street corner are single parts','das Dachspielfeld mit Linien, Toren und sieben Bögen, die offenen verglasten Enden mit ihren Glasgeländern, eine Scheibe je gewähltem Fenster, die Schaukel am eigenen Knochen, der Pool und das Gelände der Straßenecke sind Einzelteile')
h.run(["A navy hull pressed with one field of lit roundels; its upper storey, cut along the 75° plot corner, hovers 8 m west over carport and entrance and 5 m east over the covered terrace, open and glazed at both ends, with few cyan lights set for bed, desk, bath, stair and seat; its whole roof is a pitch of light under seven equal cyan pipe arches and a thin net, a swing hangs on two ropes of light below","Ein marineblauer Rumpf, in den ein Feld heller Rundscheiben gedrückt ist; sein Obergeschoss, entlang der 75°-Grundstücksecke geschnitten, schwebt 8 m nach Westen über Carport und Eingang und 5 m nach Osten über der gedeckten Terrasse, an beiden Enden offen und verglast, mit wenigen cyanfarbenen Lichtern für Bett, Schreibtisch, Bad, Treppe und Sitz; sein ganzes Dach ist ein Spielfeld aus Licht unter sieben gleichen cyanfarbenen Rohrbögen und einem dünnen Netz, darunter hängt eine Schaukel an zwei Lichtseilen","Plan with the skewed west side, levels, both overhangs, the pitch of 20 x 12 m and every opening of the house at its true place; the lower edge of the west tips chamfered, each arch one smooth line","Grundriss mit der schrägen Westseite, Höhen, beide Überstände, das Spielfeld von 20 x 12 m und jede Öffnung des Hauses am wahren Ort; die Unterkante der Westspitzen gefast, jeder Bogen eine glatte Linie"],
[["The pressed roundels as discs about twice their size on one plane, whole ones only, in staggered rows round the house; skin walls before a dark core, panes set back in dark frames, pitch lines with goal areas, net as few thin cords","Die gedrückten Rundscheiben als etwa doppelt so große Scheiben in einer Ebene, nur ganze, in versetzten Reihen um das Haus; Hautwände vor dunklem Kern, zurückgesetzte Scheiben in dunklen Rahmen, Feldlinien mit Torräumen, Netz als wenige dünne Schnüre","Rooms, inner stair, wall layers, footings, plant, most of the net","Räume, Innentreppe, Wandschichten, Fundamente, Technik, der größte Teil des Netzes"],
["The roundels as fewer, larger discs, one pane per child's room, net as four cords and four uprights per end","Die Rundscheiben als wenige größere Scheiben, eine Scheibe je Kinderzimmer, Netz als vier Schnüre und vier Stäbe je Ende","Frames of the small windows, goal stays, rail and door light","Rahmen der kleinen Fenster, Torstützen, Geländer- und Türlicht"],
["One smooth block per storey, small windows enlarged at their place, arches and three purlins without the net","Ein glatter Block je Geschoss, kleine Fenster an ihrem Ort vergrößert, Bögen und drei Pfetten ohne Netz","Roundels, frames, net, cage gate, pool light","Rundscheiben, Rahmen, Netz, Käfigtor, Beckenlicht"],
["Massing blocks with the large panes, two enlarged lights per long wall, the seven arches over the pitch lines and goals","Baumassen mit den großen Scheiben, zwei vergrößerte Lichter je Längswand, die sieben Bögen über Feldlinien und Toren","Purlins, goal areas, doors, under-glow, roof stair, small windows","Pfetten, Torräume, Türen, Unterlicht, Dachtreppe, kleine Fenster"]])
