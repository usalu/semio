"""📚 Honey-coloured open shelves with pale blue shadows inside the carcass."""
from ra33_joinery import pages,pool,board
INK={"birch":("melamine-chipboard","yellow-ochre-pale",.80),"sienna":("melamine-chipboard","burnt-sienna",.72),"paper":("hardboard-back","paper",.94),"blue":("hardboard-back","ultramarine-pale",.70),"peg":("zinc-plated-steel","sepia",.73)}
def cabinet(p,thick,halves,shadows,pegs):
    board(p,"back-paper","frame","paper",1,.008,.792,.016,1.796,.143,.149)
    board(p,"sundown","frame","blue",1.3,.62,.782,.028,1.779,.138,.143)
    board(p,"left-gable","frame","birch",3,0,.020,0,1.8,-.15,.15)
    board(p,"right-gable","frame","sienna",3,.780,.8,0,1.8,-.15,.15)
    board(p,"cap","frame","birch",4,.014,.786,1.779,1.8,-.15,.15)
    board(p,"low-board","frame","birch",4,.014,.786,.021,.044,-.15,.15)
    for n,h in enumerate([.352,.640,.928,1.216,1.504],1):
        bone="shelf-"+str(n)
        if halves:
            board(p,bone+"-left",bone+"-l","birch",4,.016,.401,h-thick,h+.006,-.145,.139)
            board(p,bone+"-right",bone+"-r","birch",4,.398,.784,h-thick,h+.006,-.145,.139)
        else:board(p,bone+"-wash",bone,"birch",4,.016,.784,h-thick,h+.006,-.145,.139)
        if n in shadows:board(p,"underwash-"+str(n),bone,"sienna",4.4,.405,.782,h-thick,h+.001,-.147,-.137)
        if pegs:
            for tag,x in [("a",.029),("b",.771)]:
                p.dab("peg-"+str(n)+tag,bone,"peg",3,(x,h-.022,-.099),(.012,.008,.014))
    pool(p,{"sundown",*["underwash-"+str(n) for n in shadows]})
def fine(p):cabinet(p,.014,True,(1,2,3,4,5),True)
def study(p):cabinet(p,.019,True,(1,3,5),False)
def small(p):cabinet(p,.026,True,(2,4),False)
def distant(p):cabinet(p,.034,False,(),False)
pages("bookshelf","ground",INK,[("Honey shelves against a paper-white back.","Honigfarbene Böden vor einer papierweißen Rückwand."),("Two slender ends frame five adjustable shelves.","Zwei schlanke Wangen fassen fünf verstellbare Böden.")],[.4,0,.38,.16,0],[(fine,.025,("Each shelf has a wet lower edge and two pins.","Jeder Boden hat eine feuchte Unterkante und zwei Stifte."),("Screw threads disappear.","Schraubengewinde entfallen.")),(study,.048,("Three shelves carry a darker edge.","Drei Böden tragen eine dunkle Kante."),("Shelf pins disappear.","Bodenträger entfallen.")),(small,.09,("Two sienna strokes punctuate thicker shelves.","Zwei Siennastriche betonen dickere Böden."),("Individual laminations disappear.","Einzelne Leimschichten entfallen.")),(distant,.165,("Five single brush strokes divide the tall case.","Fünf Pinselstriche gliedern den hohen Kasten."),("The right-hand gable holds the pooled pigment.","Die rechte Wange sammelt das Pigment."))])
