"""🗄️ Three reclaimed oak cabinets, a glazed bar and a separate television bay."""
from ra33_joinery import pages,pool,board
INK={"oak":("oak-decor-chipboard","yellow-ochre-pale",.84),"door":("oak-decor-mdf","burnt-sienna-pale",.85),"trim":("oak-decor-mdf","burnt-sienna",.77),"glass":("float-glass","ultramarine-pale",.78),"light":("float-glass","paper",.94),"back":("hardboard","burnt-sienna-pale",.67),"knob":("beech-knob","burnt-sienna",.83),"felt":("moving-blanket","ultramarine-pale",.65),"stay":("chrome-steel","ultramarine",.74)}
def paint(p,reflections,handles,levels):
    for name,z0,z1 in [("linen",.45,1.35),("centre",-.45,.45),("tv",-1.35,-.45)]:
        b=name+"-body"
        board(p,name+"-felt","blankets","felt",1,-.03,.53,0,.012,z0,z1)
        board(p,name+"-back",b,"back",2,0,.014,.091,1.952,z0,z1)
        for tag,z in [("one",z0+.010),("two",z1-.01)]:board(p,name+tag,b,"oak",2.5,0,.480,.012,1.952,z-.010,z+.010)
        board(p,name+"-cap",b,"oak",3,.012,.480,1.931,1.951,z0,z1)
        board(p,name+"-cornice",b,"trim",3.1,.457,.529,1.95,2.012,z0,z1)
        for j,y in enumerate(levels[name]):board(p,name+"-shelf"+str(j),b,"oak",2.8,.012,.477,y,y+.019,z0+.018,z1-.018)
    doors=[("linen-door-p",.902,1.348,.094,1.95),("linen-door-m",.452,.898,.094,1.95),("centre-door-p",.002,.448,.872,1.95),("centre-door-m",-.448,-.002,.872,1.95),("tv-door-lp",-.898,-.452,.094,.80),("tv-door-lm",-1.348,-.902,.094,.80),("tv-door-up",-.898,-.452,1.373,1.95),("tv-door-um",-1.348,-.902,1.373,1.95)]
    for b,z0,z1,y0,y1 in doors:
        board(p,b+"-front",b,"door",4,.481,.492,y0,y1,z0,z1)
        if b.startswith("centre"):
            board(p,b+"-pane",b,"glass",4.4,.492,.496,y0+.061,y1-.061,z0+.055,z1-.055)
            for j,y in enumerate(reflections):board(p,b+"-glint"+str(j),b,"light",4.6,.496,.498,y,y+.018,z0+.102,z1-.122)
        if handles:p.dab(b+"-pull",b,"knob",4.7,(.501,(y0+y1)/2,z0+.062),(.012,.017,.017))
    board(p,"bar-flap","flap","oak",4,.482,.499,.454,.873,-.447,.447)
    for n,y in [(1,.110),(2,.289)]:board(p,"drawer-front"+str(n),"drawer-"+str(n),"door",4,.48,.497,y,y+.158,-.445,.445)
    for name,z in [("p",.421),("m",-.421)]:p.branch("bar-stay"+name,"stay-"+name,"stay",4.2,(.475,.651,z,.006),(.493,.859,z,.006))
    pool(p,{b+"-glint"+str(j) for b in ["centre-door-p","centre-door-m"] for j in range(len(reflections))})
pages("used-wall-unit","ground",INK,[["Three oak-look storage towers with a glazed centre.","Drei Schrankelemente in Eichenoptik mit verglaster Mitte."],["A drop-down bar and two drawers divide the central tower.","Eine klappbare Bar und zwei Schübe teilen den Mittelschrank."]],[0.25,0,0.25,1.27,0],[
    (lambda p:paint(p,[1.13,1.71],True,{'linen':[.09,.47,.83,1.19,1.55],'centre':[.09,.45,.67,.87,1.23,1.58],'tv':[.09,.44,.79,1.36,1.64]}),0.025,["Paired white reflections on each pane.","Zwei weiße Reflexe je Scheibe."],["Foil embossing disappears.","Folienprägung entfällt."]),
    (lambda p:paint(p,[1.52],True,{'linen':[.09,.47,.83,1.19,1.55],'centre':[.09,.45,.87,1.23,1.58],'tv':[.09,.44,.79,1.36]}),0.048,["One reflection remains on each pane.","Ein Reflex bleibt je Scheibe."],["Minor shelving merges.","Kleine Fachböden gehen auf."]),
    (lambda p:paint(p,[],True,{'linen':[.09,.83,1.55],'centre':[.09,.45,.87,1.58],'tv':[.09,.79,1.36]}),0.09,["The panes hold a single cool wash.","Eine kühle Lasur füllt die Scheiben."],["Separate reflections disappear.","Einzelne Reflexe entfallen."]),
    (lambda p:paint(p,[],False,{'linen':[.09,1.19],'centre':[.09,.87],'tv':[.79,1.36]}),0.165,["Three towers and a broad blue centre.","Drei Schränke und ein breites blaues Zentrum."],["Small knobs disappear.","Kleine Knäufe entfallen."]),
])
