"""🪑 Public park armchair with a sage sheet seat and rust pooling on steel elbows."""
from ra33_joinery import pages,pool
INK={"frame":("painted-steel","sap-green-pale",.86),"seat":("perforated-sheet","sap-green-pale",.90),"shade":("painted-steel","ultramarine",.72),"rust":("rusted-steel","burnt-sienna",.80),"light":("bare-steel","paper",.92)}
def paint(p,r,slots,rub):
    for side,sign in [("near",-1),("far",1)]:
        z=.275*sign
        for b,points in [("leg-rear",[(.012,.003),(.031,.10),(.041,.31),(.054,.547)]),("leg-front",[(.601,.003),(.585,.113),(.57,.306),(.546,.546)])]:
            p.branch(b+side,b,"shade" if sign<0 else "frame",2,*[(x,y,z+sign*(.014 if y<.05 else 0),r) for x,y in points])
        p.branch("arm-"+side,"armrest","frame",3,(.053,.545,z,r),(.077,.592,z,r),(.120,.600,z,r),(.488,.600,z,r),(.535,.584,z,r),(.548,.546,z,r))
        if rub:p.branch("rub-"+side,"armrest","rust",3.3,(.417,.599,z,r+.001),(.484,.600,z,r+.002),(.515,.593,z,r))
    for b,x,y in [("leg-front",.562,.371),("leg-rear",.043,.152)]:p.branch(b+"-tie",b,"shade",2.3,(x,y,-.278,r*.70),(x,y,.278,r*.70))
    for b,points in [("seat",[(.111,.368),(.326,.382),(.559,.399)]),("back",[(.092,.423),(.054,.609),(.009,.796)])]:
        pts=[(*p.local(b,(x,y,0)),.006,.264,20) for x,y in points]
        p.soft(b+"-sheet",b,pts,"sap-green-pale","perforated-sheet",.88,3.8,cap=(.001,.001),flow=0)
        for j,z in enumerate(slots):
            if b=="back":a,c=(.069,.541,z,.006),(.046,.644,z,.006)
            else:a,c=(.225,.379,z,.006),(.338,.387,z,.006)
            p.branch(b+"-slot"+str(j),b,"shade",4,a,c)
    pool(p,{"rub-near","rub-far",*[b+"-slot"+str(j) for b in ("seat","back") for j in range(len(slots))]})
pages("used-park-armchair","ground",INK,[["Sage-painted park chair with a perforated sheet shell.","Salbeigrüner Parkstuhl mit gelochter Blechschale."],["The raked back rises above separate looped arms.","Die geneigte Lehne ragt über einzelne gerundete Armlehnen."]],[0.3,0,0.28,0.24,0],[
    (lambda p:paint(p,.013,[-.17,-.085,0,.085,.17],True),0.025,["Five painted slots and rusty grips.","Fünf gemalte Schlitze und rostige Griffe."],["Small scratches disappear.","Kleine Kratzer entfallen."]),
    (lambda p:paint(p,.016,[-.14,0,.14],True),0.048,["Three slots per panel.","Drei Schlitze je Fläche."],["The finest wear disappears.","Feinster Abrieb entfällt."]),
    (lambda p:paint(p,.020,[-.095,.095],False),0.09,["Two blue slots on the green shell.","Zwei blaue Schlitze auf grüner Schale."],["Grip rust merges with the arm.","Griffrost geht in der Lehne auf."]),
    (lambda p:paint(p,.025,[],False),0.165,["One green seat and one inclined back.","Ein grüner Sitz und eine geneigte Lehne."],["Separate perforations disappear.","Einzelne Lochungen entfallen."]),
])
