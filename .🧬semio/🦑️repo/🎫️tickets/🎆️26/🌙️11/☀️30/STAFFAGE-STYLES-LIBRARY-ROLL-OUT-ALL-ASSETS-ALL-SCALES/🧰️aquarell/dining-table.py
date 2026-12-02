"""🍽️ Extending bleached oak table with four tapered legs and an umber apron."""
from ra33_joinery import pages,pool,board
INK={"oak":("oak-timber","yellow-ochre-pale",.82),"edge":("oak-timber","burnt-sienna",.77),"pale":("oak-timber","burnt-sienna-pale",.77),"runner":("steel-slides","ultramarine",.68)}
def table(p,leg,grain,aprons):
    for name,b,lo,hi,x in [("west","top-left",0,.799,.148),("east","top-right",.801,1.600,1.452)]:
        board(p,name+"-top",b,"oak",5,lo,hi,.72,.75,-.45,.45)
        for corner,h in [("sun",.366),("shade",-.366)]:
            p.cloud(name+corner,b,"pale" if h>0 else "oak",3,(x,0,h,leg*.65,leg*.62,6),(x,.15,h,leg*.72,leg*.70,6),(x,.707,h,leg,leg,7))
            if aprons:board(p,name+corner+"-apron",b,"pale",3.3,lo+.115 if lo==0 else lo,hi if lo==0 else hi-.115,.619,.707,h-.016,h+.016)
        board(p,name+"-pool",b,"edge",6,lo+.015,hi-.008,.717,.733,-.451,-.435)
        for j,(u,v) in enumerate(grain):
            p.branch(name+"-grain-"+str(j),b,"pale",6,(lo+u,.75,v,.002),(lo+u+.17,.751,v+.011,.003),(lo+u+.36,.75,v+.007,.002))
    board(p,"stored-leaf","leaf","pale",4,.500,1.100,.699,.72,-.445,.445)
    board(p,"under-runner","frame","runner",2,.3,1.3,.634,.679,-.026,.026)
    pool(p,{"west-pool","east-pool",*[name+"-grain-"+str(j) for name in ("west","east") for j in range(len(grain))]})
def fine(p):table(p,.033,[(.06,-.30),(.29,.176),(.13,.21)],True)
def study(p):table(p,.036,[(.15,.202)],True)
def small(p):table(p,.044,[],True)
def distant(p):table(p,.058,[],False)
pages("dining-table","ground",INK,[("Bleached oak extension table.","Ausziehtisch aus heller Eiche."),("Two tabletop halves open over a stored leaf and a central metal slide.","Zwei Plattenhälften öffnen sich über Einlegeplatte und Mittelschiene.")],[.8,0,.7,.36,0],[(fine,.025,("Three wet grain lines cross each top.","Drei feuchte Maserstriche laufen über jede Platte."),("End grain is reserved paper.","Hirnholz bleibt Papier.")),(study,.048,("One grain stroke crosses each top.","Ein Maserstrich läuft über jede Platte."),("Secondary grain lines disappear.","Weitere Maserlinien entfallen.")),(small,.09,("A sienna lip defines the moving halves.","Eine Siennakante zeichnet die bewegten Hälften."),("Fine grain disappears.","Feine Maserung entfällt.")),(distant,.165,("Four stout strokes support the two leaves.","Vier kräftige Striche tragen die beiden Platten."),("Side aprons merge into the top edge.","Seitenzargen gehen in der Plattenkante auf."))])
