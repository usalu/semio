"""🖥️ Pale birch sit–stand desk with blue sliding steel columns and a tilting screen."""
from ra33_joinery import pages,pool,board
INK={"oak":("particleboard-laminate","yellow-ochre-pale",.87),"oak-edge":("particleboard-laminate","burnt-sienna",.69),"steel":("steel-desk","ultramarine-pale",.80),"shadow":("steel-desk","ultramarine",.80),"case":("equipment-housing","sepia",.73),"glass":("display-glass","ultramarine-pale",.90),"paper":("display-glass","paper",.92)}
def desk(p,wide,warm,keys,notebook):
    for tag,x in [("left",.250),("right",1.350)]:
        f,c,t="foot-"+tag,"column-"+tag,"stage-"+tag
        board(p,tag+"-foot",f,"steel",2,x-.043,x+.043,0,.045,-.348,.348)
        board(p,tag+"-sleeve",f,"steel",2.5,x-wide,x+wide,.038,.391,-.050,.050)
        board(p,tag+"-stage",t,"shadow",3,x-wide*.84,x+wide*.84,.054,.477,-.042,.042)
        board(p,tag+"-ram",c,"steel",3.1,x-wide*.72,x+wide*.72,.133,.694,-.039,.039)
    board(p,"beam","top","steel",3,.235,1.365,.60,.65,-.035,.035)
    board(p,"worktop","top","oak",4,0,1.600,.694,.720,-.400,.400)
    if warm:board(p,"wood-end-pool","top","oak-edge",4.4,.869,1.595,.693,.709,-.401,-.387)
    if keys:board(p,"control","top","case",4.5,1.36,1.494,.667,.693,-.407,-.339)
    if notebook:board(p,"closed-notebook","top","case",5,.916,1.239,.721,.740,-.206,.031)
    board(p,"monitor-foot","top","case",4.6,.469,.733,.721,.739,.064,.261)
    board(p,"monitor-neck","top","steel",4.7,.571,.629,.733,1.010,.163,.208)
    board(p,"tilting-bezel","screen-tilt","case",5,.291,.909,.811,1.180,.113,.148)
    board(p,"screen-sky","screen-tilt","glass",5.2,.301,.899,.833,1.169,.108,.115)
    if keys:p.dab("glass-light","screen-tilt","paper",5.3,(.462,1.099,.108),(.132,.033,.004))
    pool(p,{"wood-end-pool","glass-light"})
def fine(p):desk(p,.034,True,True,True)
def study(p):desk(p,.038,True,False,True)
def small(p):desk(p,.045,False,False,True)
def distant(p):desk(p,.055,False,False,False)
pages("height-adjustable-desk","foot-left",INK,[("Birch worktop on two telescoping blue steel legs.","Birkenplatte auf zwei blauen Teleskopbeinen."),("The monitor tilts independently above the rising surface.","Der Bildschirm neigt sich unabhängig über der anhebbaren Platte.")],[.80,0,.66,.30,0],[(fine,.025,("Monitor reflection and front-edge controller remain.","Bildschirmreflex und Bedienteil bleiben sichtbar."),("Button lettering disappears.","Tastenbeschriftung entfällt.")),(study,.048,("A brown end wash separates the two face planes.","Eine braune Endlasur trennt die Plattenflächen."),("Controller and glass reflection are absorbed.","Bedienteil und Glasreflex gehen in den Flächen auf.")),(small,.09,("A single glass wash sits above the notebook.","Eine Glaslasur steht über dem Notebook."),("Separate wood edging disappears.","Separate Holzkante entfällt.")),(distant,.165,("A single dark bezel surrounds the blue screen.","Eine dunkle Fassung umschließt den blauen Schirm."),("The closed notebook merges into the worktop.","Das geschlossene Notebook geht in der Platte auf."))])
