"""🕸️ Four ochre rope faces slope from an aluminium crown to covered corner anchors."""
from ra33_joinery import pages,pool,board
INK={"rope":("rope-cover-weathered","burnt-sienna-pale",.84),"new":("rope-cover-new","yellow-ochre-pale",.88),"mast":("steel-galvanised-weathered","ultramarine-pale",.84),"cap":("aluminium-cast-weathered","ultramarine",.74),"hood":("epdm-weathered","sepia",.73)}
def paint(p,radials,horiz,r):
    p.cloud("mast","mast","mast",2,(0,0,0,.082,.082),(0,3.8,0,.082,.082))
    p.cloud("head","head","cap",3,(0,3.79,0,.114,.114),(0,3.89,0,.117,.117),(0,4,0,.026,.026))
    for tag,x,z in [("fl",3,3),("bl",-3,3),("br",-3,-3),("fr",3,-3)]:
        board(p,"anchor-"+tag,"anchor-"+tag,"cap",2,x-.125,x+.125,0,.015,z-.125,z+.125)
        p.dab("hood-"+tag,"hood-"+tag,"hood",2.5,(x,.059,z),(.109,.052,.101))
        p.branch("eye-"+tag,"eye-"+tag,"mast",2.4,(x,.015,z,.021),(x*.993,.109,z*.993,.02))
    for name,(u,v),(x,z) in [("front",(3,-3),(3,3)),("left",(3,3),(-3,3)),("back",(-3,3),(-3,-3)),("right",(-3,-3),(3,-3))]:
        b="net-"+name
        def at(t,h):
            k=1-.965*h
            return ((u+(x-u)*t)*k,.11+3.74*h,(v+(z-v)*t)*k)
        for j,t in enumerate(radials):p.branch(b+"-rope"+str(j),b,"rope",3,(*at(t,0),r),(*at(t,.46),r),(*at(t,1),r))
        for j,h in enumerate(horiz):p.branch(b+"-rung"+str(j),b,"new" if j==1 else "rope",3.3,(*at(0,h),r),(*at(.5,h-.012),r),(*at(1,h),r))
        if name!="right":p.branch(b+"-hem",b,"rope",3.1,(*at(0,0),r),(*at(1,0),r))
        else:
            for tag,a,c,h in [("sag-a",0,.59,.049),("sag-b",.61,1,.026)]:
                m,y,n=at((a+c)/2,0)
                p.branch(tag+"-rope",tag,"new",3.4,(*at(a,0),r),(m,y-h,n,r),(*at(c,0),r))
pages("🪑️objects/used-climbing-net-pyramid","ground",INK,[["A four-sided rope pyramid on four dark anchored hoods.","Vierseitige Seilpyramide auf vier dunklen Ankerhauben."],["A pale central mast rises through four independently moving webs.","Ein heller Mittelmast durchstößt vier bewegliche Seilflächen."]],[0,0,2.88,2.88,0],[
    (lambda p:paint(p,[0,.12,.25,.38,.50,.62,.75,.88,1],[.12,.25,.39,.53,.67,.80],.013),0.025,["Nine radial ropes per face.","Neun Radialseile je Fläche."],["Individual rope strands disappear.","Einzelne Seilfasern entfallen."]),
    (lambda p:paint(p,[0,.16,.33,.50,.67,.84,1],[.13,.29,.45,.62,.79],.017),0.048,["Seven radials and five rungs.","Sieben Radialseile und fünf Sprossen."],["Small ferrules merge.","Kleine Hülsen gehen auf."]),
    (lambda p:paint(p,[0,.25,.50,.75,1],[.15,.36,.57,.77],.023),0.09,["Five radials and four rungs.","Fünf Radialseile und vier Sprossen."],["Fine knots disappear.","Feine Knoten entfallen."]),
    (lambda p:paint(p,[0,.33,.66,1],[.19,.47,.73],.031),0.165,["Four radiating ropes and three cross strokes.","Vier Radialseile und drei Querstriche."],["Intermediate knots and ropes merge.","Zwischenknoten und Seile gehen auf."]),
])
