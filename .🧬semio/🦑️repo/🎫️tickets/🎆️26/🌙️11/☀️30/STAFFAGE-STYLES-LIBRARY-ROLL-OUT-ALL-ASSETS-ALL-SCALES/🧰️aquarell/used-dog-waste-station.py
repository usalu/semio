"""🐕 Green public bag dispenser and hooded litter bin below a dog sign."""
from ra33_joinery import pages,pool,board
INK={"concrete":("concrete-weathered","ultramarine-pale",.66),"post":("steel-galvanised","ultramarine-pale",.83),"bin":("steel-powder-green","sap-green-pale",.87),"lid":("steel-powder-green","sap-green",.83),"icon":("aluminium-sign","sepia",.82),"sign":("aluminium-sign","yellow-ochre-pale",.87),"tab":("bag-film-roll","paper",.95),"bag":("filled-bag","sepia",.72)}
def paint(p,legs,streak,slot):
    board(p,"buried-block","footing","concrete",1,-.15,.15,-.6,.02,-.15,.15)
    board(p,"square-standard","post","post",2,-.03,.03,-.50,1.94,-.03,.03)
    board(p,"signboard","sign","sign",3,.030,.039,1.66,1.91,-.15,.15)
    p.dab("dog","sign","icon",3.1,(.041,1.78,-.014),(.002,.021,.051))
    p.dab("muzzle","sign","icon",3.1,(.041,1.804,.043),(.002,.022,.035))
    for j,z in enumerate(legs):p.branch("paw"+str(j),"sign","icon",3.2,(.042,1.77,z,.006),(.042,1.73,z+.009,.005))
    board(p,"bag-box","dispenser","bin",3,.034,.166,1.05,1.35,-.118,.118)
    board(p,"box-cap","dispenser-lid","lid",3.3,.033,.171,1.349,1.362,-.124,.124)
    p.dab("roll","bag-roll","tab",3,(.103,1.223,0),(.044,.045,.089))
    if slot:board(p,"finger-slot","dispenser","icon",3.4,.165,.167,1.068,1.083,-.078,.078)
    board(p,"bag-tab","bag-tab","tab",3.5,.143,.160,1.020,1.069,-.042,.042)
    p.cloud("waste-bin","bin","bin",3,(.150,.4,0,.105,.142,7),(.152,.437,0,.113,.154,8),(.152,.86,0,.113,.154,8))
    p.cloud("sloped-hood","bin-hood","lid",3.2,(.155,.858,0,.122,.158,11),(.146,.883,0,.113,.156,9),(.093,.954,0,.060,.155,9))
    board(p,"swing-flap","throw-flap","post",3.4,.261,.268,.776,.851,-.124,.124)
    p.dab("ground-bag","left-bag","bag",2.4,(.095,.055,.032),(.061,.036,.047))
    for j,z in enumerate(streak):p.branch("drip"+str(j),"bin","lid",3.3,(.262,.73,z,.003),(.263,.62,z+.008,.002))
    pool(p,{"drip"+str(j) for j in range(len(streak))})

pages("🪑️objects/used-dog-waste-station","footing",INK,[["A dog pictogram crowns a green bag box and hooded bin.","Ein Hundepiktogramm krönt Beutelspender und grünen Abfallkorb."],["The sign stands almost two metres above the concrete base.","Das Schild steht fast zwei Meter über dem Betonsockel."]],[0.045,0,0.17,0.13,0],[
    (lambda p:paint(p,[-.045,-.027,.007,.026],[-.078,-.01,.04],True),0.025,["Pictogram paws and rain drips","Piktogrammpfoten und Regenspuren"],["Bag branding","Beutelaufdruck"]),
    (lambda p:paint(p,[-.04,.02],[-.022,.052],True),0.048,["Two paws, two drips","Zwei Pfoten und zwei Spuren"],["Hinge screws","Scharnierschrauben"]),
    (lambda p:paint(p,[-.035,.021],[],True),0.09,["Sign, dispenser slot and hood","Schild, Spenderschlitz und Haube"],["Rain streaks","Regenspuren"]),
    (lambda p:paint(p,[],[],False),0.165,["Green box and hood","Grüner Kasten und Haube"],["Individual paws","Einzelne Pfoten"]),
])
