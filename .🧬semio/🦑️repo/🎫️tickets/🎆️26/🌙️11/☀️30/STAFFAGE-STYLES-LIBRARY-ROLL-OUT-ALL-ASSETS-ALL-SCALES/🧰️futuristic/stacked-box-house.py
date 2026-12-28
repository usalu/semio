"""🛸 Stacked box house: three smooth bright boxes turned 15° against each other over the slope, their long walls beams with few chosen cyan lights, their ends glass, and one magenta pipe that rails the terrace between them and rises in one bend to the box that holds it"""
import math
from house_studio import House, bend
h=House("stacked-box-house",dict(D="concrete",H="concrete",L="concrete",V="triple-glazing",O="skin",C="triple-glazing",M="violet-steel",G="glass"))
FRAMES=dict(m=((-4.0852,-2.7972),15),t=((-5.754,-5.2677),30))
def at(f,a,b,ka=0,kb=0,sym="P"):
    """📐 The world point `x,z` of the local point (a along, b across) of the turned box f, moved ka and kb times the per-scale constant sym."""
    (x,z),deg=FRAMES[f]; c,s=math.cos(math.radians(deg)),math.sin(math.radians(deg))
    grow=lambda u,v: f"{ka*u+kb*v:+.4f}*{sym}" if ka or kb else ""
    return f"{x+a*c-b*s:.4f}{grow(c,-s)},{z+a*s+b*c:.4f}{grow(s,c)}"
def quad(f,a0,a1,b0,b1,k0=0,k1=0,sym="P",along=False):
    """📐 The four corners of a local rectangle; k0 and k1 move its low and high side (across, or along with `along`) by the constant."""
    if along: return " ".join((at(f,a0,b0,k0,0,sym),at(f,a1,b0,k1,0,sym),at(f,a1,b1,k1,0,sym),at(f,a0,b1,k0,0,sym)))
    return " ".join((at(f,a0,b0,0,k0,sym),at(f,a1,b0,0,k0,sym),at(f,a1,b1,0,k1,sym),at(f,a0,b1,0,k1,sym)))
DEEP=dict(m=6.04,t=6.01)
def light(name,f,side,a0,a1,y0,y1,last=200,tone="C"):
    """🪟 One chosen window of a long wall at its true place: framed at 1:50, a little larger at 1:200 and 1:500."""
    s,n=(0,0,-1,0),(DEEP[f],DEEP[f],0,1)
    b0,b1,k0,k1=s if side=="s" else n
    out=[f"slab house frame-{name} D@frame 50 {y0-.08} {y1+.08} {quad(f,a0-.08,a1+.08,b0,b1,.65*k0,.65*k1)}"]
    for span,g in (("50-100",0),("200",.1),("500",.2)):
        if int(span.split("-")[0])<=last: out.append(f"slab house win-{name} {tone}@triple-glazing {span} {y0-g} {y1+g} {quad(f,a0-g,a1+g,b0,b1,k0,k1)}")
    return "\n".join(out)
pipe=bend([(-5.34,5.93,-4.8),(-5.34,4.4,-4.8),(6.8,4.4,-4.8),(6.8,4.4,.1)],1.2,8)
SOIL="-5.35,-21 -5.35,-2 -3.05-G,-2 -3.05-G,-16.33 -3.9-G,-21"
BANK="-5.35,-2 -5.35,4 -G,4 -3.05-G,-2"
BANKLAWN="-3.05-G,-2 -G,4 0,4 -3.05,-2"
h.dark={"heart-middle":(200,500),"heart-top":(200,500)}
h.cut(f"""
bar site hill-front D@soil 50-200 -15 17 {SOIL} g
bar site hill-front V@lawn 500 -15 17 {SOIL} g
bar site hill-bank-w D@soil 50-200 -15 -10.2 {BANK} g
bar site hill-bank-e D@soil 50-200 7 17 {BANK} g
bar site hill-bank-w V@lawn 500 -15 -10.2 -5.35,-2 -5.35,4 0,4 -3.05,-2 g
bar site hill-bank-e V@lawn 500 7 17 -5.35,-2 -5.35,4 0,4 -3.05,-2 g
box site hill-house D@soil 50-500 -10.2 7 -5.35 -3.15 -2 4 g
bar site hill-back D@soil 50-200 -15 17 -5.35,4 -5.35,14 1.5-G,14 .39-G,6.5 -G,6.5 -G,4 g
bar site hill-back V@lawn 500 -15 17 -5.35,4 -5.35,14 1.5,14 .39,6.5 0,6.5 0,4 g
bar site lawn-front V@lawn 50-200 -15 17 -3.9-G,-21 -3.05-G,-16.33 -3.05,-16.33 -3.9,-21 g
bar site lawn-bank-w V@lawn 50-200 -15 -10.2 {BANKLAWN} g
bar site lawn-bank-e V@lawn 50-200 7 17 {BANKLAWN} g
bar site lawn-up V@lawn 50-200 -15 17 .39-G,6.5 1.5-G,14 1.5,14 .39,6.5 g
slab site lawn V@lawn 100-500 -3.05-G -3.05 -15,-16.33 17,-16.33 17,-2 10.15,-2 10.15,-4.4 7.6,-4.4 7.6,-13.7 -7.6,-13.7 -7.6,-2 -15,-2 g
box site lawn-front-flat V@lawn 50 -15 17 -3.05-G -3.05 -16.33 -13.7 g
box site lawn-side-w V@lawn 50 -15 -7.6 -3.05-G -3.05 -13.7 -2 g
slab site lawn-side-e V@lawn 50 -3.05-G -3.05 7.6,-13.7 17,-13.7 17,-2 10.15,-2 10.15,-4.4 7.6,-4.4 g
slab site paving-se H@paving 50-500 -3.05-G -3.05 -7.6,-13.7 7.6,-13.7 7.6,-4.4 10.15,-4.4 10.15,-2 3.75,-2 3.75,-12.75 -7.6,-12.75 g
slab site paving-wn H@paving 50-500 -3.05-G -3.05 -7.6,-12.75 -6.75,-12.75 -6.75,-8.25 3.75,-8.25 3.75,-2 -7.6,-2 g
box site forecourt L@paving 50-500 -15 17 -G 0 4 6.5 g
box site forecourt-kerb H@concrete 50-500 -15 17 -.1 .39 6.5 6.6/6.6/6.65/6.75
box site pool-box D@concrete 50-500 -6.75 3.75 -4.85 -4.6 -12.75 -8.25
box pool-water water O@water 50-500 -6.5 3.5 -4.6 -3.2/-3.2/-3.2/-3.15 -12.5 -8.5 g
box pool-water pool-light C@water 50 -6 3 -3.24 -3.2 -10.5 -10.5+E g
box site pool-step L@concrete 50 3.1 3.5 -4.6 -3.18 -10 -8.5
box site pool-step-2 H@concrete 50 2.7 3.1 -4.6 -3.18 -10 -8.5
slab site veranda-step H@larch 50 -3.05 -2.9 -6.53,-8.16 6.59,-4.65 6.59,-4.33 -6.53,-7.84
ribp site coping-1 L@pavers 50-200 -3.2 -3 .25 -6.625,-8.25 -6.625,-12.625 3.75,-12.625 g
ribp site coping-2 L@pavers 50-200 -3.2 -3 .25 3.625,-12.75 3.625,-8.375 -6.75,-8.375 g
box site retaining H@concrete 50-500 -10.2 -7 -3.15 0 -2 4
box site kitchen-guard-s O@glass 50-100 -10.1 -7 0 1.05 -1.9 -1.9+t+t
box site kitchen-guard-w O@glass 50-100 -10.1 -10.1+t+t 0 1.05 -1.9 4
bar site garden-stair L@concrete 50 8.8 10 -3.05,-2 {" ".join(f"{-3.05+.3*(k+(j>0)):.3f},{-2+.6*(k+(j>1)):.3f}" for k in range(10) for j in (1,2))} -.45,4 -3.35,-2
bar site garden-stair L@concrete 100 8.8 10 -3.05,-2 {" ".join(f"{-3.05+.6*(k+1):.3f},{-2+1.2*(k+j):.3f}" for k in range(5) for j in (0,1))} -.45,4 -3.35,-2
bar site stair-string-w H@concrete 50 8.65 8.8 -2.92,-2 .1,4 -.4,4 -3.35,-2
bar site garden-stair H@concrete 200-500 8.65 10.15 -3.05,-2 0,4 .15,4 -2.9,-2
ribf site stair-guard D@steel 50-100 10.03 10.12 .09 -2,-1.95 .75,3.65
box site stair-post-1 D@steel 50-100 10.03 10.12 -2.95 -1.95 -2 -1.91 r=body
box site stair-post-2 D@steel 50-100 10.03 10.12 -.3 .72 3.56 3.65 r=body
slab site veranda L@larch 50-500 -3.05 -2.75 -7,-8 7,-4.25 7,-2 -7,-2
slab site veranda-light C@larch 50 -2.95 -2.95+E -6.9,-8.06 6.9,-4.36 6.9,-4.28 -6.9,-7.98
box site veranda-seam D@larch 50 -6.9 6.9 -2.75 -2.74 -4 -3.96 n=3,z,.8 r=body
box site heat-pump D@steel-grey 50-100 11 12.2 0 1.1 5.9 6.4 p .1
box house entrance-column L@concrete 50-200 6.65/6.65/6.6 6.95/6.95/7 0 2.85 6.02/6.02/5.97 6.32/6.32/6.37
box house cellar O@skin 50-500 -7 7 -3.15 -.25 -2 4
box house frame-cellar D@frame 50-100 -6.22 -1.78 -2.75 -.33 -2.02 -2 e 0 0 .15 .15
box house cellar-glass-w V@triple-glazing 50-500 -6.1 -4.7 -2.75 -.45 -2-P -2 e .12
box slider cellar-slide C@triple-glazing 50-500 -4.7 -3.3 -2.75 -.45 -2-P-P -2-P e .12
box house cellar-glass-e V@triple-glazing 50-500 -3.3 -1.9 -2.75 -.45 -2-P -2 e .12
box house cellar-wc C@triple-glazing 50 -.7 0 -1.55 -.45 -2-P -2 e .08
box house cellar-door D@frame 50-200 1.65 2.65 -2.75 -.45 -2-P -2 e .12
box house cellar-window V@triple-glazing 50-200 4.5 6.1 -1.85 -.45 -2-P -2 e .12
box house heart-cellar G@concrete 50-500 -6.2 6.2 -2.9/-3.15/-3.15/-3.15 -.35/-.25/-.25/-.25 -1.1 3.4 v=
box house heart-ground G@concrete 50-500 -6.1 6.1 .1/.1/-.25/-.25 2.7/2.7/2.85/2.85 -4.1 3.1 v=
slab house heart-middle G@concrete 50-500 3.3 5.75/5.75/5.75/5.95 {quad('m',.9,15,1,5.04)} v=
slab house heart-top G@concrete 50-500 6.3 8.9/8.9/9.4/9.4 {quad('t',.9,15.7,1,5.01)} v=
box house ground-core D@concrete 50-100 -6.94 6.94 -.25 2.85 -4.94 3.94
box house ground O@skin 200-500 -7 7 -.25 2.85 -5 4
box house wall-g-s O@skin 50-100 -6.8 6.8 -.25 2.85 -5 -4.94
box house wall-g-n O@skin 50-100 -6.8 6.8 -.25 2.85 3.94 4
box house wall-g-e O@skin 50-100 6.94 7 -.25 2.85 -4.8 3.8
box house wall-g-w O@skin 50-100 -7 -6.94 -.25 2.85 -4.8 3.8
box house rim-g-s O@skin 50-500 -7 7 2.85 3.4 -5 -4.8/-4.8/-4.8/-4.7
box house rim-g-e O@skin 50-500 6.8/6.8/6.8/6.7 7 2.85 3.4 -4.8/-4.8/-4.8/-4.7 .14
box house rim-g-n O@skin 50-500 -7 -2.05 2.85 3.4 3.8/3.8/3.8/3.7 4
box house rim-g-w O@skin 50-200 -7 -6.8/-6.8/-6.8/-6.7 2.85 3.4 -4.8 3.8
slab house terrace-g-s L@pavers 50-500 2.85 3.25 -6.8,-4.8 6.8,-4.8 6.8,.12 -4.0852,-2.7972
slab house terrace-g-w L@pavers 50-500 2.85 3.25 -6.8,-4.8 -4.0852,-2.7972 -5.6485,3.037 -2.8,3.8 -6.8,3.8
box house frame-dining D@frame 50-100 -6.62 -1.23 .05 2.77 -5.02 -5 e .15
box house frame-living D@frame 50-100 -1.07 6.62 .05 2.77 -5.02 -5 e .15
box house glass-dining V@triple-glazing 50 -6.5 -4.8 .15 2.65 -5-P -5 e .1 n=3,x,1.725
box house glass-living V@triple-glazing 50 -.95 .88 .15 2.65 -5-P -5 e .1 n=4,x,1.873
box house glass-dining V@triple-glazing 100-500 -6.5 -1.35 .15 2.65 -5-P -5 e .12
box house glass-living V@triple-glazing 100-500 -.95 6.5 .15 2.65 -5-P -5 e .12
box house win-g-kitchen V@triple-glazing 50-200 -5.7 -3.3 1.2 2.35 4 4+P e .12
box house win-g-wc C@triple-glazing 50-100 5.8 6.4 1.35 2.35 4 4+P e .1
box house door D@frame 50-200 3.4 4.5 .15 2.35 4 4+P e .12
box house door-light G@frame 50 3.4 4.5 2.45 2.45+E 4 4+P
box house door-kitchen C@triple-glazing 50-200 -7-P -7 .15 2.35 .7 1.6 f .1
box house win-g-w C@triple-glazing 50-200 -7-P -7 .95/.95/.85/.75 1.55/1.55/1.65/1.75 -4/-4/-4.1/-4.2 -3.4/-3.4/-3.3/-3.2 f .08/.08/.1/.2
box house win-g-e C@triple-glazing 50-500 7 7+P .95/.95/.85/.75 1.55/1.55/1.65/1.75 -4/-4/-4.1/-4.2 -3.4/-3.4/-3.3/-3.2 f .08/.08/.1/.2
box house frame-g-w D@frame 50 -7.02 -7 .87 1.63 -4.08 -3.32 f .1
box house frame-g-e D@frame 50 7 7.02 .87 1.63 -4.08 -3.32 f .1
box house glow-g C@skin 50-100 -6.5 6.5 -.25-E -.25 -4.7 -2.3
box house rail-g-s V@glass 50-500 -4.14/-4.14/-4.14/-6.8 5.6/5.6/5.6/6.6 3.4 4.32 -4.81-t -4.81+t
ribp house rail-g-se V@glass 50-200 3.4 4.32 t+t 5.6,-4.81 6.46,-4.46 6.81,-3.6
box house rail-g-sw V@glass 50-200 -6.81 -4.14 3.4 4.32 -4.81-t -4.81+t
box house rail-g-e V@glass 50-500 6.81-t 6.81+t 3.4 4.32 -3.6/-3.6/-3.6/-4.6 .05
box house rail-g-w V@glass 50-200 -6.81-t -6.81+t 3.4 4.32 -4.8 3.81
box house rail-g-n V@glass 50-100 -6.81 -2.76 3.4 4.32 3.81-t 3.81+t
pipe house pipe M@violet-steel 50-500 .085/.09/.11/.16 2 {pipe}
slab house middle D@concrete 50-500 2.91/2.91/2.85/2.85 5.95 {quad('m',.06,15.55,.2,5.84)}
slab house wall-m-s O@skin 50-500 2.91/2.91/2.85/2.85 5.95 {quad('m',0,17.1,0,.2)}
slab house wall-m-n O@skin 50-500 2.91/2.91/2.85/2.85 5.95 {quad('m',0,17.1,5.84,6.04)}
slab house wall-m-w O@skin 50-500 2.91/2.91/2.85/2.85 5.95 {quad('m',0,.06,.2,5.84)}
slab house soffit-m O@skin 50-100 2.85 2.91 {quad('m',9.6,17.1,0,6.04)}
slab house frame-m-w D@frame 50-100 3.25 5.87 {quad('m',0,0,.71,3.75,-.65,0,along=True)}
slab house glass-m-w V@triple-glazing 100-500 3.3 5.75 {quad('m',0,0,.83,3.63,-1,0,along=True)}
slab house glass-m-w-1 V@triple-glazing 50 3.3 5.75 {quad('m',0,0,.83,2.2,-1,0,along=True)}
slab house glass-m-w-2 C@triple-glazing 50 3.3 5.75 {quad('m',0,0,2.26,3.63,-1,0,along=True)}
slab house frame-m-door D@frame 50 3.4 5.65 {quad('m',7,8.2,0,0,-.65,0)}
slab house door-m V@triple-glazing 50-500 3.4 5.55 {quad('m',7.1,8.1,0,0,-1,0)}
{light('m-child','m','s',1.05,1.65,4.15,4.75,200)}
{light('m-shower','m','s',9.25,9.85,4.45,5.35,200)}
{light('m-child-2','m','s',13.8,14.4,4.35,4.75,200)}
{light('m-loggia','m','s',15.85,16.45,4.05,4.65,500)}
{light('mn-child','m','n',1.1,1.7,4.35,4.75,200)}
{light('mn-bath','m','n',9.2,9.8,4.45,5.35,200)}
{light('mn-child-2','m','n',13.9,14.5,4.15,4.75,200)}
{light('mn-loggia','m','n',15.85,16.45,4.05,4.65,500)}
slab house glow-m C@skin 50-200 2.85-E 2.85 {quad('m',12.6,16.7,.6,5.44)}
slab house loggia-floor O@skin 50-500 2.91/2.91/2.85/2.85 3.25 {quad('m',15.55,17.1,.2,5.84)}
slab house loggia-roof O@skin 50-500 5.75 5.95 {quad('m',15.55,17.1,.2,5.84)}
slab house loggia-glass-1 V@triple-glazing 50-500 3.25 5.75 {quad('m',15.55,15.55,.2,2.64,0,3,sym='t',along=True)}
slab house loggia-glass-2 C@triple-glazing 50-500 3.25 5.75 {quad('m',15.55,15.55,2.64,4.64,0,2,sym='t',along=True)}
slab house loggia-glass-3 V@triple-glazing 50-500 3.25 5.75 {quad('m',15.55,15.55,4.64,5.84,0,3,sym='t',along=True)}
slab house loggia-rail O@glass 50-500 3.25 4.3 {quad('m',16.85,16.85,.2,5.84,0,2,sym='t',along=True)}
slab house loggia-rail-light C@glass 50 4.3 4.3+E {quad('m',16.85,16.85,.2,5.84,0,2,sym='t',along=True)}
slab house terrace-m L@pavers 50-500 5.95 6.35 {at('m',5.8,.2)} {at('m',16.9,.2)} {at('m',16.9,5.84)} {at('m',12.85,5.84)} 8.622,3.0323
slab house roof-m H@roof-gravel 50-100 5.95 6.35 {at('m',3.6,5.84)} {at('m',.2,5.84)} {at('m',.2,4.93)}
slab house rim-m-s O@skin 50-500 5.95 6.5 {quad('m',5.25,17.1,0,.2)}
slab house rim-m-e O@skin 50-500 5.95 6.5 {quad('m',16.9,17.1,.2,5.84)}
slab house rim-m-n O@skin 50-500 5.95 6.5 {quad('m',12.85,17.1,5.84,6.04)}
slab house rim-m-nw O@skin 50-100 5.95 6.5 {quad('m',0,4.2,5.84,6.04)}
slab house rail-m-s V@glass 50-200 6.5 7.58 {quad('m',5.9,16.85,.2,.2,0,2,sym='t')}
slab house rail-m-e V@glass 50-200 6.5 7.58 {quad('m',16.85,16.85,.2,5.84,-2,0,sym='t',along=True)}
slab house rail-m-n V@glass 50-200 6.5 7.58 {quad('m',13.4,16.85,5.84,5.84,-2,0,sym='t')}
slab house top D@concrete 50-500 6.01/6.01/5.95/5.95 9.4 {quad('t',.2,16.4,.2,5.81)}
slab house soffit-t O@skin 50-100 5.95 6.01 {quad('t',0,16.6,0,6.01)}
slab house wall-t-s O@skin 50-500 6.01/6.01/5.95/5.95 9.75 {quad('t',0,16.6,0,.2)}
slab house wall-t-n O@skin 50-500 6.01/6.01/5.95/5.95 9.75 {quad('t',0,16.6,5.81,6.01)}
slab house wall-t-w O@skin 50-500 6.01/6.01/5.95/5.95 9.75 {quad('t',0,.2,.2,5.81)}
slab house wall-t-e O@skin 50-500 6.01/6.01/5.95/5.95 9.75 {quad('t',16.4,16.6,.2,5.81)}
slab house frame-t-w D@frame 50-100 6.25 8.97 {quad('t',0,0,.68,5.32,-.65,0,along=True)}
slab house frame-t-e D@frame 50-100 6.25 8.97 {quad('t',16.6,16.6,.68,5.32,0,.65,along=True)}
slab house glass-t-w V@triple-glazing 100-500 6.35 8.85 {quad('t',0,0,.8,5.2,-1,0,along=True)}
slab house glass-t-w-1 V@triple-glazing 50 6.35 8.85 {quad('t',0,0,.8,2.22,-1,0,along=True)}
slab house glass-t-w-2 V@triple-glazing 50 6.35 8.85 {quad('t',0,0,2.29,3.71,-1,0,along=True)}
slab house glass-t-w-3 V@triple-glazing 50 6.35 8.85 {quad('t',0,0,3.78,5.2,-1,0,along=True)}
slab house glass-t-e-1 C@triple-glazing 50-500 6.35 8.85 {quad('t',16.6,16.6,.8,2.27,0,1,along=True)}
slab house glass-t-e-2 V@triple-glazing 100-500 6.35 8.85 {quad('t',16.6,16.6,2.27,5.2,0,1,along=True)}
slab house glass-t-e-2 V@triple-glazing 50 6.35 8.85 {quad('t',16.6,16.6,2.3,3.72,0,1,along=True)}
slab house glass-t-e-3 V@triple-glazing 50 6.35 8.85 {quad('t',16.6,16.6,3.78,5.2,0,1,along=True)}
{light('t-master','t','s',1.65,2.25,7.15,7.75,500)}
{light('t-bath','t','s',5.1,5.7,7.55,8.15,200)}
{light('t-hall','t','s',10.6,12,7.25,8.65,500,'V')}
{light('tn-master','t','n',5.4,6.4,7.25,8.45,500,'V')}
{light('tn-guest','t','n',14.4,15,7.45,7.85,200)}
slab house glow-t C@skin 50-200 5.95-E 5.95 {quad('t',.5,3.8,.5,5.51)}
slab house roof-t H@roof-gravel 50-100 9.4 9.45 {quad('t',.4,16.2,.4,5.61)}
slab house roof-t H@roof-gravel 200-500 9.4 9.5/9.5/9.5/9.55 {quad('t',.2,16.4,.2,5.81)}
""")
h.why=('three boxes turned against each other need a wall pair, their parapets and end glazing each, one pane per chosen window, two terraces with their glass, and the terrace dug into the slope with pool, retaining wall and the sliding leaf on its own bone','drei gegeneinander gedrehte Boxen brauchen je ein Wandpaar, ihre Brüstungen und ihre Stirnverglasung, eine Scheibe je gewähltem Fenster, zwei Terrassen mit ihrem Glas und die in den Hang gegrabene Terrasse mit Pool, Stützmauer und dem Schiebeflügel am eigenen Knochen')
h.run(["Three smooth bright boxes stacked on the slope, each turned 15° against the one below: the ground box hovers over the veranda, the middle one reaches 5 m east as a bridge, the top one 4.1 m west; their ends are glass, their long walls carry few cyan lights, each set for its room; one magenta pipe rails the terrace between them and rises in one bend to the underside of the top box","Drei glatte helle Boxen am Hang gestapelt, jede um 15° gegen die untere gedreht: die Erdgeschossbox schwebt über der Veranda, die mittlere greift als Brücke 5 m nach Osten, die obere 4,1 m nach Westen; ihre Stirnen sind Glas, ihre Längswände tragen wenige cyanfarbene Lichter, jedes für seinen Raum gesetzt; ein magentafarbenes Rohr umfasst die Terrasse dazwischen und steigt in einem Bogen zur Unterseite der oberen Box","Plan with both turns, levels, the overhangs and every opening of the house at its true place; the skin stays smooth, the pipe one line with two equal bends of 1.2 m","Grundriss mit beiden Drehungen, Höhen, die Überstände und jede Öffnung des Hauses am wahren Ort; die Haut bleibt glatt, das Rohr eine Linie mit zwei gleichen Bögen von 1,2 m"],
[["Smooth skin walls before a dark core, parapets round the terraces, panes set back in dark frames, ground glazing in seven panes, the garden stair with ten steps","Glatte Hautwände vor dunklem Kern, Brüstungen um die Terrassen, zurückgesetzte Scheiben in dunklen Rahmen, Erdgeschossverglasung in sieben Scheiben, die Gartentreppe mit zehn Stufen","Rooms, stairs, wall layers, foundations, veranda bearers","Räume, Treppen, Wandschichten, Fundamente, Verandabalken"],
["Two panes for the ground glazing, frames only at the large openings, the garden stair with five steps","Zwei Scheiben für die Erdgeschossverglasung, Rahmen nur an den großen Öffnungen, die Gartentreppe mit fünf Stufen","Frames of the small windows, veranda seams and light, stair string, rail light, door light","Rahmen der kleinen Fenster, Fugen und Licht der Veranda, Treppenwange, Geländerlicht, Türlicht"],
["One block per box with wall plates, small windows enlarged at their place, the garden stair as a ramp","Ein Block je Box mit Wandplatten, kleine Fenster an ihrem Ort vergrößert, die Gartentreppe als Rampe","Frames, rail of the garden stair, heat pump, light under the ground box","Rahmen, Geländer der Gartentreppe, Wärmepumpe, Licht unter der Erdgeschossbox"],
["Massing boxes with their glass ends, one or two enlarged lights per long wall, the pipe as one thick line","Baumassen mit ihren gläsernen Stirnen, ein oder zwei vergrößerte Lichter je Längswand, das Rohr als eine dicke Linie","Under-glow, doors, bath windows, glass guard of the upper terrace, west guard","Unterlicht, Türen, Badfenster, Glasgeländer der oberen Terrasse, Westgeländer"]])
