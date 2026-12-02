"""⛲ Water bubbles over an asymmetric granite boulder inside a ring of setts."""
from math import cos,sin,pi
from ra41_spun import pages,pool,spin,panel
INK={"grey":("granite-boulder","ultramarine-pale",.84),"stone":("granite-setts","yellow-ochre-pale",.79),"deep":("granite-setts","burnt-sienna-pale",.74),"concrete":("concrete","ultramarine-pale",.68),"bed":("gravel","yellow-ochre-pale",.71),"pump":("steel-galv","ultramarine",.74),"hose":("pe-hose","sepia",.73),"water":("water","ultramarine-pale",.82),"crust":("limescale","paper",.93)}
def paint(p,n,gravel,height):
    spin(p,"service-shaft","shaft","concrete",1,[(-.98,.59),(-.98,.72),(-.20,.72),(-.20,.59)])
    spin(p,"well-water","shaft","water",1.3,[(-.86,0),(-.86,.59),(-.5,.59),(-.5,0)])
    p.cloud("service-cover","slab","concrete",2,(0,-.20,0,.72,.72),(0,-.05,0,.72,.72))
    p.cloud("gravel-bed","basin","bed",2.4,(0,-.051,0,.72,.72),(0,-.020,0,.72,.72))
    for j in range(n):
        a,b=2*pi*j/n,2*pi*(j+1)/n
        outline=[(r*cos(t),r*sin(t)) for r,seq in [(.999,(a+.005,(a+b)/2,b-.005)),(.716,(b-.005,(a+b)/2,a+.005))] for t in seq]
        panel(p,"granite-sett"+str(j),"basin","deep" if j%4==0 else "stone",3,outline,-.098,.018)
    p.cloud("granite-boulder","stone","grey",3.4,(-.25,-.050,0,.315,.255,3),(-.249,.055,.009,.410,.322,3.8),(-.224,.216,.017,.427,.356,3.2),(-.205,.416,.013,.375,.327,3.4),(-.186,.602,.010,.292,.257,3.5),(-.18,.698,.008,.221,.199,4),(-.174,.743,.006,.136,.112,3))
    p.dab("white-waterline","stone","crust",3.8,(-.175,.741,.006),(.108,.010,.092))
    p.dab("bubbler","bubble","water",4.2,(-.174,.750+height/2,.006),(.041,height/2,.04))
    p.dab("pump-case","pump","pump",2,(.404,-.771,0),(.108,.095,.102))
    p.branch("delivery-hose","stone","hose",2.4,(.407,-.730,0,.019),(.448,-.554,0,.02),(.274,-.32,0,.022),(-.220,-.21,0,.021),(-.175,.744,0,.012))
    p.cloud("access-lid","lid","pump",3.2,(.40,-.030,0,.19,.19),(.40,-.012,0,.19,.19))
    for j,(x,z) in enumerate(gravel):p.dab("pebble"+str(j),"basin","deep",3.2,(x,-.015,z),(.031,.016,.027))
    pool(p,{"white-waterline"})
pages("🪑️objects/used-bubbler-stone-fountain","shaft",INK,[["Water bubbles over an irregular pale granite boulder.","Wasser sprudelt über einen unregelmäßigen hellen Granitstein."],["A ring of setts surrounds the boulder and a smaller service cover.","Ein Pflasterring umgibt den Stein und einen kleineren Wartungsdeckel."]],[0,0,0.91,0.84,0],[
    (lambda p:paint(p,24,[(.24,.49),(.13,-.51),(-.48,.41),(-.54,-.38),(.34,-.42)],.056),0.025,["Twenty-four setts and five gravel marks.","Vierundzwanzig Pflastersteine und fünf Kiesmarken."],["Fine mineral specks disappear.","Feine Mineralpunkte entfallen."]),
    (lambda p:paint(p,16,[(.24,.49),(.13,-.51),(-.48,.41)],.059),0.048,["Sixteen setts and three pebbles.","Sechzehn Pflastersteine und drei Kiesel."],["Fine ripples merge.","Feine Wellen gehen auf."]),
    (lambda p:paint(p,12,[(.24,.49),(-.48,.41)],.066),0.09,["Twelve broad setts and two pebble marks.","Zwölf breite Pflastersteine und zwei Kieselmarken."],["Minor waterline marks disappear.","Kleine Wasserstandsmarken entfallen."]),
    (lambda p:paint(p,8,[],.075),0.165,["Eight washes surround a single pale boulder.","Acht Lasuren umgeben einen hellen Felsblock."],["Individual pebbles dissolve.","Einzelne Kiesel entfallen."]),
])
