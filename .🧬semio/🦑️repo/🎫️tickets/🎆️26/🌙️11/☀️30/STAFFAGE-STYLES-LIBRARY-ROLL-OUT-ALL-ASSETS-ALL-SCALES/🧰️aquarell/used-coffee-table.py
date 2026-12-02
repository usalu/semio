"""☕ Upturned oak coffee table stored on a felt-covered depot bench."""
from ra33_joinery import pages,board,pool
INK={"oak":("oak-solid","burnt-sienna-pale",.85),"veneer":("veneered-chipboard","yellow-ochre-pale",.88),"dark":("oak-solid","burnt-sienna",.76),"felt":("felt-blanket","ultramarine-pale",.71),"tubes":("powder-coated-steel","ultramarine",.68),"top":("melamine-chipboard","paper",.92)}
def paint(p,r,braces,marks):
    for j,(x,z) in enumerate([(-.36,-.56),(.36,-.56),(-.36,.56),(.36,.56)]):
        board(p,"depot-leg"+str(j),"depot-table","tubes",2,x-r,x+r,0,.718,z-r,z+r)
    board(p,"bench-top","depot-table","top",3,-.4,.4,.715,.740,-.6,.6)
    board(p,"moving-pad","blanket","felt",3.1,-.36,.36,.740,.752,-.58,.58)
    board(p,"inverted-top","table","veneer",4,-.300,.300,.752,.778,-.55,.55)
    for j,(x,z) in enumerate([(-.247,-.498),(.247,-.498),(-.247,.498),(.247,.498)]):
        p.cloud("oak-leg"+str(j),"frame","oak" if x<0 else "dark",4.4,(x,.778,z,r+.004,r+.004,8),(x,1.08,z,r,r,8),(x,1.202,z,r*.84,r*.84,8))
    board(p,"coffee-shelf","shelf","veneer",4.6,-.259,.259,1.072,1.089,-.50,.50)
    for j,z in enumerate(braces):board(p,"apron"+str(j),"frame","dark",4.3,-.248,.248,.779,.831,z-.011,z+.011)
    for j,z in enumerate(marks):p.branch("worn-edge"+str(j),"shelf","oak",5,(-.181,1.09,z,.003),(-.04,1.09,z+.023,.005),(.144,1.09,z+.031,.002))
    pool(p,{"worn-edge"+str(j) for j in range(len(marks))})
pages("used-coffee-table","ground",INK,[["An upturned oak coffee table on a depot bench.","Ein umgedrehter Couchtisch aus Eiche auf einem Depottisch."],["The shelf sits between four projecting feet.","Der Zwischenboden liegt zwischen vier vorstehenden Füßen."]],[0,0,0.35,0.52,0],[
    (lambda p:paint(p,.019,[-.498,.498],[-.23,.17]),0.025,["Two worn shelf streaks.","Zwei Abriebstriche im Fach."],["Fine scratches disappear.","Feine Kratzer entfallen."]),
    (lambda p:paint(p,.021,[-.498,.498],[.17]),0.048,["One shelf streak.","Ein Strich im Fach."],["Fine steel joins disappear.","Feine Stahlstöße entfallen."]),
    (lambda p:paint(p,.025,[-.498],[]),0.09,["One shadow apron.","Eine Schattenzarge."],["The grain disappears.","Die Maserung entfällt."]),
    (lambda p:paint(p,.030,[],[]),0.165,["Dark feet above a pale shelf.","Dunkle Füße über hellem Fach."],["Aprons merge into the top.","Zargen gehen in der Platte auf."]),
])
