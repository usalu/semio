"""🖋️ A round enamel kettle balances on three splayed legs beneath its hinged dome."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['enamel-steel', 'steel-black', 'alu-cast', 'wood-handle', 'chrome-steel', 'charcoal']
NOTES=text(*["A round enamel kettle balances on three splayed legs beneath its hinged dome.","Ein runder Emaillekessel steht auf drei gespreizten Beinen unter seiner Klapphaube."])
DECISIONS=bilingual_decisions([["Coal pieces, grate bars and vent handle.","Kohlestücke, Roststäbe und Lüftungsgriff."],["Grate, vent and wooden lid grip.","Rost, Lüftung und Holzgriff."],["Round shell, wheels and exposed grate.","Runde Schale, Räder und Rost."],["Two enamel halves over the tripod.","Zwei Emaillehälften über dem Dreibein."]],["A round enamel kettle balances on three splayed legs beneath its hinged dome.","Ein runder Emaillekessel steht auf drei gespreizten Beinen unter seiner Klapphaube."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bowl bowl K y/2 0 0,477,0,58,58 0,496,0,122,122 0,552,0,211,211 0,614,0,252,252
all lid lid W y/2 0 0,740,0,287,287 0,785,0,281,281 0,852,0,254,254 0,921,0,178,178 0,958,0,74,74
all damper ash-damper W y/2 2 0,456,0,68,68 0,482,0,83,83
all handle lid K z/4 3 0,1017,-83,18,15 0,1017,83,18,15
all bracket-0 lid W y/12 2 0,950,-67,12,9 0,1012,-67,12,9
all bracket-1 lid W y/12 2 0,950,67,12,9 0,1012,67,12,9
all leg-0 bowl W y/2 2 302,0,0,12,13 135.9,558,0,13,13
all leg-1 bowl W y/2 2 -143,75,-243,12,13 -64.35,558,-133.65,13,13
all leg-2 bowl W y/2 2 -143,75,243,12,13 -64.35,558,133.65,13,13
all wheel-0 wheels K z/2 1 -143,76,-335,76,76 -143,76,-311,76,76
all axle-0 bowl K y/12 1 -143,68,-266.475,8,56.525 -143,84,-266.475,8,56.525
all wheel-1 wheels K z/2 1 -143,76,311,76,76 -143,76,335,76,76
all axle-1 bowl K y/12 1 -143,68,266.475,8,56.525 -143,84,266.475,8,56.525
all coal charcoal K y/2 5 0,563,0,149,149 0,599,0,188,188
50 grate-0 grate W x/2 4 -118.377,700,-246,4,4 118.377,700,-246,4,4
50 grate-1 grate W x/2 4 -189.206,700,-196.8,4,4 189.206,700,-196.8,4,4
50 grate-2 grate W x/2 4 -229.659,700,-147.6,4,4 229.659,700,-147.6,4,4
50 grate-3 grate W x/2 4 -254.65,700,-98.4,4,4 254.65,700,-98.4,4,4
50 grate-4 grate W x/2 4 -268.53,700,-49.2,4,4 268.53,700,-49.2,4,4
50 grate-5 grate W x/2 4 -273,700,0,4,4 273,700,0,4,4
50 grate-6 grate W x/2 4 -268.53,700,49.2,4,4 268.53,700,49.2,4,4
50 grate-7 grate W x/2 4 -254.65,700,98.4,4,4 254.65,700,98.4,4,4
50 grate-8 grate W x/2 4 -229.659,700,147.6,4,4 229.659,700,147.6,4,4
50 grate-9 grate W x/2 4 -189.206,700,196.8,4,4 189.206,700,196.8,4,4
50 grate-10 grate W x/2 4 -118.377,700,246,4,4 118.377,700,246,4,4
100 grate-0 grate W x/2 4 -118.377,700,-246,4,4 118.377,700,-246,4,4
100 grate-1 grate W x/2 4 -218.25,700,-164,4,4 218.25,700,-164,4,4
100 grate-2 grate W x/2 4 -260.394,700,-82,4,4 260.394,700,-82,4,4
100 grate-3 grate W x/2 4 -273,700,0,4,4 273,700,0,4,4
100 grate-4 grate W x/2 4 -260.394,700,82,4,4 260.394,700,82,4,4
100 grate-5 grate W x/2 4 -218.25,700,164,4,4 218.25,700,164,4,4
100 grate-6 grate W x/2 4 -118.377,700,246,4,4 118.377,700,246,4,4
200 grate-0 grate W x/2 4 -118.377,700,-246,4,4 118.377,700,-246,4,4
200 grate-1 grate W x/2 4 -243.721,700,-123,4,4 243.721,700,-123,4,4
200 grate-2 grate W x/2 4 -273,700,0,4,4 273,700,0,4,4
200 grate-3 grate W x/2 4 -243.721,700,123,4,4 243.721,700,123,4,4
200 grate-4 grate W x/2 4 -118.377,700,246,4,4 118.377,700,246,4,4
500 grate-0 grate W x/2 4 -118.377,700,-246,4,4 118.377,700,-246,4,4
500 grate-1 grate W x/2 4 -273,700,0,4,4 273,700,0,4,4
500 grate-2 grate W x/2 4 -118.377,700,246,4,4 118.377,700,246,4,4
50/100/200 vent lid-vent K y/2 2 -103,930,0,31,34 -103,951,0,28,31
all hinge lid K y/12 1 -278.5,722,0,12.5,40 -278.5,752,0,12.5,40
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    count={"50":20,"100":16,"200":12,"500":8}[s]
    for j in range(count):
        a,b=[2*math.pi*i/count for i in (j,j+1)]
        for label,y0,y1,r0,r1 in (("skirt",.612,.691,.252,.279),("rim",.690,.739,.279,.285)):
            zz=[r1*math.sin(t) for t in (a,b)];xx=[r1*math.cos(t) for t in (a,b)]
            axis="x" if abs(xx[1]-xx[0])>abs(zz[1]-zz[0]) else "z";mid=(r0+r1)*.5
            width=.003+(r1-r0)*.62
            ring=[(mid*math.cos(t),(y0+y1)/2,mid*math.sin(t), (y1-y0)/2 if axis=="x" else width,width if axis=="x" else (y1-y0)/2) for t in (a,b)]
            k.loft(f"{label}-{j}","bowl","black",axis,sorted(ring,key=lambda pt:pt[0 if axis=="x" else 2]),e=9,z=(max(zz)+.005,max(xx)+.005,y1),material=M[0])
def draw(a,s):
    figure(Kit("charcoal-grill",a,None),s)
def model(m,s):
    figure(Kit("charcoal-grill",None,m),s)
