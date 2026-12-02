"""🪑 Faded velvet wing chair with a matching footstool and two curved side wings."""
from ra33_joinery import pages,pool,board
INK={"cloth":("velour-cotton","ultramarine-pale",.86),"pool":("velour-cotton","ultramarine",.74),"faded":("velour-faded","burnt-sienna-pale",.80),"wood":("beech-stained","burnt-sienna",.76),"felt":("moving-blanket","ultramarine-pale",.64),"button":("brass-aged","yellow-ochre-pale",.87)}
def paint(p,tufts,welt,toes):
    board(p,"removal-felt","blanket","felt",1,-.050,1.45,0,.012,-.5,.5)
    for name,x in [("leg-front",.739),("leg-rear",.096)]:
        for j,z in enumerate([-.33,.33]):
            p.cloud(name+str(j),name,"wood",2,(x-.008,.012,z,.019,.019,4),(x+.006,.16,z,.024,.024,5))
            if toes:p.dab(name+"-toe"+str(j),name,"button",2.4,(x-.007,.028,z),(.020,.016,.020))
    board(p,"seat-box","frame","wood",2,.11,.808,.161,.312,-.265,.265)
    p.cloud("high-back","back","cloth",3,(.171,.164,0,.064,.295,6),(.150,.610,0,.104,.304,6),(.079,1.073,0,.074,.30,6),(.066,1.112,0,.047,.259,5))
    for side,z in [("near",-.325),("far",.325)]:
        board(p,side+"-side","frame","cloth",3.3,.069,.805,.164,.562,z-.061,z+.061)
        p.cloud(side+"-arm","frame","faded",3.5,(.451,.544,z,.376,.052,6),(.453,.586,z,.394,.066,6),(.455,.631,z,.365,.050,6))
        p.cloud(side+"-wing","back","pool" if z<0 else "cloth",3.4,(.176,.566,z,.055,.032,5),(.218,.791,z,.134,.042,6),(.211,.872,z,.172,.042,5),(.164,.990,z,.124,.038,5),(.078,1.089,z,.051,.030,4))
    p.cloud("worn-seat","seat","faded",4,(.515,.306,0,.270,.238,5),(.515,.359,0,.295,.265,6),(.516,.424,0,.294,.259,6),(.512,.456,0,.245,.224,5))
    for j,z in enumerate(tufts):p.dab("tuft"+str(j),"back","pool",4.4,(.161,.835,z),(.012,.017,.016))
    if welt:p.branch("seat-welt","seat","pool",4.2,(.799,.408,-.223,.005),(.807,.410,0,.006),(.798,.408,.223,.005))
    for j,(x,z) in enumerate([(.94,-.21),(.94,.21),(1.26,-.21),(1.26,.21)]):board(p,"stool-leg"+str(j),"stool","wood",2,x-.02,x+.02,.012,.175,z-.02,z+.02)
    board(p,"footstool-frame","stool","wood",2.7,.90,1.30,.172,.282,-.25,.25)
    p.cloud("footstool-pad","stool","faded",3,(1.10,.28,0,.18,.23,5),(1.10,.33,0,.202,.253,6),(1.10,.385,0,.178,.225,5))
    pool(p,{"seat-welt",*["tuft"+str(j) for j in range(len(tufts))]})
pages("used-wingback-armchair","ground",INK,[["Faded blue velvet wing chair and rose-coloured footstool.","Verblasster blauer Ohrensessel und rosafarbener Fußhocker."],["Arm rolls sit below broad swept wings and a tall padded back.","Armrollen liegen unter breiten geschwungenen Ohren und einer hohen Polsterlehne."]],[0.7,0,0.69,0.43,0],[
    (lambda p:paint(p,[-.18,0,.18],True,True),0.025,["Three tufts, a piped seat and brass toe caps.","Drei Heftungen, Sitzkeder und Messingkappen."],["Individual velvet hairs disappear.","Einzelne Samthaare entfallen."]),
    (lambda p:paint(p,[-.13,.13],True,False),0.048,["Two tufts sit above the seat welt.","Zwei Heftungen über dem Sitzkeder."],["Toe caps disappear.","Fußkappen entfallen."]),
    (lambda p:paint(p,[0],False,False),0.09,["A single tuft marks the high back.","Eine Heftung zeichnet die hohe Lehne."],["The seat welt dissolves.","Der Sitzkeder entfällt."]),
    (lambda p:paint(p,[],False,False),0.165,["Blue wings and a warm seat read as three masses.","Blaue Ohren und warmer Sitz bilden drei Massen."],["Small tuft marks disappear.","Kleine Heftmarken entfallen."]),
])
