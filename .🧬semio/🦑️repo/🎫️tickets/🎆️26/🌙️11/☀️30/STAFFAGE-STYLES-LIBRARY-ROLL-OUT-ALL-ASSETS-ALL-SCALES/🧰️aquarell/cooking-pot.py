"""🍲 A hollow stainless saucepan with two open loop handles and an agitated water surface."""
from ra41_spun import pages,pool,spin
INK={"metal":("stainless","ultramarine-pale",.85),"shade":("stainless","ultramarine",.74),"water":("water","ultramarine-pale",.68),"foam":("water","paper",.96)}
def paint(p,lip,wire,foam,band):
    spin(p,"drawn-shell","pot","metal",(3.4,3.4,2),[(0,0),(0,.072),(.005,.079),(.015,.081),(.097,.081),(.097,.077),(.014,.077),(.008,.073),(.007,0)])
    spin(p,"rim-pool","pot","shade",3.9,[(.094,.078),(.095,lip-.001),(.099,lip),(.100,lip-.001),(.100,.079),(.097,.077)])
    spin(p,"fill","water","water",2.5,[(.010,0),(.010,.073),(.058,.075),(.058,0)])
    p.dab("surface","surface","water",(2.7,2.7,3.5),(0,.060,0),(.075,.002,.075))
    for j,(x,z) in enumerate(foam):p.dab("bubble"+str(j),"bubbles","foam",(2.9,2.9,3.7),(x,.063,z),(.009,.005,.009))
    for side,i in [("near",-1),("far",1)]:
        p.branch("handle-"+side,"handles","shade",3.8,*[(i*x,y,z,wire) for x,y,z in [(.080,.080,-.021),(.108,.085,-.024),(.121,.086,-.015),(.121,.086,.013),(.109,.085,.023),(.080,.080,.020)]])
    if band:spin(p,"wet-base","pot","shade",3.6,[(.005,.077),(.007,.080),(.013,.081),(.014,.080),(.008,.078)])
    pool(p,{"wet-base",*["bubble"+str(j) for j in range(len(foam))]})
pages("🪑️objects/cooking-pot","pot",INK,[["Pale stainless pot with loop ears and boiling water.","Heller Stahltopf mit Henkelösen und kochendem Wasser."],["A rolled rim separates the hollow shell from the pale water surface.","Ein gerollter Rand trennt den Hohlkörper vom hellen Wasserspiegel."]],[0,0,0.109,0.063,0],[
    (lambda p:paint(p,.086,.0035,[(-.031,.020),(.018,-.028),(.042,.015)],True),0.012,["Three bare-paper bubbles within the dark rim.","Drei papierhelle Blasen im dunklen Rand."],["Minute scratches disappear.","Kleinste Kratzer entfallen."]),
    (lambda p:paint(p,.085,.004,[(-.023,.018),(.021,-.021)],False),0.020,["Two bubbles on the open wash.","Zwei Blasen auf der offenen Lasur."],["The base glint disappears.","Der Bodenreflex entfällt."]),
    (lambda p:paint(p,.083,.004,[(.012,.013)],False),0.026,["One white bubble and cool rim.","Eine weiße Blase und kühler Rand."],["Small bubble groups merge.","Kleine Blasengruppen gehen auf."]),
    (lambda p:paint(p,.081,.004,[],False),0.030,["Pale hollow bowl and two loop ears.","Helle Hohlschale und zwei Henkelösen."],["Individual bubbles disappear.","Einzelne Blasen entfallen."]),
])
