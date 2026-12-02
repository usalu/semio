"""🚧 Telescoping street post with a pale reflector, amber lens and buried pump sleeve."""
from ra41_spun import pages,pool,spin,board
INK={"post":("steel-grey","ultramarine-pale",.85),"rim":("cast-iron-frame","ultramarine",.78),"sleeve":("steel-sleeve","ultramarine-pale",.76),"amber":("pc-amber","yellow-ochre-pale",.87),"bright":("retro-film","paper",.96),"pump":("steel-hyd","burnt-sienna-pale",.78)}
def paint(p,stipple,band,collar):
    spin(p,"below-grade-sleeve","sleeve","sleeve",2,[(-1.25,0),(-1.25,.148),(-1.24,.15),(-.012,.15),(-.012,.137),(-1.232,.137),(-1.232,0)])
    spin(p,"ram","hydraulic","pump",2.4,[(-1.222,0),(-1.222,.037),(-1.204,.043),(-1.181,.037),(-.29,.037),(-.22,.021),(-.22,0)])
    spin(p,"steel-post","shaft","post",3,[(-1.15,0),(-1.15,.11),(-1.131,.100),(-.125,.100),(-.123,.091),(-1.127,.091),(-1.127,0)])
    spin(p,"reflecting-band","shaft","bright",3.2,[(-.244,.098),(-.244,.102),(-.13,.102),(-.13,.098)])
    spin(p,"amber-lens","shaft","amber",3.3,[(-.131,0),(-.131,.100),(-.073,.100),(-.069,.095),(-.069,0)])
    spin(p,"post-head","shaft","post",3.4,[(-.07,0),(-.07,.100),(-.011,.100),(0,.091),(0,0)])
    spin(p,"street-plate","sleeve","rim",3.7,[(-.018,.103),(-.016,.185),(-.006,.2),(.003,.2),(.011,.187),(.011,.104),(.001,.103)])
    for j,(x,z) in enumerate(stipple):p.dab("street-bolt"+str(j),"sleeve","post",4,(x,.014,z),(.009,.009,.009))
    board(p,"service-unit","sleeve","pump",2,.180,.350,-.95,-.565,.020,.191)
    board(p,"service-cap","sleeve","rim",2.5,.170,.36,-.566,-.549,.012,.20)
    p.branch("pressure-line","sleeve","rim",2.8,(.040,-1.210,0,.009),(.122,-1.20,.04,.010),(.209,-1.147,.087,.011),(.264,-1.062,.104,.010),(.265,-.948,.107,.008))
    if band:spin(p,"wet-lens-edge","shaft","amber",3.6,[(-.094,.099),(-.093,.103),(-.09,.103),(-.089,.099)])
    if collar:p.dab("service-latch","sleeve","rim",3,(.349,-.609,.101),(.009,.015,.017))
pages("🪑️objects/retractable-bollard","sleeve",INK,[["Pale steel bollard with an amber lens above its buried sleeve.","Heller Stahlpoller mit bernsteinfarbener Linse über eingelassener Hülse."],["The post rises through a dark cast ring beside the service unit.","Der Poller fährt neben der Pumpe durch einen dunklen Gussring aus."]],[0.06,0,0.22,0.18,0],[
    (lambda p:paint(p,[(.12,.12),(-.12,.12),(.12,-.12),(-.12,-.12)],True,True),0.025,["Four bolts surround the amber lens.","Vier Bolzen fassen die Bernsteinlinse."],["Hydraulic casting letters disappear.","Gussbeschriftung entfällt."]),
    (lambda p:paint(p,[(.12,.12),(-.12,-.12)],True,True),0.048,["Two bolt marks and a lens edge.","Zwei Bolzenmarken und eine Linsenkante."],["Small fittings merge.","Kleine Beschläge gehen auf."]),
    (lambda p:paint(p,[(.12,-.12)],False,False),0.09,["One bolt marks the street collar.","Ein Bolzen zeichnet den Straßenring."],["Lens ribbing disappears.","Linsenrippen entfallen."]),
    (lambda p:paint(p,[],False,False),0.165,["One light band and one amber band.","Ein helles und ein bernsteinfarbenes Band."],["Bolt marks disappear.","Bolzenmarken entfallen."]),
])
