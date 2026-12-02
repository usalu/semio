"""🛒 Open wire grocery trolley in pale zinc with a warm grip and four swivelling casters."""
from ra33_joinery import pages,pool
INK={"wire":("zinc-wire","ultramarine-pale",.84),"dark":("zinc-wire","ultramarine",.74),"tube":("zinc-tube","ultramarine-pale",.88),"grip":("pp-grip","burnt-sienna",.77),"tyre":("pu-tyre","sepia",.73)}
def paint(p,pickets,belts,grid,r):
    for name,x,z in [("rear-l",-.295,.250),("rear-r",-.295,-.250),("front-l",.265,.198),("front-r",.265,-.198)]:
        p.dab(name+"-tyre","wheel-"+name,"tyre",2,(x,.062,z),(.062,.062,.019))
        p.branch(name+"-yoke","castor-"+name,"tube",2.4,(x+.035,.157,z,.011),(x+.032,.112,z,.012),(x,.062,z,.010))
    for label,i in [("near",-1),("far",1)]:
        p.branch(label+"-chassis","chassis","tube",2.6,(-.303,.168,i*.274,.013),(.03,.169,i*.237,.012),(.334,.169,i*.195,.013))
        p.branch(label+"-back-stay","chassis","tube",2.7,(-.256,.169,i*.264,.013),(-.302,.368,i*.243,.012),(-.355,.548,i*.212,.013))
        p.branch(label+"-front-stay","chassis","tube",2.7,(.279,.169,i*.203,.012),(.109,.362,i*.205,.011),(-.125,.548,i*.207,.012))
        for k,t in enumerate(pickets):
            p.branch(label+"-picket"+str(k),"basket","wire",3,(-.36+.62*t,.54+.025*t,i*(.210-.024*t),r),(-.395+.915*t,.875,i*(.255-.040*t),r))
        for k,t in enumerate(belts):
            p.branch(label+"-belt"+str(k),"basket","dark" if i<0 else "wire",3.3,(-.36-.035*t,.54+.335*t,i*(.210+.045*t),r),(.26+.26*t,.565+.31*t,i*(.186+.029*t),r))
        p.branch(label+"-top-rail","basket","tube",3.6,(-.395,.875,i*.255,r+.003),(.520,.875,i*.215,r+.003))
        p.branch(label+"-handle","handle","tube",3.5,(-.357,.542,i*.210,.012),(-.395,.868,i*.255,.013),(-.433,.93,i*.251,.012),(-.507,.982,i*.248,.012))
    for k,t in enumerate(grid):
        p.branch("front-grid"+str(k),"basket","wire",3.3,(.260,.565,.186*t,r),(.520,.875,.215*t,r))
        p.branch("gate-grid"+str(k),"gate","dark",3.3,(-.361,.555,.207*t,r),(-.394,.867,.249*t,r))
        p.branch("basket-floor"+str(k),"basket","wire",2.9,(-.36,.54,.210*t,r),(.26,.565,.186*t,r))
    for name,b,x,y,w in [("nose","basket",.52,.875,.215),("gate-hinge","gate",-.395,.875,.255),("gate-bottom","gate",-.361,.555,.207),("floor","basket",.26,.565,.186)]:
        p.branch(name,b,"wire",3.5,(x,y,-w,r+.002),(x,y,w,r+.002))
    p.branch("warm-grip","handle","grip",4,(-.509,.982,-.248,.018),(-.51,.982,0,.019),(-.509,.982,.248,.018))
pages("🪑️objects/shopping-trolley","chassis",INK,[["Open wire trolley with a warm handle and four dark wheels.","Offener Drahtwagen mit warmem Griff und vier dunklen Rädern."],["The basket flares toward the nose above a narrow wheeled frame.","Der Korb öffnet sich zum Bug über einem schmalen Fahrgestell."]],[0,0,0.44,0.24,0],[
    (lambda p:paint(p,[0,.13,.26,.39,.52,.65,.78,.9,1],[0,.32,.65],[ -.83,-.50,-.17,.17,.50,.83],.0035),0.025,["Nine basket wires and six floor bars.","Neun Korbstäbe und sechs Bodenstäbe."],["Zinc crystals disappear.","Zinkkristalle entfallen."]),
    (lambda p:paint(p,[0,.2,.4,.6,.8,1],[0,.50],[-.75,-.25,.25,.75],.0045),0.048,["Six side wires flank four floor bars.","Sechs Seitenstäbe fassen vier Bodenstäbe."],["Intermediate wires merge.","Zwischenstäbe gehen auf."]),
    (lambda p:paint(p,[0,.33,.67,1],[0,.50],[-.59,0,.59],.006),0.09,["Four side ribs and three floor bars.","Vier Seitenrippen und drei Bodenstäbe."],["Fine wire intersections disappear.","Feine Drahtkreuze entfallen."]),
    (lambda p:paint(p,[0,.5,1],[0],[-.55,.55],.008),0.165,["Three broad ribs frame the open basket.","Drei kräftige Rippen fassen den offenen Korb."],["Intermediate wire belts disappear.","Mittlere Drahtgürtel entfallen."]),
])
