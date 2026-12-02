"""🍖 A pale blue enamel kettle grill with a sienna lid, charcoal bed and timber grips."""
from math import sqrt
from ra41_spun import pages,pool,spin
INK={"enamel":("enamel-steel","ultramarine-pale",.84),"lid":("enamel-steel","burnt-sienna-pale",.87),"pool":("enamel-steel","burnt-sienna",.77),"rail":("chrome-steel","ultramarine-pale",.86),"leg":("steel-black","sepia",.73),"wood":("wood-handle","yellow-ochre-pale",.86),"fuel":("charcoal","sepia",.83)}
def paint(p,bars,coals,vent):
    for name,x,z,tx,tz in [("front",.300,0,.195,0),("near",-.144,-.249,-.096,-.167),("far",-.144,.249,-.096,.167)]:
        p.branch(name+"-leg","bowl","leg",2,(x,.014 if x>0 else .058,z,.014),(tx,.54,tz,.013))
    for j,z in enumerate([-.283,.283]):p.dab("wheel"+str(j),"wheels","leg",2.5,(-.143,.076,z),(.076,.076,.023))
    spin(p,"ash-plate","bowl","rail",2.6,[(.385,0),(.386,.096),(.414,.155),(.418,.150),(.395,.096),(.395,0)])
    spin(p,"blue-kettle","bowl","enamel",3,[(.480,0),(.487,.064),(.531,.158),(.607,.234),(.681,.277),(.740,.290),(.742,.281),(.681,.269),(.604,.226),(.538,.154),(.497,.062),(.491,0)])
    p.dab("fuel-bed","charcoal","fuel",3.1,(0,.599,0),(.192,.024,.193))
    for j,(x,z) in enumerate(coals):p.dab("coal"+str(j),"charcoal","fuel",3.2,(x,.624,z),(.028,.017,.024))
    for j,z in enumerate(bars):
        dx=sqrt(.27**2-z*z)
        p.branch("grate-bar"+str(j),"grate","rail",3.4,(-dx,.703,z,.004),(dx,.703,z,.004))
    spin(p,"curved-lid","lid","lid",4,[(.741,.280),(.748,.289),(.810,.271),(.883,.220),(.941,.155),(.974,.076),(.984,.025),(.984,0),(.975,0),(.966,.073),(.930,.151),(.874,.213),(.804,.265),(.742,.274)])
    for j,z in enumerate([-.321,.321]):p.branch("timber-grip"+str(j),"bowl","wood",4.2,(-.063,.705,z,.014),(.063,.705,z,.014))
    p.branch("handle","lid","wood",4.5,(0,.977,-.065,.009),(0,1.020,-.065,.011),(0,1.020,.065,.012),(0,.977,.065,.009))
    if vent:p.dab("lid-vent","lid-vent","rail",4.3,(-.116,.954,0),(.048,.011,.043))
    p.dab("damper","ash-damper","wood",2.6,(.108,.451,0),(.019,.011,.013))
pages("🪑️objects/charcoal-grill","bowl",INK,[["Blue-grey kettle grill with warm enamel lid.","Blaugrauer Kugelgrill mit warmem Emailledeckel."],["A round charcoal bed and free grate lie under the hinged dome.","Ein rundes Kohlebett und ein freier Rost liegen unter der klappbaren Haube."]],[0,0,0.27,0.25,0],[
    (lambda p:paint(p,[-.205,-.135,-.067,0,.067,.135,.205],[(-.09,-.04),(.07,.08),(.03,-.12)],True),0.025,["Seven grate bars and three separate coals.","Sieben Roststäbe und drei einzelne Kohlen."],["Small enamel chips disappear.","Kleine Emailleschäden entfallen."]),
    (lambda p:paint(p,[-.18,-.087,0,.087,.18],[(-.06,.02),(.07,-.03)],True),0.048,["Five bars cross the bowl.","Fünf Stäbe queren die Schale."],["Small fuel fragments merge.","Kleine Kohlestücke gehen auf."]),
    (lambda p:paint(p,[-.14,0,.14],[(.02,.03)],False),0.09,["Three bars above one fuel dab.","Drei Stäbe über einem Kohletupfer."],["The vent dial disappears.","Die Lüftungsscheibe entfällt."]),
    (lambda p:paint(p,[-.10,.10],[],False),0.165,["Two broad bars frame the open kettle.","Zwei breite Stäbe fassen die offene Kugel."],["Individual coals disappear.","Einzelne Kohlen entfallen."]),
])
