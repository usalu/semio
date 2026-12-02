"""🎸 Classical guitar in spruce and rosewood, separate soft bag and adjustable footstool."""
from math import cos,sin,pi
from ra41_spun import pages,pool,board,panel
INK={"spruce":("spruce-top","yellow-ochre-pale",.88),"side":("rosewood-laminate","burnt-sienna-pale",.85),"neck":("cedar-neck","burnt-sienna",.77),"dark":("rosewood","sepia",.82),"wire":("nylon-string","paper",.91),"metal":("nickel-silver","ultramarine-pale",.81),"bag":("padded-nylon","ultramarine-pale",.80),"stand":("steel-powder","ultramarine",.74),"foot":("rubber","sepia",.80)}
def paint(p,n,strings,spots):
    sym=lambda a:[(u,-w) for u,w in a]+[(u,w) for u,w in reversed(a)]
    bag=sym([(0,.087),(.048,.167),(.14,.203),(.21,.204),(.34,.144),(.45,.159),(.54,.099),(.61,.049),(.94,.052),(1.05,.038)])
    panel(p,"bag-base","bag","bag",2,bag,-.020,-.008)
    panel(p,"bag-lid","bag-lid","bag",2.4,[(1.05-u,w) for u,w in bag],-.012,0)
    for j,((u,w),(v,t)) in enumerate(zip(bag,bag[1:]+bag[:1])):
        panel(p,"zip-wall"+str(j),"bag","bag",2.2,[(u,w),(v,t),(.52+(v-.52)*.985,t*.966),(.52+(u-.52)*.985,w*.966)],-.136,-.02)
    shape=sym([(0,.044),(.027,.124),(.085,.174),(.153,.183),(.220,.164),(.29,.122),(.332,.126),(.389,.144),(.445,.121),(.486,.029)])
    panel(p,"rosewood-ribs","guitar","side",3,shape,-.040,.049)
    panel(p,"spruce-face","guitar","spruce",3.3,shape,-.050,-.040)
    for name,ink,outline,a,b in [("neck","neck",[(.443,-.039),(.826,-.026),(.826,.026),(.443,.039)],-.035,.018),("fingerboard","dark",[(.388,-.031),(.825,-.026),(.825,.026),(.388,.031)],-.055,-.044),("head","neck",[(.817,-.027),(.869,-.036),(.968,-.037),(.993,-.020),(.993,.020),(.968,.037),(.869,.036),(.817,.027)],-.014,.016)]:panel(p,name,"guitar",ink,3.8,outline,a,b)
    for name,r,ink,z in [("rosette",.060,"neck",4),("soundhole",.044,"dark",4.1)]:panel(p,name,"guitar",ink,z,[(.330+r*cos(i*2*pi/20),r*sin(i*2*pi/20)) for i in range(20)],-.053-(z-4)*.01,-.051-(z-4)*.01)
    panel(p,"bridge","guitar","dark",4.2,[(.146,-.091),(.170,-.091),(.170,.091),(.146,.091)],-.059,-.05)
    for j in range(n):
        u=.808-.65*(1-2**(-(1+j*17/max(1,n-1))/12))
        panel(p,"fret"+str(j),"guitar","metal",4.2,[(u,-.029),(u+.002,-.029),(u+.002,.029),(u,.029)],-.056,-.055)
    for j,w in enumerate(strings):panel(p,"string"+str(j),"guitar","wire",4.4,[(.155,w-.001),(.815,w-.001),(.815,w+.001),(.155,w+.001)],-.063,-.061)
    for j,z in enumerate([-.14,.14]):
        p.branch("support"+str(j),"stand","stand",2.9,(-.091,.008,z,.009),(-.178,.490,z,.009))
        p.branch("rear-prop"+str(j),"stand-rear","stand",2.8,(-.420,.008,z*.87,.009),(-.178,.490,z*.87,.009))
    board(p,"folding-stool","footstool","foot",3,.120,.391,.135,.151,.248,.344)
    for j,z in enumerate([.260,.332]):
        for t,x0,x1 in [("front",.400,.162),("rear",.100,.370)]:p.branch(t+str(j),"footstool-"+t+"-leg","stand",2.6,(x0,.008,z,.008),(x1,.140,z,.008))
    if spots:p.dab("accessory-pocket","bag-lid","bag",2.5,(-.638,.156,0),(.143,.013,.126))
pages("🪑️objects/used-classical-guitar","stand",INK,[["Spruce classical guitar with a dark rosette and soft gig bag.","Konzertgitarre aus Fichte mit dunkler Rosette und weicher Tasche."],["The waist separates two rounded bouts below a narrow cedar neck.","Die Taille trennt zwei gerundete Korpusbögen unter einem schlanken Zedernhals."]],[-0.51,0,0.79,0.2,0],[
    (lambda p:paint(p,16,[-.025,-.015,-.005,.005,.015,.025],True),0.025,["Six strings and sixteen frets.","Sechs Saiten und sechzehn Bünde."],["Individual wood pores disappear.","Einzelne Holzporen entfallen."]),
    (lambda p:paint(p,11,[-.025,-.015,-.005,.005,.015,.025],True),0.048,["Eleven frets cross the dark board.","Elf Bünde queren das dunkle Griffbrett."],["Small frets merge.","Kleine Bünde gehen auf."]),
    (lambda p:paint(p,7,[-.018,0,.018],False),0.09,["Seven broad fret marks.","Sieben breite Bundmarken."],["The bag pocket disappears.","Das Taschenfach entfällt."]),
    (lambda p:paint(p,4,[-.014,.014],False),0.165,["Four frets below the headstock.","Vier Bünde unter der Kopfplatte."],["Strings merge in pairs.","Saiten gehen paarweise auf."]),
])
