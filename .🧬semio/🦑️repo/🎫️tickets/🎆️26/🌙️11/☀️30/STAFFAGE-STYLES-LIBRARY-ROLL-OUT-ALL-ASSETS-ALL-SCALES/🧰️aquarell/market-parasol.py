"""⛱️ Ochre-striped market umbrella with independently pleated gores and a blue mast."""
from math import cos,sin,pi
from board import ALL
from ra33_joinery import pages,pool,board
INK={"concrete":("concrete","ultramarine-pale",.65),"tube":("aluminium-anodised","ultramarine-pale",.86),"dark":("aluminium-anodised","ultramarine",.74),"canvas":("polyester-canvas","yellow-ochre-pale",.87),"paper":("polyester-canvas","paper",.96),"edge":("polyester-canvas","burnt-sienna-pale",.79)}
def paint(p,divisions,hem,mast):
    board(p,"stone-plinth","base","concrete",1,-.25,.25,0,.097,-.25,.25)
    p.cloud("socket","base","dark",2,(0,.095,0,.094,.094),(0,.14,0,.061,.061),(0,.264,0,.045,.045))
    p.branch("lower-shaft","mast","tube",2,(0,.108,0,mast),(0,1.804,0,mast))
    p.branch("upper-shaft","mast-upper","tube",2,(0,1.779,0,mast*.85),(0,2.351,0,mast*.85))
    p.dab("runner","runner","dark",2.5,(0,1.962,0),(.04,.053,.04))
    p.dab("finial","crown","dark",4.7,(0,2.399,0),(.036,.064,.036))
    tips=[(1.295,-.250),(.739,-1.092),(-.250,-1.295),(-1.092,-.739),(-1.295,.250),(-.739,1.092),(.250,1.295),(1.092,.739)]
    for j,tag in enumerate(["right","b","c","d","left","f","g","h"]):
        x,z=tips[j];xx,zz=tips[(j+1)%8]
        p.branch("rib-"+tag,"rib-"+tag,"tube",2.7,(0,2.35,0,.009),(x,2.002,z,.007))
        p.branch("strut-"+tag,"stretch-"+tag,"dark",2.5,(0,1.960,0,.008),(x*.37,2.218,z*.37,.007))
        for lo,hi in divisions:
            b="pleat-"+tag+"-"+str(lo+1)
            def pos(t,r):
                u,v,w=p.local(b,((x+(xx-x)*t/6)*r,2.358-.356*r,(z+(zz-z)*t/6)*r))
                return [round(u,5),round(w,5)]
            def patch(name,r0,r1,ink,low,high,role):
                profile=[pos(lo,r0),pos(lo,r1),pos(hi,r1),pos(hi,r0)]
                material,sw,tone=INK[ink]
                for view in ALL:p.s._add(view,dict(id=name,bone=b,role=role,z=4.2 if role=="texture" else 3.9,filled=True,tone=tone,swatch=sw,kind="poly",points=profile,closed=True,solid=dict(kind="extruded",sweep="v",z0=low,z1=high)))
                p.add(dict(id=name,bone=b,role=role,kind="extrude",material=material,swatch=sw,tone=tone,profile=[[w,u] for u,w in profile],plane="zx",**{"from":low,"to":high}))
            patch(tag+"-gore"+str(lo),.009,.993,"paper" if j in [1,3,5,7] else "canvas",-.002,.002,"body")
            if hem:patch(tag+"-pooled-hem"+str(lo),.92,.988,"edge",.002,.004,"texture")
pages("🪑️objects/market-parasol","base",INK,[["Pale ochre market parasol with paper-white alternate gores.","Heller ockergelber Marktschirm mit papierweißen Gegenbahnen."],["Eight independently moving gores meet at the crown.","Acht unabhängig bewegliche Bahnen treffen sich an der Spitze."]],[0,0,0.32,0.28,0],[
    (lambda p:paint(p,[(0,1),(1,2),(2,3),(3,4),(4,5),(5,6)],True,.023),0.025,["Six pleats per gore with a wet hem.","Sechs Falten je Bahn und eine feuchte Saumkante."],["Individual threads disappear.","Einzelfäden entfallen."]),
    (lambda p:paint(p,[(0,2),(2,4),(4,6)],True,.024),0.048,["Three broad pleats per sector.","Drei breite Falten je Sektor."],["Fine seams merge.","Feine Nähte gehen auf."]),
    (lambda p:paint(p,[(0,3),(3,6)],False,.028),0.09,["Two hinged washes per sector.","Zwei bewegliche Lasuren je Sektor."],["The wet hem disappears.","Die Saumlasur entfällt."]),
    (lambda p:paint(p,[(0,6)],False,.034),0.165,["Each gore becomes one ochre or paper field.","Jede Bahn wird ein Ocker- oder Papierfeld."],["Internal pleats merge.","Innere Falten gehen auf."]),
])
